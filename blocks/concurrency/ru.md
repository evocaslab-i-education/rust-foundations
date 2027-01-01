# Конкурентность и async

> **Сначала нужно:** Итераторы и замыкания, Первый веб-сервис.

Meterbook ждёт, пока человек введёт каждое значение. Некоторые счётчики умеют отвечать по радио, но медленно, а тот, у
которого села батарейка, не ответит никогда. Если программа спрашивает их по очереди, она в основном стоит и ждёт.

**Коротко:** потоки и задачи позволяют ждать много вещей одновременно. Компилятор не пропустит программу, в которой двое
из них могли бы испортить друг другу данные. У каждого ожидания есть предел, а каждую фоновую работу можно остановить.

**Новое здесь:** потоки, каналы, `Mutex` для потоков, задачи и `JoinSet`, ограничение времени, `select!`, аккуратная
остановка. В первом веб-сервисе `async` и `Arc<Mutex<...>>` были рецептами; теперь вы узнаете, что за ними стоит.

## 1. Запустите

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

Те же ответы, но быстрее и в другом порядке. (Ваше время может отличаться на несколько миллисекунд.)

## 2. Предскажите

Четырём счётчикам нужно 300, 100, 200 и 400 миллисекунд. `tasks` спрашивает ещё и пятый, в саду, с пустой батарейкой.
Каждого счётчика программа ждёт не больше 500 миллисекунд. `district` спрашивает тысячу счётчиков, каждому из которых
нужно 200 миллисекунд. Сколько займёт каждая команда?

```bash
cargo run -p concurrency -- tasks
cargo run -p concurrency -- district
```

<details>
<summary>Ответы</summary>

Около 500 и около 250 миллисекунд. В `tasks` всё длится столько же, сколько самое медленное: предел для сада. Тысяча
счётчиков занимает чуть больше времени, чем один, потому что все они ждут одновременно.

</details>

## 3. Соберите

Новая маленькая программа, чтобы ничто не отвлекало: `cargo new ask-meters`.

### Шаг 1: медленные счётчики

Файл `src/meters.rs` заменяет радио. Он только притворяется: не спрашивает устройство, а просто ждёт.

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

В `src/main.rs` сначала простой способ:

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

`cargo run -- one-by-one` занимает секунду: 300 + 100 + 200 + 400.

### Шаг 2: на каждый счётчик поток

**Поток** (thread) — это отдельная линия работы. Каждый идёт по своему коду сверху вниз, а операционная система
выполняет много потоков одновременно.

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

Вверху добавьте `use std::sync::mpsc;` и `use std::thread;`, а в `main` ветку `"threads"`, похожую на первую.

- `scope.spawn(замыкание)` запускает поток. **Область (scope) заканчивается, только когда закончились все её потоки.**
  Поэтому им можно заимствовать `meters`: они не исчезнут, пока потоки работают.
- **Канал** переносит значения из потока в поток. `mpsc` означает «много отправителей, один получатель», поэтому каждый
  поток получает свой клон отправителя.
- `for answer in receiver` ждёт следующего ответа и заканчивается, когда **не осталось ни одного отправителя**. Потоки
  отпускают своих, когда завершаются, а самого первого отпускаете вы сами: `drop(sender)`.
- `send` не удаётся, только если никто уже не получает. Здесь такого не бывает, поэтому `let _ =` отбрасывает результат.

Если у потока только один результат, канал не нужен: `spawn` возвращает дескриптор (handle), а `handle.join()` ждёт и
отдаёт то, что вернуло замыкание, или `Err`, если поток запаниковал.

Есть и `thread::spawn` без области. Такой поток может пережить функцию, которая его запустила, поэтому заимствовать ему
нельзя ничего: всё он забирает через `move`. Значения с несколькими владельцами тогда оборачивают в `Arc`, который
считает владельцев и освобождает значение после последнего.

### Шаг 3: одно значение на все потоки

Сколько счётчиков спрашивают в один и тот же момент? Все потоки должны менять одно число. Строка с `mpsc` становится
такой: `use std::sync::{Mutex, PoisonError, mpsc};`.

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

`Mutex` хранит значение и даёт его **по одному потоку за раз**. `lock()` ждёт своей очереди и возвращает *guard*
(стража); через него вы добираетесь до значения. Когда guard выходит из области видимости, может заходить следующий.
Поэтому держите его недолго и никогда не тогда, когда ждёте чего-то медленного.

`lock()` возвращает `Err`, если другой поток запаниковал, удерживая блокировку. Наш счётчик и тогда годен, а
`PoisonError::into_inner` говорит: «всё равно дай».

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

`into_inner()` достаёт значение, когда потоков уже нет. Выведите `most` в `main`:

```text
at most 4 at once
```

### Шаг 4: задачи

Поток стоит памяти и времени на запуск. Для тысячи счётчиков, которых мы только ждём, есть кое-что легче: **задача**
(task). Несколько потоков делят между собой все задачи, а задача, которая ждёт, отдаёт свой поток другим.

```bash
cargo add tokio@1.54.2 --no-default-features --features macros,rt-multi-thread,signal,time
cargo add tokio-util@0.7.20 --no-default-features
```

В `meters.rs`:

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

**Вызов `async fn` ещё ничего не делает.** Вы получаете *future*, работу, которая выполняется, только когда её ждут
через `.await`. На каждом `.await` задача может встать на паузу, и в этом потоке будет работать другая.

В `main.rs` добавьте `Duration` в `use` для `std::time`, а `ask_async`, `district`, `silent` — в `use meters::{...}`:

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

- `ask_async(&a).await; ask_async(&b).await;` снова было бы по очереди. `set.spawn` запускает задачу, которая работает
  рядом с другими. `join_next` отдаёт результаты в том порядке, в котором они готовы.
- Запущенная задача может пережить функцию, поэтому свои данные она забирает через `async move`.
- **`timeout(limit, future)`** ждёт future, но не дольше `limit`. Когда время вышло, future уничтожается, а значит,
  отменяется: дальше своего `.await` она уже не пойдёт. `.ok()` делает из результата `Option`.
- `join_next` даёт `Err`, когда задача запаниковала. Остальные задачи работают дальше.

`main` становится `#[tokio::main] async fn main()`: так запускается tokio, *среда выполнения* (runtime), которая
распределяет задачи. Ветки:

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

### Шаг 5: работа, которую можно остановить

У сервера часто есть работа в фоне. Эта спрашивает все счётчики снова и снова:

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

**`select!` ждёт несколько future одновременно.** Побеждает первая готовая, и выполняется её ветка. Остальные
уничтожаются, то есть отменяются. Ветка может и взять значение: `message = receiver.recv() => ...`.

[Что происходит с работой, когда первым приходит сигнал остановки](pictures.yaml#select-cancel)

Посмотрите, **где** мы ждём `stop`: только в паузе между двумя обходами. Начатый обход всегда доходит до конца. Если бы
в `select!` стоял сам обход, его могло бы оборвать посередине.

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

`CancellationToken` — это флажок, общий для всех его клонов: кто вызывает `cancel()`, тот будит всех, кто ждёт в
`cancelled()`. Добавьте ветку `"watch" => watch_until_ctrl_c().await,` и через несколько обходов нажмите Ctrl+C:

```text
round 1: 4 answers
round 2: 4 answers
round 3: 4 answers
stopping after this round
finished: 3 rounds, none cut short
```

Дождаться `watcher` в конце важно: когда `main` возвращается, все задачи просто исчезают, завершённые или нет.

> Один повар ставит чайник, пока тот греется, режет овощи и возвращается на свист: это задачи. Режет он не быстрее,
> просто не стоит без дела. Двое поваров, которые режут одновременно, — это потоки. А единственный хороший нож, который
> может держать только один из них, — это `Mutex`. Где сравнение не работает: повара можно окликнуть посреди нарезки.
> Задача, которая вычисляет и не доходит до `.await`, никого не слышит.

## 4. Сломайте

**Забудьте `drop(sender)`.** Программа компилируется, спрашивает все счётчики и зависает навсегда: один отправитель
остался, поэтому цикл `for` ждёт его сообщения. Остановите её клавишами Ctrl+C.

**Считайте без `Mutex`.** Поставьте `let mut asked = 0;` перед областью, `let count = &mut asked;` в цикле `for` рядом с
`let busy = &busy;`, а `*count += 1;` в потоке (простое `asked += 1;` скопировало бы число в `move`-замыкание):

```text
error[E0499]: cannot borrow `asked` as mutable more than once at a time
```

Два потока, которые в один момент меняют одно и то же число, могут потерять одно из изменений. Это называют **гонкой
данных** (data race), и видно её было бы лишь время от времени. Здесь её ловит уже знакомое правило: один `&mut` за раз.

**Заблокируйте задачу.** В `ask_async` напишите `thread::sleep(meter.delay);` вместо строки с `.await` и запустите
`district`. На компьютере с 32 потоками процессора вышло:

```text
1000 meters asked, 0 silent
6403 ms
```

Чем меньше у вас потоков процессора, тем дольше это займёт. `thread::sleep` свой поток не отдаёт, поэтому одновременно
спрашивают лишь столько счётчиков, сколько есть потоков. Ограничение времени тоже не спасает: задачу, которая никогда не
встаёт на паузу, остановить нельзя. И ничто вас об этом не предупреждает.

## Короткие правила

- Нужно ждать много вещей: задачи. Нужно много считать: потоки, а внутри задачи `tokio::task::spawn_blocking`.
- В задаче ничего, что блокирует: ни `std::thread::sleep`, ни долгих вычислений.
- У каждого ожидания чего-то снаружи есть предел.
- Блокировку держите недолго и никогда во время `.await`. Если нужны две блокировки, берите их везде в одном и том же
  порядке. Иначе два потока могут вечно ждать друг друга: это **взаимная блокировка** (deadlock). Компилятор её не
  найдёт.
- У очереди между задачами есть размер: `tokio::sync::mpsc::channel(32)`. Когда она полна, отправитель ждёт, а память не
  переполняется.
- Прежде чем класть future в `select!`, спросите: что пропадёт, если она остановится здесь? `recv()` не теряет ничего. В
  документации об этом пишет раздел «Cancel safety».
- Уничтожение дескриптора `tokio::spawn` задачу не останавливает. Уничтожение `JoinSet` останавливает все его задачи.

## 5. Ваша очередь

Семь задач в [`code/src/lib.rs`](code/src/lib.rs): суммы в нескольких потоках, результаты, которые возвращаются по
порядку, счётчик для многих потоков, работы одновременно, ограничение времени и сборщик, который можно остановить.

```bash
cargo test -p concurrency -- --ignored
```

У тестов со `start_paused` собственные часы: когда все задачи ждут, они перепрыгивают вперёд. Поэтому тест на десять
секунд не занимает времени.

Застряли? Есть [подсказки](hints.ru.md), открывайте по одной.

## 6. Проверьте себя

[Самопроверка](self-check.ru.md).

## 7. Глубже

- `RwLock` пускает много читателей или одного пишущего. Атомарный тип, например `AtomicU64`, — это одно число, которое
  потоки могут менять без блокировки.
- Компилятор знает, какие типы можно передать в другой поток (`Send`), а какими можно пользоваться совместно (`Sync`).
  `Rc` не является ни тем, ни другим.
- По желанию: «Владение: глубже» показывает `Arc`, `Rc` и структуры, которые хранят заимствованное значение.
