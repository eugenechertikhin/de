# Developer Editor

## Команды для работы с проектом

```sh
cargo xtask check          # форматирование, Clippy и тесты всего workspace
cargo run                  # запуск редактора
cargo xtask build --debug  # отладочная сборка
cargo xtask build          # релизная сборка
cargo xtask version        # версия workspace
```

Бинарный файл `developer-editor` сохраняется в `target/debug` или `target/release`. Для другой платформы укажите `--target T` и установите соответствующий компилятор и линковщик.
Команда `cargo xtask check windows` проверяет код для x86_64 MSVC. За пределами Windows нужен cargo-xwin.
Упаковка, подпись и публикация пока не реализованы.

## Графические ресурсы

Исходник значка DE находится в `assets/icon.svg`. Приложение использует `assets/icon.png` для окна и Dock. Файлы `assets/icon.icns` и `assets/icon.ico` подготовлены для упаковки под macOS и Windows. Значок закрытия вкладки загружается из `assets/interface/close.svg` и окрашивается по теме интерфейса.

## Устройство проекта

- `crates/app` — единственный исполняемый файл редактора, запуск и конфигурация.
- `crates/ui` — окно на eframe с рендерером Glow, локализация, меню и боковые панели. Встроенное сохранение состояния eframe отключено.
- `crates/project` — проекты, открытые файлы и история проектов.
- `crates/editor` — вкладки, текстовые буферы и нумерация строк.
- `crates/ui/src/tabs.rs` задаёт общую отрисовку вкладок редактора и нижней панели. Кнопка закрытия и индикаторы изменений доступны только у файлов.
- `crates/bottom-panel` — нижняя панель с вкладками Log, Terminal и Ports.
- `xtask` — отдельная утилита разработчика. Алиас задан в `.cargo/config.toml`.
- `crates/ui/src/platform.rs` задаёт оформление внутренних панелей egui для каждой ОС. Рамкой окна управляет система. По умолчанию редактор следует системной теме и использует встроенные шрифты egui, если системные шрифты недоступны.
- `crates/app/src/config.rs` отвечает за чтение и атомарную запись TOML. При первом запуске создаются `~/.de/config.toml`, `~/.de/theme.toml` и `~/.de/recent.toml`. В Windows каталог расположен в профиле пользователя.
- `crates/app/src/instance.rs` принимает команду `show` через локальный сокет. Повторный запуск возвращает фокус первому окну.


## Конфиг редактора

Пример `recent.toml`

```toml
recent = ["/home/user/demo"]

[[projects]]
path = "/home/user/demo"
files = ["src/main.rs"]
windows = ["terminal"]
```

