# Конкурентність і async

> **Спочатку потрібно:** [Ітератори та замикання](../iterators/uk.md), [Перший вебсервіс](../web-first/uk.md).

Meterbook чекає, доки людина введе кожне значення. Деякі лічильники вміють відповідати радіосигналом, але повільно, а той, у
якого сіла батарейка, не відповість ніколи. Якщо програма питає їх по черзі, вона здебільшого стоїть і чекає.

**Коротко:** потоки й задачі дають чекати на багато речей водночас. Компілятор не пропустить програму, у якій двоє з них могли
б зіпсувати одне одному дані. Кожне чекання має межу, а кожну фонову роботу можна зупинити.

**Нове тут:** потоки, канали, `Mutex` для потоків, задачі й `JoinSet`, обмеження часу, `select!`, акуратна зупинка. У першому
вебсервісі `async` і `Arc<Mutex<...>>` були рецептами; тепер ви дізнаєтеся, що за ними стоїть.

## 1. Запустіть

```bash
cargo run -p concurrency -- one-by-one
cargo run -p concurrency -- threads
```

```text
kitchen: 1204
bath: 87
garage: 540
cellar: 2310
1000 ms
```

```text
bath: 87
garage: 540
kitchen: 1204
cellar: 2310
at most 4 at once
400 ms
```

Ті самі відповіді, але швидше й в іншому порядку. (Ваш час може відрізнятися на кілька мілісекунд.)

## 2. Передбачте

Чотирьом лічильникам потрібно 300, 100, 200 і 400 мілісекунд. `tasks` питає ще й п'ятий, у саду, з порожньою батарейкою. На
кожен лічильник програма чекає щонайбільше 500 мілісекунд. `district` питає тисячу лічильників, кожному з яких потрібно 200
мілісекунд. Скільки триватиме кожна команда?

```bash
cargo run -p concurrency -- tasks
cargo run -p concurrency -- district
```

<details>
<summary>Відповіді</summary>

Близько 500 і близько 250 мілісекунд. У `tasks` усе триває стільки, скільки найповільніше: межа для саду. Тисяча лічильників
триває трохи довше за один, бо всі вони чекають водночас.

</details>

## 3. Зберіть

Нова маленька програма, щоб ніщо не відволікало: `cargo new ask-meters`.

### Крок 1: повільні лічильники

Файл `src/meters.rs` заміняє радіо. Він лише вдає: не питає пристрій, а просто чекає.

```rust
//! Meters that answer slowly, or never.

use std::thread;
use std::time::Duration;

/// A meter in the house, asked by radio.
#[derive(Clone)]
pub struct Meter {
    pub name: String,
    pub value: u32,
    /// How long the answer takes.
    pub delay: Duration,
}

/// The four meters of a house: together they need a second.
pub fn house() -> Vec<Meter> {
    [
        ("kitchen", 1204, 300),
        ("bath", 87, 100),
        ("garage", 540, 200),
        ("cellar", 2310, 400),
    ]
    .map(|(name, value, millis)| Meter {
        name: name.to_string(),
        value,
        delay: Duration::from_millis(millis),
    })
    .to_vec()
}

/// Ask a meter and wait for the answer. The thread can do nothing else meanwhile.
pub fn ask(meter: &Meter) -> u32 {
    thread::sleep(meter.delay);
    meter.value
}
```

У `src/main.rs` спершу простий спосіб:

```rust
mod meters;

use std::env;
use std::process::ExitCode;
use std::time::Instant;

use meters::{Meter, ask, house};

/// One after the other: the times add up.
fn one_by_one(meters: &[Meter]) -> Vec<(String, u32)> {
    meters
        .iter()
        .map(|meter| (meter.name.clone(), ask(meter)))
        .collect()
}
```

```rust
fn main() -> ExitCode {
    let command = env::args().nth(1).unwrap_or_default();
    let start = Instant::now();
    match command.as_str() {
        "one-by-one" => {
            for (name, value) in one_by_one(&house()) {
                println!("{name}: {value}");
            }
        }
        _ => {
            eprintln!("error: usage: one-by-one | threads | tasks | district | watch");
            return ExitCode::from(2);
        }
    }
    println!("{} ms", start.elapsed().as_millis());
    ExitCode::SUCCESS
}
```

`cargo run -- one-by-one` триває секунду: 300 + 100 + 200 + 400.

### Крок 2: на кожен лічильник потік

**Потік** (thread) — це окрема лінія роботи. Кожен іде своїм кодом згори донизу, а операційна система виконує багато потоків
водночас.

```rust
/// One thread for each meter. The answers come in the order in which they are ready.
fn with_threads(meters: &[Meter]) -> Vec<(String, u32)> {
    let (sender, receiver) = mpsc::channel();
    let mut answers = Vec::new();
    thread::scope(|scope| {
        for meter in meters {
            let sender = sender.clone();
            scope.spawn(move || {
                let value = ask(meter);
                let _ = sender.send((meter.name.clone(), value));
            });
        }
        drop(sender);
        for answer in receiver {
            answers.push(answer);
        }
    });
    answers
}
```

Угорі додайте `use std::sync::mpsc;` і `use std::thread;`, а в `main` гілку `"threads"`, схожу на першу.

- `scope.spawn(замикання)` запускає потік. **Область (scope) закінчується лише тоді, коли закінчилися всі її потоки.** Тому їм
  можна позичати `meters`: вони не зникнуть, доки потоки працюють.
- **Канал** переносить значення з потоку в потік. `mpsc` означає «багато відправників, один отримувач», тож кожен потік дістає
  свій клон відправника.
- `for answer in receiver` чекає на наступну відповідь і закінчується, коли **не лишилося жодного відправника**. Потоки
  відпускають свої, коли завершаться, а найпершого відпускаєте ви самі: `drop(sender)`.
- `send` не вдається, лише якщо ніхто вже не отримує. Тут такого не буває, тож `let _ =` відкидає результат.

Якщо в потоку лише один результат, канал не потрібен: `spawn` повертає дескриптор (handle), а `handle.join()` чекає й віддає
те, що повернуло замикання, або `Err`, якщо потік запанікував.

Є й `thread::spawn` без області. Такий потік може пережити функцію, яка його запустила, тож позичати йому не можна нічого:
усе він забирає через `move`. Значення з кількома власниками тоді загортають в `Arc`, який рахує власників і звільняє значення
після останнього.

### Крок 3: одне значення на всі потоки

Скільки лічильників питають в одну й ту саму мить? Усі потоки мають змінювати одне число.
Рядок із `mpsc` стає таким: `use std::sync::{Mutex, PoisonError, mpsc};`.

```rust
/// How many meters are being asked now, and the most there ever were.
#[derive(Default)]
struct Busy {
    now: u32,
    most: u32,
}
```

```rust
/// Lock, change, unlock: the guard goes away at the end of this function.
fn change(busy: &Mutex<Busy>, how: impl FnOnce(&mut Busy)) {
    let mut guard = busy.lock().unwrap_or_else(PoisonError::into_inner);
    how(&mut guard);
}
```

`Mutex` тримає значення й дає його **по одному потоку за раз**. `lock()` чекає на свою чергу й повертає *guard* (вартового);
через нього ви дістаєтеся до значення. Коли guard виходить з області видимості, може заходити наступний. Тому тримайте його
недовго й ніколи не тоді, коли чекаєте на щось повільне.

`lock()` повертає `Err`, якщо інший потік запанікував, тримаючи замок. Наш лічильник і тоді придатний, а
`PoisonError::into_inner` каже: «усе одно дай».

```rust
/// One thread for each meter. The answers come in the order in which they are ready.
fn with_threads(meters: &[Meter]) -> (Vec<(String, u32)>, u32) {
    let busy = Mutex::new(Busy::default());
    let (sender, receiver) = mpsc::channel();
    let mut answers = Vec::new();
    thread::scope(|scope| {
        for meter in meters {
            let sender = sender.clone();
            let busy = &busy;
            scope.spawn(move || {
                change(busy, |busy| {
                    busy.now += 1;
                    busy.most = busy.most.max(busy.now);
                });
                let value = ask(meter);
                change(busy, |busy| busy.now -= 1);
                let _ = sender.send((meter.name.clone(), value));
            });
        }
        drop(sender);
        for answer in receiver {
            answers.push(answer);
        }
    });
    let most = busy
        .into_inner()
        .unwrap_or_else(PoisonError::into_inner)
        .most;
    (answers, most)
}
```

`into_inner()` дістає значення, коли потоків уже немає. Виведіть `most` у `main`:

```text
at most 4 at once
```

### Крок 4: задачі

Потік коштує пам'яті й часу на запуск. Для тисячі лічильників, на які ми лише чекаємо, є щось легше: **задача** (task). Кілька
потоків ділять між собою всі задачі, а задача, яка чекає, віддає свій потік іншим.

```bash
cargo add tokio@1.54.2 --no-default-features --features macros,rt-multi-thread,signal,time
cargo add tokio-util@0.7.20 --no-default-features
```

У `meters.rs`:

```rust
/// A meter with an empty battery.
pub fn silent() -> Meter {
    Meter {
        name: "garden".to_string(),
        value: 0,
        delay: Duration::from_hours(1),
    }
}

/// A whole district: `count` meters that need 200 milliseconds each.
pub fn district(count: u32) -> Vec<Meter> {
    (0..count)
        .map(|number| Meter {
            name: format!("meter {number}"),
            value: number,
            delay: Duration::from_millis(200),
        })
        .collect()
}

/// Ask a meter. While the answer is on its way, the thread is free for other tasks.
pub async fn ask_async(meter: &Meter) -> u32 {
    tokio::time::sleep(meter.delay).await;
    meter.value
}
```

**Виклик `async fn` ще нічого не робить.** Ви отримуєте *future*, роботу, яка виконується лише тоді, коли на неї чекають через
`.await`. На кожному `.await` задача може стати на паузу, і в цьому потоці працюватиме інша.

У `main.rs` додайте `Duration` у `use` для `std::time`, а `ask_async`, `district`, `silent` — у `use meters::{...}`:

```rust
use tokio::task::JoinSet;
use tokio::time::{sleep, timeout};
use tokio_util::sync::CancellationToken;

/// How long we wait for one meter.
const LIMIT: Duration = Duration::from_millis(500);

/// One task for each meter. `None` is a meter that did not answer within `limit`.
async fn with_tasks(meters: Vec<Meter>, limit: Duration) -> Vec<(String, Option<u32>)> {
    let mut set = JoinSet::new();
    for meter in meters {
        set.spawn(async move {
            let value = timeout(limit, ask_async(&meter)).await.ok();
            (meter.name, value)
        });
    }
    let mut answers = Vec::new();
    while let Some(done) = set.join_next().await {
        match done {
            Ok(answer) => answers.push(answer),
            Err(error) => eprintln!("a task failed: {error}"),
        }
    }
    answers
}
```

- `ask_async(&a).await; ask_async(&b).await;` знову було б по черзі. `set.spawn` запускає задачу, яка працює поруч з іншими.
  `join_next` віддає результати в тому порядку, у якому вони готові.
- Запущена задача може пережити функцію, тож свої дані вона забирає через `async move`.
- **`timeout(limit, future)`** чекає на future, але не довше за `limit`. Коли час вийшов, future знищується, а отже,
  скасовується: далі свого `.await` вона вже не піде. `.ok()` робить із результату `Option`.
- `join_next` дає `Err`, коли задача запанікувала. Решта задач працює далі.

`main` стає `#[tokio::main] async fn main()`: так запускається tokio, *середовище виконання* (runtime), яке розподіляє задачі.
Гілки:

```rust
        "tasks" => {
            let mut meters = house();
            meters.push(silent());
            for (name, value) in with_tasks(meters, LIMIT).await {
                match value {
                    Some(value) => println!("{name}: {value}"),
                    None => println!("{name}: no answer"),
                }
            }
        }
        "district" => {
            let answers = with_tasks(district(1000), LIMIT).await;
            let silent = answers.iter().filter(|(_, value)| value.is_none()).count();
            println!("{} meters asked, {silent} silent", answers.len());
        }
```

### Крок 5: робота, яку можна зупинити

У сервера часто є робота у фоні. Ця питає всі лічильники знову й знову:

```rust
/// Ask all meters again and again until `stop`. Returns how many rounds were finished.
async fn watch(meters: Vec<Meter>, pause: Duration, stop: CancellationToken) -> u32 {
    let mut rounds = 0;
    loop {
        let answers = with_tasks(meters.clone(), LIMIT).await;
        rounds += 1;
        println!("round {rounds}: {} answers", answers.len());
        tokio::select! {
            () = stop.cancelled() => return rounds,
            () = sleep(pause) => {}
        }
    }
}
```

**`select!` чекає на кілька future водночас.** Перемагає перша готова, і виконується її гілка. Решта знищується, тобто
скасовується. Гілка може й узяти значення: `message = receiver.recv() => ...`.

[Що стається з роботою, коли першим приходить сигнал зупинки](pictures.yaml#select-cancel)

Подивіться, **де** ми чекаємо на `stop`: лише в паузі між двома обходами. Розпочатий обхід завжди доходить до кінця. Якби в
`select!` стояв сам обхід, його могло б обірвати посередині.

```rust
/// Watch the house until Ctrl+C.
async fn watch_until_ctrl_c() {
    let stop = CancellationToken::new();
    let watcher = tokio::spawn(watch(house(), Duration::from_secs(1), stop.clone()));
    if let Err(error) = tokio::signal::ctrl_c().await {
        eprintln!("cannot wait for Ctrl+C: {error}");
    }
    println!("stopping after this round");
    stop.cancel();
    match watcher.await {
        Ok(rounds) => println!("finished: {rounds} rounds, none cut short"),
        Err(error) => eprintln!("the watcher failed: {error}"),
    }
}
```

`CancellationToken` — це прапорець, спільний для всіх його клонів: хто викликає `cancel()`, той будить усіх, хто чекає в
`cancelled()`. Додайте гілку `"watch" => watch_until_ctrl_c().await,` і за кілька обходів натисніть Ctrl+C:

```text
round 1: 4 answers
round 2: 4 answers
round 3: 4 answers
stopping after this round
finished: 3 rounds, none cut short
```

Дочекатися `watcher` наприкінці важливо: коли `main` повертається, усі задачі просто зникають, завершені чи ні.

> Один кухар ставить чайник, доки той гріється, ріже овочі й повертається на свист: це задачі. Ріже він не швидше, просто не
> стоїть без діла. Двоє кухарів, які ріжуть водночас, — це потоки. А єдиний добрий ніж, який може тримати лише один із них, —
> це `Mutex`. Де порівняння не працює: кухаря можна гукнути посеред нарізання. Задача, яка обчислює й не доходить до `.await`,
> нікого не чує.

## 4. Зламайте

**Забудьте `drop(sender)`.** Програма компілюється, питає всі лічильники й зависає назавжди: один відправник лишився, тож цикл
`for` чекає на його повідомлення. Зупиніть її клавішами Ctrl+C.

**Рахуйте без `Mutex`.** Поставте `let mut asked = 0;` перед областю, `let count = &mut asked;` у циклі `for` поруч із
`let busy = &busy;`, а `*count += 1;` у потоці (просте `asked += 1;` скопіювало б число в `move`-замикання):

```text
error[E0499]: cannot borrow `asked` as mutable more than once at a time
```

Два потоки, які в одну мить змінюють те саме число, можуть загубити одну зі змін. Це називають **гонкою даних** (data race), і
видно її було б лише час від часу. Тут її ловить уже знайоме правило: один `&mut` за раз.

**Заблокуйте задачу.** В `ask_async` напишіть `thread::sleep(meter.delay);` замість рядка з `.await` і запустіть `district`. На
комп'ютері з 32 потоками процесора вийшло:

```text
1000 meters asked, 0 silent
6403 ms
```

Що менше у вас потоків процесора, то довше це триватиме. `thread::sleep` свого потоку не віддає, тож водночас питають лише
стільки лічильників, скільки є потоків. Обмеження часу теж не рятує: задачу, яка ніколи не стає на паузу, зупинити не можна. І
ніщо вас про це не попереджає.

## Короткі правила

- Треба чекати на багато речей: задачі. Треба багато рахувати: потоки, а всередині задачі `tokio::task::spawn_blocking`.
- У задачі нічого, що блокує: ні `std::thread::sleep`, ні довгих обчислень.
- Кожне чекання на щось іззовні має межу.
- Замок тримайте недовго й ніколи під час `.await`. Якщо потрібні два замки, беріть їх усюди в тому самому порядку. Інакше два
  потоки можуть вічно чекати один на одного: це **взаємне блокування** (deadlock). Компілятор його не знайде.
- Черга між задачами має розмір: `tokio::sync::mpsc::channel(32)`. Коли вона повна, відправник чекає, а пам'ять не
  переповнюється.
- Перш ніж покласти future в `select!`, спитайте: що пропаде, якщо вона зупиниться тут? `recv()` не губить нічого. У
  документації про це пише розділ «Cancel safety».
- Знищення дескриптора `tokio::spawn` задачу не зупиняє. Знищення `JoinSet` зупиняє всі його задачі.

## 5. Ваша черга

Сім задач у [`code/src/lib.rs`](code/src/lib.rs): суми в кількох потоках, результати, які повертаються по порядку, лічильник для
багатьох потоків, роботи водночас, обмеження часу й збирач, який можна зупинити.

```bash
cargo test -p concurrency -- --ignored
```

Тести зі `start_paused` мають власний годинник: коли всі задачі чекають, він перестрибує вперед. Тож тест на десять секунд не
забирає часу.

Застрягли? Є [підказки](hints.uk.md); відкривайте по одній.

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

- `RwLock` пускає багато читачів або одного, хто пише. Атомарний тип, як-от `AtomicU64`, — це одне число, яке потоки можуть
  змінювати без замка.
- Компілятор знає, які типи можна передати в інший потік (`Send`), а якими можна користуватися спільно (`Sync`). `Rc` не є ні
  тим, ні іншим.
- За бажанням: «Володіння: глибше» показує `Arc`, `Rc` і структури, які тримають позичене значення.
