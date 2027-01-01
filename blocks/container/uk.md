# Ваш сервіс у контейнері

> **Спочатку потрібно:** [Сервіс для реальних користувачів](../service/uk.md).

Ваш сервіс працює на вашому комп'ютері, бо там випадково є все потрібне: Rust, правильні версії, налаштування. На іншій машині
нічого цього немає. *Образ контейнера* — це один пакунок із програмою та всім, що їй потрібно, і більше ні з чим.

**Коротко:** один етап компілює, другий отримує лише готову програму. Вона працює від звичайного користувача, її дані живуть поза
контейнером, а Docker може спитати, як вона почувається.

**Нове тут:** `Dockerfile`, етапи, `.dockerignore`, порти, томи, `HEALTHCHECK`.

Цей блок необов'язковий. Беріть його, коли сервіс має працювати на іншій машині. Вам потрібен Docker; перевірте командою
`docker version`, що відповідають і клієнт, і сервер. Перше збирання завантажує близько 350 МБ й триває кілька хвилин.

## 1. Запустіть

Зберіть образ у кореневій теці курсу. Крапка в кінці належить до команди:

```bash
docker build -f blocks/container/code/Dockerfile -t meterbook .
```

Імпортуйте показники в *том* (volume), сховище з назвою `meterbook-data`, і запустіть сервіс:

```bash
docker run --rm -v meterbook-data:/data -v "$PWD/blocks/container/code/data/readings.txt:/readings.txt:ro" meterbook import /readings.txt
docker run -d --name meterbook -p 127.0.0.1:3000:3000 -v meterbook-data:/data meterbook
```

```bash
curl http://127.0.0.1:3000/report
docker ps --filter name=meterbook
docker logs meterbook
```

За кілька секунд `docker ps` покаже `(healthy)`. Журнал вам уже знайомий: по одному об'єкту JSON на рядок.

## 2. Передбачте

Запишіть відповіді, а тоді спробуйте:

1. `docker rm -f meterbook` видаляє контейнер. Якщо запустити новий тією самою командою, чи будуть показники на місці?
2. А якщо пропустити `-v meterbook-data:/data`?
3. Ви хочете роззирнутися всередині: `docker exec -it meterbook sh`. Що ви побачите?

<details>
<summary>Відповіді</summary>

1. Так. Показники лежать у томі, а том не належить жодному контейнеру.
2. Ні: `nothing to compare yet`. Без тому файл записується в контейнер і зникає разом із ним.
3. Помилку. Оболонки в цьому образі немає:

```text
exec: "sh": executable file not found in $PATH
```

</details>

## 3. Зберіть

Тепер для вашого власного `meterbook`. Обидва файли кладуть поруч із його `Cargo.toml`.

### Крок 1: що може бачити збирання

`docker build .` спершу передає теку Docker. А у вашій теці є ще `target` на гігабайти, база, можливо, файл із паролями. Тому
`.dockerignore` спочатку забороняє все, а потім дозволяє потрібне:

```dockerignore
# Nothing goes into the build, except what is listed with `!`.
*
!Cargo.toml
!Cargo.lock
!build.rs
!src
!migrations
```

### Крок 2: два етапи

Файл називається `Dockerfile`. Перша його половина:

```dockerfile
# Stage 1: the Rust tools compile the server. Nothing of this stage reaches the finished image.
FROM rust:1.100-slim-trixie@sha256:bdf548b9314415469f081d13981d641e7720fb716ca288af2006993cdf8fd819 AS build
WORKDIR /src
COPY Cargo.toml Cargo.lock build.rs ./
COPY src ./src
COPY migrations ./migrations
# The cache mounts keep downloads and compiled crates between builds, outside the image.
# The folder /src/target is gone after this step, so the program is copied out of it.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/src/target \
    cargo build --release --locked --bin server \
    && install -D target/release/server /out/server \
    && mkdir /out/data
```

- `FROM` починає етап: це образ, від якого відштовхуються. Після двокрапки стоїть *тег*, і завтра хтось може спрямувати його на
  інший образ. `@sha256:...` — це відбиток образу, він завжди означає той самий. Змінюйте його свідомо або доручіть
  підказувати це інструменту.
- `RUN` виконує команду під час збирання, `COPY` додає файли.
- `--locked` бере точно ті версії, що у вашому `Cargo.lock`, або зупиняється.
- Без кеш-монтувань після кожної дрібної зміни всі крейти компілювалися б наново.

### Крок 3: лише готова програма

```dockerfile
# Stage 2: a C library, certificates and our program. No shell, no package manager.
FROM gcr.io/distroless/cc-debian13:nonroot@sha256:147226966a55b5d45e282d5c504872f2b0abcc2ef2a3a7eba44f8e175f872bdd
COPY --from=build /out/server /usr/local/bin/server
# The folder for the database belongs to the user of the service.
COPY --from=build --chown=nonroot:nonroot /out/data /data
ENV METERBOOK__ADDRESS=0.0.0.0:3000 METERBOOK__DATABASE=/data/readings.db
USER nonroot
EXPOSE 3000
HEALTHCHECK --interval=10s --timeout=3s --start-period=5s CMD ["server", "healthcheck"]
ENTRYPOINT ["server"]
CMD ["serve"]
```

- **Новий `FROM` починає без нічого з першого етапу.** `COPY --from=build` приносить лише програму й порожню теку. Готовий образ
  має 14 МБ для завантаження і 54 МБ на диску; самі лише інструменти Rust додали б 300 МБ до кожного завантаження.
- Це *distroless*-образ: без оболонки й без менеджера пакетів. Менше оновлювати, і зловмисник не знайде інструментів.
- `USER nonroot`: якщо хтось зламає вашу програму, він не стане адміністратором контейнера. Такий користувач не може писати будь-куди,
  тому `/data` належить саме йому.
- `ENTRYPOINT` — це програма, `CMD` — її аргументи, якщо ви не дали своїх. Тож `docker run meterbook import ...` теж працює.
- `EXPOSE` лише документує порт. Відкриває його `-p`.

**Навіщо `0.0.0.0`?** У контейнера своя мережа й свій `127.0.0.1`. Те, що приходить ззовні через `-p`, туди не потрапляє. Тому
всередині сервіс слухає `0.0.0.0`, а ззовні `-p 127.0.0.1:3000:3000` вирішує, що зайти може лише ваша машина.

[Від вашого коду до контейнера, що працює](pictures.yaml#stages)

### Крок 4: зберіть і запустіть

```bash
docker build -t meterbook .
docker run -d --name meterbook -p 127.0.0.1:3000:3000 -v meterbook-data:/data meterbook
docker stop meterbook
docker logs meterbook
```

(Спершу `docker rm -f meterbook`, якщо контейнер із розділу 1 ще працює.) Останні рядки кажуть `stopping` і `stopped`:
`docker stop` надсилає `SIGTERM`, і ваша чиста зупинка працює й тут.

Кожні десять секунд `HEALTHCHECK` запускає `server healthcheck` *усередині* контейнера. Важить код завершення: 0 — працездатний, 1 —
ні. `curl` там немає, і тепер стало в пригоді те, що ваша програма вміє спитати сама себе. Сам Docker лише показує результат; інші
системи замінюють контейнер, який довго непрацездатний.

> Набір для приготування страви приїздить в одній коробці: рівно те, що треба, відміряне, а зверху рецепт. Кухня, де коробку
> збирали, з її ножами й вагами, лишилася там, де була (перший етап). Плита згодиться будь-яка. Де порівняння не працює: коробку
> використовують один раз. З одного образу можна запустити сотню контейнерів, і всі вони однакові. А того, що вони запишуть, у
> коробці немає: для цього потрібен том.

## 4. Зламайте

**Слухайте не ту адресу.**

```bash
docker rm -f meterbook
docker run -d --name meterbook -e METERBOOK__ADDRESS=127.0.0.1:3000 -p 127.0.0.1:3000:3000 meterbook
curl http://127.0.0.1:3000/report
```

```text
curl: (56) Recv failure: Connection reset by peer
```

А проте `docker ps` за якийсь час каже: `Up 14 seconds (healthy)`. Перевірка працює всередині, де `127.0.0.1` — це сам сервіс. Тож
працездатний контейнер означає лише, що з програмою все гаразд, а не що до неї можна дістатися. Спитайте раз і ззовні.

**Запишіть `ENTRYPOINT` без списку.** Замініть два останні рядки на `ENTRYPOINT server serve`, зберіть і запустіть без `-d`:

```text
exec: "/bin/sh": stat /bin/sh: no such file or directory
```

Без дужок Docker запускає `/bin/sh -c "server serve"`, а оболонки тут немає. В образі, де вона є, помилка гірша, бо її не видно:
`SIGTERM` отримує оболонка й далі не передає. Тоді кожна зупинка триває десять секунд і закінчується через `SIGKILL`.

## Короткі правила

- Два етапи: один компілює, готовий отримує програму.
- `.dockerignore` забороняє все, а потім дозволяє окремі файли.
- Образи фіксуйте відбитком, крейти — через `Cargo.lock` і `--locked`.
- Не root. Без оболонки, якщо вона не потрібна.
- Що має вижити, те йде в том.
- `ENTRYPOINT` і `CMD` пишіть списками.
- **Жодних таємниць в образі**, ні через `ENV`, ні через `ARG`: хто має образ, той їх прочитає. Передавайте їх контейнеру під
  час запуску.
- `-p 127.0.0.1:3000:3000` для своєї машини; просте `-p 3000:3000` відкриває порт усій мережі.

## 5. Ваша черга

Шість задач у [`code/src/lib.rs`](code/src/lib.rs): ви пишете інспектора, який читає Dockerfile. Яка частина стане образом? Чи його
зафіксовано, чи працює він від root, чи отримає `SIGTERM`, чи не видає таємниць? Docker для цього не потрібен.

```bash
cargo test -p container -- --ignored
```

Щоб перевірити ще й власний `Dockerfile`, додайте в [`code/tests/exercises.rs`](code/tests/exercises.rs) тест, який читає
файл через `std::fs::read_to_string` і викликає на ньому `runs_as_root`, `gets_sigterm` та `secrets`. Застрягли? Є
[підказки](hints.uk.md); відкривайте по одній.

Наприкінці приберіть за собою. Друга команда видаляє показники в томі:

```bash
docker rm -f meterbook
docker volume rm meterbook-data
```

## 6. Перевірте себе

[Самоперевірка](self-check.uk.md).

## 7. Глибше

- Образ збирають для одного типу процесора. Малому комп'ютеру з ARM потрібен свій: `docker build --platform linux/arm64`.
- Коли таємниця потрібна самому збиранню, наприклад для приватного реєстру, є `RUN --mount=type=secret`. В образі від неї нічого не
  лишається.
