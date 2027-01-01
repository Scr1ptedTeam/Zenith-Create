# Zenith Create

Неофициальный порт [Create 6.0.10 для NeoForge](https://github.com/Creators-of-Create/Create/commit/ac0c444d9828da3453ae8cc65338e8de063286fb) на Rust для Horizon. В основе — [Create-Horizon](https://github.com/leanwrldd/Create-Horizon) от leanwrldd. Код исполняется в WebAssembly.

[**Скачать сборку для Zenith**](https://github.com/Scr1ptedTeam/Zenith-Create/releases/download/create-horizon-v0.2.0-beta.1/Zenith-Create-0.2.0-beta.1.zip) · [Инструкция](PORT.md) · [Все релизы](https://github.com/Scr1ptedTeam/Zenith-Create/releases) · [Zenith Launcher](https://github.com/Scr1ptedTeam/Zenith-Launcher)

## Установка на Windows

1. Сверьте код Nightly в Zenith с таблицей ниже и закройте Horizon.
2. Распакуйте **весь** архив. Запустите `Zenith-Create-Setup.exe`, выберите Microsoft или офлайн.
3. Укажите оригинальный `create-1.21.1-6.0.10.jar` для NeoForge. Он нужен для загрузки моделей, звуков и текстур. В архиве его нет.
4. Создайте новый тестовый мир. Перед проверкой на существующем мире сохраните резервную копию.

| Horizon | Nightly | Что проверили |
| --- | --- | --- |
| 26.4.1 | `b7fad5b` | Рукоятка, вал, пресс и железный лист в игре |
| 26.4.1 | `fbf1ec3`, `a397cae` | Мотор, маховик, вал, пресс и золотой лист в игре |
| 26.3 | `c666da0` | Сборка и проверка пакета. Запуск в игре ещё не проверен |

**Бета-версия.** Другие Nightly, в том числе `280c0ed`, пока не поддерживаются. Для новой Nightly установку нужно повторить. Порт использует идентификатор `create_rs`. Блоки старой версии `zenith_create` автоматически не переносятся.

## Для разработчиков

| Раздел | Содержание |
| --- | --- |
| [mod/src](mod/src) | Исходники порта на Rust |
| [mod/src/kinetics/src](mod/src/kinetics/src) | Кинетика и численные расчёты |
| [mod/src/machines](mod/src/machines) | Механизмы, обработчики и отрисовка |
| [reference](reference/src/main/java/com/simibubi/create) | Эталонный Java-код Create 6.0.10 |
| [build.py](build.py) и [sdk.json](sdk.json) | Сборка под конкретную ревизию Horizon |
| [parity.py](parity.py) | Сравнение выбранных расчётов Java и Rust |
| [audit.py](audit.py) и [recipes.tsv](dist/recipes.tsv) | Сверка рецептов с JAR и таблица различий |

В этой версии прошли 2 674 теста Rust. В 582 462 численных сравнениях выбранных правил расхождений не найдено. Полного соответствия всех механизмов, анимаций и рецептов пока нет. [Ограничения и команды для сборки](PORT.md).

## Credits & license

Community fork of [leanwrldd/Create-Horizon](https://github.com/leanwrldd/Create-Horizon), based on [Create](https://github.com/Creators-of-Create/Create) by the Create Team. Unofficial, experimental, and not endorsed by either project. See the [upstream documentation](UPSTREAM.md), [MIT license](LICENSE), [notices](mod/NOTICE.md) and [Create license](reference/LICENSE.md). Original Create artwork and sounds are loaded from the user's JAR.

