# Rust Foundations

Напишіть першу програму на Rust і розвиньте її до вебсервісу. Для тих, хто вперше береться за Rust, зокрема якщо ви вже
програмуєте іншою мовою. Безкоштовно. Потрібен комп'ютер; перед першим уроком треба встановити Rust.

Write your first Rust program, then grow it into a web service. For people who are new to Rust, also if you already
program in another language. Free. You need a computer; Rust has to be installed before the first lesson.

The course is in Ukrainian and English. A Russian translation is in the course folder, not on the site yet.
The course is a catalogue of atomic blocks (`blocks/<id>/`) with paths in `course.yaml` (format `course/1`).

Status: beta

Read it online: <https://evocaslab-i-education.github.io/rust-foundations/>

## Quick start

Встановіть Rust ([кроки нижче](#почніть-тут)) і запустіть першу програму в теці курсу.

Install Rust ([the steps](#start-here)) and run the first program in the course folder.

```bash
cargo run -p intro -- 1200 1340
```

## Почніть тут

Для першої вправи потрібен лише Rust: ні Git, ні uv, ні `just`. На Linux завантажень близько 315 МБ. Шлях для Linux ми
пройшли на чистій Ubuntu; кроки для Windows і macOS звірено з документацією Rust, але не запущено.

1. **Завантажте курс.** На [сторінці курсу](https://github.com/evocaslab-i-education/rust-foundations) натисніть **Code**, потім
   **Download ZIP**, і розпакуйте архів. **Має бути:** тека `rust-foundations-main` з файлом `course.yaml`. **Якщо ні:**
   Windows кладе одну таку теку в іншу; вам потрібна та, де лежить `course.yaml`.
2. **Встановіть компонувальник** (linker): без нього Rust не збере жодної програми.

   | Система | Що зробити |
   | --- | --- |
   | Ubuntu | у терміналі (Ctrl+Alt+T): `sudo apt install build-essential`; потрібен пароль адміністратора |
   | macOS | у Terminal: `xcode-select --install` |
   | Windows | нічого: на кроці 3 інсталятор Rust сам запропонує Visual Studio, погодьтеся; це кілька гігабайтів |

   **Має бути:** в Ubuntu і macOS `cc --version` друкує номер. **Якщо немає прав адміністратора:** спитайте викладача.
3. **Встановіть Rust** (якщо `cargo --version` уже друкує номер, пропустіть). У Windows завантажте й запустіть
   `rustup-init.exe` з [офіційної сторінки](https://rust-lang.org/tools/install/). У macOS і Linux рядок одразу запускає
   завантажений інсталятор, тому адреса має бути саме `sh.rustup.rs`:

   | Система | Рядок |
   | --- | --- |
   | macOS | `curl --proto '=https' --tlsv1.2 -sSf -o rustup-init.sh https://sh.rustup.rs && sh rustup-init.sh` |
   | Linux | `wget -O rustup-init.sh https://sh.rustup.rs && sh rustup-init.sh` |

   На запитання інсталятора натисніть Enter: підходить звичайне встановлення. Закрийте термінал і відкрийте новий.
   **Має бути:** `cargo --version` друкує номер. **Якщо `cargo` не знайдено:** закрийте всі вікна термінала або
   перезавантажте комп'ютер.
4. **Перейдіть у теку курсу:** `cd`, пробіл і шлях до теки, наприклад `cd ~/Downloads/rust-foundations-main`. В Ubuntu
   українською тека зветься `~/Завантаження`; у Windows клацніть теку правою кнопкою, **Copy as path**, і вставте шлях.
   **Має бути:** `ls` показує `course.yaml`. **Якщо ні:** повторіть `cd` з правильною текою.
5. **Запустіть програму:**

   ```bash
   cargo run -p intro -- 1200 1340
   ```

   **Має бути:** останній рядок `used 140`. **Якщо ``linker `cc` not found`` або `link.exe`:** поверніться до кроку 2.
   **Якщо `could not find Cargo.toml`:** поверніться до кроку 4.

Далі відкрийте блок [«Вступ»](blocks/intro/uk.md).

## Start here

The first exercise needs only Rust: no Git, no uv, no `just`. On Linux the downloads are about 315 MB. We followed the
Linux path on a clean Ubuntu; the steps for Windows and macOS were checked against the Rust documentation but not run.

1. **Download the course.** On the [course page](https://github.com/evocaslab-i-education/rust-foundations) press **Code**, then
   **Download ZIP**, and unpack the archive. **You should see:** a folder `rust-foundations-main` with the file
   `course.yaml`. **If not:** Windows puts one such folder inside another; you need the one that holds `course.yaml`.
2. **Install a linker:** without it Rust cannot build any program.

   | System | What to do |
   | --- | --- |
   | Ubuntu | in a terminal (Ctrl+Alt+T): `sudo apt install build-essential`; it asks for an administrator password |
   | macOS | in Terminal: `xcode-select --install` |
   | Windows | nothing: in step 3 the Rust installer offers Visual Studio itself, agree; it is several gigabytes |

   **You should see:** on Ubuntu and macOS `cc --version` prints a number. **If you have no administrator rights:** ask
   your teacher.
3. **Install Rust** (skip this if `cargo --version` already prints a number). On Windows download and run
   `rustup-init.exe` from the [official page](https://rust-lang.org/tools/install/). On macOS and Linux the line runs the
   downloaded installer at once, so the address must be exactly `sh.rustup.rs`:

   | System | Line |
   | --- | --- |
   | macOS | `curl --proto '=https' --tlsv1.2 -sSf -o rustup-init.sh https://sh.rustup.rs && sh rustup-init.sh` |
   | Linux | `wget -O rustup-init.sh https://sh.rustup.rs && sh rustup-init.sh` |

   When the installer asks, press Enter: the standard installation is right. Close the terminal and open a new one.
   **You should see:** `cargo --version` prints a number. **If `cargo` is not found:** close all terminal windows or
   restart the computer.
4. **Go to the course folder:** `cd`, a space and the path of the folder, for example
   `cd ~/Downloads/rust-foundations-main`. On Windows right-click the folder, **Copy as path**, and paste the path.
   **You should see:** `ls` lists `course.yaml`. **If not:** repeat `cd` with the right folder.
5. **Run the program:**

   ```bash
   cargo run -p intro -- 1200 1340
   ```

   **You should see:** `used 140` in the last line. **If it says ``linker `cc` not found`` or names `link.exe`:** go back
   to step 2. **If it says `could not find Cargo.toml`:** go back to step 4.

Then open the block [Intro](blocks/intro/en.md).

## Начните здесь

На русский переведены все уроки, кроме блоков «Ваш сервис в контейнере» (`container`) и «Прежде чем придут настоящие
пользователи» (`real-users`): они пока есть на украинском и английском. На сайте русского текста ещё нет, читайте его в
папке курса: в каждой папке `blocks/<id>/` это файл `ru.md`.

Для первого упражнения нужен только Rust: ни Git, ни uv, ни `just`. На Linux загрузка около 315 МБ. Путь для Linux мы
прошли на чистой Ubuntu; шаги для Windows и macOS сверены с документацией Rust, но не запускались.

1. **Скачайте курс.** На [странице курса](https://github.com/evocaslab-i-education/rust-foundations) нажмите **Code**, затем
   **Download ZIP**, и распакуйте архив. **Должно быть:** папка `rust-foundations-main` с файлом `course.yaml`. **Если
   нет:** Windows кладёт одну такую папку в другую; вам нужна та, где лежит `course.yaml`.
2. **Установите компоновщик** (linker): без него Rust не соберёт ни одной программы.

   | Система | Что сделать |
   | --- | --- |
   | Ubuntu | в терминале (Ctrl+Alt+T): `sudo apt install build-essential`; нужен пароль администратора |
   | macOS | в Terminal: `xcode-select --install` |
   | Windows | ничего: на шаге 3 установщик Rust сам предложит Visual Studio, согласитесь; это несколько гигабайтов |

   **Должно быть:** в Ubuntu и macOS `cc --version` печатает номер. **Если нет прав администратора:** спросите
   преподавателя.
3. **Установите Rust** (если `cargo --version` уже печатает номер, пропустите). В Windows скачайте и запустите
   `rustup-init.exe` с [официальной страницы](https://rust-lang.org/tools/install/). В macOS и Linux строка сразу
   запускает скачанный установщик, поэтому адрес должен быть именно `sh.rustup.rs`:

   | Система | Строка |
   | --- | --- |
   | macOS | `curl --proto '=https' --tlsv1.2 -sSf -o rustup-init.sh https://sh.rustup.rs && sh rustup-init.sh` |
   | Linux | `wget -O rustup-init.sh https://sh.rustup.rs && sh rustup-init.sh` |

   На вопрос установщика нажмите Enter: подходит обычная установка. Закройте терминал и откройте новый.
   **Должно быть:** `cargo --version` печатает номер. **Если `cargo` не найден:** закройте все окна терминала или
   перезагрузите компьютер.
4. **Перейдите в папку курса:** `cd`, пробел и путь к папке, например `cd ~/Downloads/rust-foundations-main`. В Ubuntu
   на русском папка называется `~/Загрузки`; в Windows щёлкните папку правой кнопкой, **Copy as path**, и вставьте путь.
   **Должно быть:** `ls` показывает `course.yaml`. **Если нет:** повторите `cd` с правильной папкой.
5. **Запустите программу:**

   ```bash
   cargo run -p intro -- 1200 1340
   ```

   **Должно быть:** последняя строка `used 140`. **Если ``linker `cc` not found`` или `link.exe`:** вернитесь к шагу 2.
   **Если `could not find Cargo.toml`:** вернитесь к шагу 4.

Затем откройте блок [«Введение»](blocks/intro/ru.md). После него: [«Основы»](blocks/basics/ru.md),
[«Владение и память»](blocks/ownership/ru.md), [«Обработка ошибок»](blocks/errors/ru.md),
[«Первый веб-сервис»](blocks/web-first/ru.md), [«Трейты и типы»](blocks/traits/ru.md) и дальше в порядке пути
`standard` в конце файла `course.yaml`.

## Work on the course itself

Install [rustup](https://rustup.rs), [uv](https://docs.astral.sh/uv/getting-started/installation/) and `just`
(`uv tool install rust-just`), then:

Clone this repository (the **Code** button above gives the address), then in its folder:

```bash
just check
```

`just check` runs the full gate and `just site` builds the pages into `build/site/`.
To read without a network, download the zip from the first page of the site, unpack it and open `index.html`.
A school can host the site itself: `just host` serves it on port 8080 of the machine (needs Docker), or copy
`build/site/` to any web server. The pages are static files and collect nothing.

## Read the course

The commands are the same on Linux, macOS and Windows. Install once what they use: [Git](https://git-scm.com/downloads),
[uv](https://docs.astral.sh/uv/getting-started/installation/) and, for a local model, [Ollama](https://ollama.com/download).

- **Online:** <https://evocaslab-i-education.github.io/rust-foundations/>.
- **Offline, no commands:** download [the zip](https://evocaslab-i-education.github.io/rust-foundations/offline.zip), unpack it and open `index.html`.
- **With a local model:** run these, then open the address the last one prints:

  ```bash
  ollama pull gemma3:4b
  git clone https://github.com/evocaslab-i-education/rust-foundations.git
  uv run --directory rust-foundations --script tools/course.py serve
  ```

  A model on your computer comments on open answers. Its comment is a draft and gives no grade.
  No block has an open question yet, so for now you see no comment.

### Як читати курс

Команди однакові в Linux, macOS і Windows. Один раз установіть те, що вони використовують:
[Git](https://git-scm.com/downloads), [uv](https://docs.astral.sh/uv/getting-started/installation/) і, для локальної моделі, [Ollama](https://ollama.com/download).

- **Онлайн:** <https://evocaslab-i-education.github.io/rust-foundations/>.
- **Офлайн, без команд:** завантажте [zip-архів](https://evocaslab-i-education.github.io/rust-foundations/offline.zip), розпакуйте й відкрийте `index.html`.
- **З локальною моделлю:** виконайте ці команди й відкрийте адресу, яку виведе остання:

  ```bash
  ollama pull gemma3:4b
  git clone https://github.com/evocaslab-i-education/rust-foundations.git
  uv run --directory rust-foundations --script tools/course.py serve
  ```

  Модель на вашому комп'ютері коментує відкриті відповіді. Її коментар є чернеткою й не дає оцінки.
  Відкритих запитань поки немає в жодному блоці, тож коментарів ви ще не побачите.

## Layout

| Path | What |
| --- | --- |
| `course.yaml` | the course map: blocks and paths |
| `blocks/<id>/` | one atomic block: `uk.md`, `en.md`, `ru.md`, quiz, hints and self-check, examples, exercises |
| `tools/course*.py` | the structure check, the site with quizzes, repetition and progress, study packs and the changelog; copied from the course template (`.copier-answers.yml` names the commit) |

## Use with AI agents

An AI agent can act as a tutor for the course: [skills/rust-foundations/SKILL.md](skills/rust-foundations/SKILL.md)
tells it how to run a block and to give hints rather than solutions.

## Docs map

[Course design](docs/design.md), [architecture](docs/architecture.md), [use cases](docs/use-cases.md),
[contributing](CONTRIBUTING.md), [support](SUPPORT.md), [security](SECURITY.md),
[changelog](CHANGELOG.md), [brand](docs/brand.md).

## Licence

Code: [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your choice. Course texts (the Markdown files):
[CC BY 4.0](LICENSE-CONTENT.md): share, translate, change and even sell them, as long as you credit the course.
The name and logo are not licensed.

## How this is built

Much of the material and tooling is written with AI coding agents under the maintainer's direction. Changes pass the
repository's automated checks before they land; not every line is reviewed by a person. Working rules:
[AGENTS.md](AGENTS.md).

## Needs

Generated from `needs.yaml`.

<!-- needs:begin (generated by scripts/needs.py render; do not edit) -->
| Need | Contexts | Level | Why |
| --- | --- | --- | --- |
| `git` (tool) | develop, ci | required | gets the course and tracks your changes |
| `uv` (tool) | develop, test, ci | required | runs the course tools and the gate |
| `just` (tool) | develop, test, ci | required | short names for commands, such as `just check` |
| `node` (tool) | develop, ci | optional | runs the Markdown check inside `just check` |
| `cargo` (tool) | develop, test, ci | required | builds and tests the Rust examples |
<!-- needs:end -->
