use super::super::{CliArgMessages, CliMessages, CliStages, CliUnits};

const USAGE: &str = "\
Стенограф: расшифровка видео и аудио в текст.

Использование:
  stenograf-cli transcribe <файлы или папки...> [параметры]
  stenograf-cli models [--models-dir ПАПКА]
  stenograf-cli download <id модели> [--models-dir ПАПКА]
  stenograf-cli meeting <папка с me.wav и them.wav> [параметры]

Параметры transcribe:
  --model ID          модель (по умолчанию gigaam-v4)
  --out ПАПКА         куда писать файлы (по умолчанию рядом с исходником)
  --format СПИСОК     txt,md,srt,vtt,docx,json (по умолчанию txt)
  --language КОД      auto или код языка: ru, en ... (по умолчанию auto)
  --no-timestamps     без меток времени в TXT и MD
  --remove-fillers    убрать слова-паразиты
  --models-dir ПАПКА  папка моделей (по умолчанию та же, что у приложения)

Параметры meeting: --model, --out, --format, --no-timestamps, --models-dir и
  --diarize-model ПУТЬ  модель разделения собеседников на стороне звонка

  --lang ru|en        язык сообщений программы
  -h, --help          эта справка
  -V, --version       версия
";

pub const MESSAGES: CliMessages = CliMessages {
    usage: USAGE,
    help_hint: "Справка: stenograf-cli --help",
    error: |e| format!("Ошибка: {e}"),
    args: CliArgMessages {
        unknown_command: |c| format!("Неизвестная команда: {c}"),
        unknown_option: |o| format!("Неизвестный параметр: {o}"),
        missing_value: |o| format!("Для --{o} нужно значение"),
        takes_no_value: |o| format!("--{o} не принимает значение"),
        invalid_text: |o| format!("Недопустимые символы в --{o}"),
        extra_argument: |a| format!("Лишний аргумент: {a}"),
        unknown_format: |f| format!("Неизвестный формат: {f} (есть txt, md, srt, vtt, docx, json)"),
        no_formats: "Укажите хотя бы один формат в --format",
        unknown_lang: |l| format!("Неизвестный язык: {l} (есть ru, en)"),
        missing_model_id: "Укажите id модели: stenograf-cli download gigaam-v4",
        one_model_only: "Можно скачать только одну модель за раз",
        no_inputs: "Укажите файлы или папки для расшифровки",
    },
    units: CliUnits { megabytes: "МБ", gigabytes: "ГБ", seconds: "с" },
    stages: CliStages {
        download: "загрузка",
        verify: "проверка",
        decode: "звук",
        recognize: "распознавание",
    },
    skipped: |p| format!("Пропущено: {p}"),
    empty_folder: |p| format!("{p}: в папке нет видео или аудио"),
    file_not_found: |p| format!("{p}: файл не найден"),
    no_media: "Нет видео или аудио файлов для расшифровки",
    models_dir: |d| format!("Папка моделей: {d}"),
    no_app_data_dir: "Не удалось определить папку данных приложения; укажите --models-dir",
    unknown_model: |id| format!("Неизвестная модель: {id}"),
    installed: "установлена",
    not_installed: "не установлена",
    recommended: "рекомендуется",
    available_models: |ids| format!("Доступны: {ids}"),
    already_installed: |name, path| format!("{name} уже установлена: {path}"),
    downloading: |name, size| format!("Загрузка {name} ({size})"),
    download_detail: |got, total, speed| format!("{got} из {total}, {speed}/с"),
    downloaded: |time, path| format!("Готово за {time}: {path}"),
    download_hint: |id| format!("Скачайте её: stenograf-cli download {id}"),
    run_header: |model, files| format!("Модель: {model}, файлов: {files}"),
    file_report: |r| {
        format!(
            "  {} аудио, распознано за {} ({}), слов: {}",
            r.audio, r.recognition, r.speed, r.words
        )
    },
    renamed: "  Имена заняты другим файлом с тем же названием, сохранено с номером",
    summary: |s| {
        format!(
            "Готово: {}, с ошибками: {}. Аудио {}, распознавание {} ({}), всего {} ({}).",
            s.done, s.failed, s.audio, s.recognition, s.recognition_speed, s.total, s.total_speed
        )
    },
    meeting_header: |model, dir| format!("Модель: {model}, встреча: {dir}"),
    meeting_report: |r| {
        format!(
            "Аудио {}, распознано за {} ({}). Реплик: {}, собеседников в звонке: {}, убрано эха: {}.",
            r.audio, r.recognition, r.speed, r.segments, r.speakers_on_call, r.echo_dropped
        )
    },
};
