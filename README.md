# Zenith Create

Неофициальный порт [Create 6.0.10 для NeoForge](https://github.com/Creators-of-Create/Create/commit/ac0c444d9828da3453ae8cc65338e8de063286fb) на Rust для Horizon. В основе — [Create-Horizon](https://github.com/leanwrldd/Create-Horizon) от leanwrldd. Код исполняется в WebAssembly.

## Установка из Zenith Launcher 2.0.13

Список пакетов загружается с GitHub. Лаунчер проверяет обновления при открытии каталога и перед запуском с включённым Create. При отсутствии сети он использует сохранённый список. Мод устанавливается из GitHub Releases по коду вашей Nightly, а ресурсы берутся из Create 6.0.10 на Modrinth.

В Beta 3 устранена утечка памяти при работе депо под механической рукой Deployer. Исправлен поворот механизмов ключом. Наведите ключ на боковую грань Gearshift, чтобы увидеть будущую ось. ПКМ с самородками опыта расходует стопку, Shift + ПКМ расходует один предмет. Каждый самородок даёт 3 опыта. Количество и движение сфер определяет Horizon.

[Проверка памяти, ключа и опыта](REGRESSION.md)

1. Откройте **Horizon → Каталог → Моды → Create**. Дождитесь выбора пакета под вашу Nightly.
2. Нажмите **Установить** или **Заменить**. Лаунчер сам загрузит пакет и ресурсы, проверит SHA-256 и SHA-512. Отдельная программа не требуется.
3. Начните с нового мира. Блоки старой альфы `zenith_create` не конвертируются. Лаунчер сохранит старый мод в папке `game/backup-zenith-create-…` при замене. Перед открытием существующего мира сделайте его копию.
4. На регуляторе скорости или творческом моторе наведите прицел на панель с числом **сбоку от оси вала**. Удерживайте ПКМ, меняйте обороты колёсиком или указателем, отпустите ПКМ для подтверждения. Esc отменяет изменение.

Поддерживаются Horizon 26.4.1 (`b7fad5b`, `fbf1ec3`, `a397cae`) и экспериментальная 26.3 (`c666da0`). На трёх сборках 26.4.1 проверены открытие меню и изменение значения с 16 на 17 у регулятора скорости и творческого мотора. Проверена передача вращения и работа пресса. Пакет для 26.3 прошёл проверку формата, игровой тест не проводился. В SDK c666da0 нет точных данных о направлении взгляда и приседании в момент установки блока. Сборка `280c0ed` не поддерживается.

Это сторонний порт. Все анимации, механизмы, поезда и сетевая игра целиком пока не проверены. [Подробности проверки](PORT.md) · [Рецепты](dist/recipes.tsv) · [Релизы](https://github.com/Scr1ptedTeam/Zenith-Create/releases)

## Для разработчиков

| Раздел | Содержание |
| --- | --- |
| [mod/src](mod/src) | Исходники порта на Rust |
| [mod/src/kinetics/src](mod/src/kinetics/src) | Кинетика и численные расчёты |
| [mod/src/machines](mod/src/machines) | Механизмы, обработчики и отрисовка |
| [reference](reference/src/main/java/com/simibubi/create) | Эталонный Java-код Create 6.0.10 |
| [build.py](build.py) и [sdk.json](sdk.json) | Сборка под конкретную ревизию Horizon |
| [GUI-TEST.md](GUI-TEST.md) | Проверка панелей в Horizon |
| [parity.py](parity.py) | Сравнение выбранных расчётов Java и Rust |
| [audit.py](audit.py) и [recipes.tsv](dist/recipes.tsv) | Сверка рецептов с JAR и таблица различий |

В этой версии прошли 2 674 теста Rust. В 582 462 численных сравнениях выбранных правил расхождений не найдено. Полного соответствия всех механизмов, анимаций и рецептов пока нет. [Ограничения и команды для сборки](PORT.md).

## Credits & license

Community fork of [leanwrldd/Create-Horizon](https://github.com/leanwrldd/Create-Horizon), based on [Create](https://github.com/Creators-of-Create/Create) by the Create Team. Unofficial, experimental, and not endorsed by either project. See the [upstream documentation](UPSTREAM.md), [MIT license](LICENSE), [notices](mod/NOTICE.md) and [Create license](reference/LICENSE.md). Original Create artwork and sounds are loaded from the user's JAR.

