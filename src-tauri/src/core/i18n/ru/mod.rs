mod cli;

use super::{ErrorMessages, ExportMessages, Messages};

pub static MESSAGES: Messages = Messages {
    export: ExportMessages {
        duration: "Длительность",
        model: "Модель",
        date: "Дата",
        untitled: "Расшифровка",
        format_date,
        speaker_me: "Я",
        speaker_them: "Собеседник",
        speaker_n,
    },
    errors: ErrorMessages {
        io: "Не удалось прочитать или записать файл",
        decode: "Не удалось извлечь звук",
        unsupported_audio: "Формат звука не поддерживается; установите ffmpeg",
        no_audio_track: "В файле нет звуковой дорожки",
        source_missing: "Исходный файл не найден",
        model_missing: "Модель не установлена",
        engine: "Ошибка распознавания",
        download: "Не удалось скачать",
        checksum: "Скачанная модель повреждена",
        canceled: "Отменено",
        not_found: "Не найдено",
        export: "Не удалось сохранить экспорт",
        other: "Что-то пошло не так",
    },
    startup_failed_title: "Стенограф не запустился",
    startup_failed_body: "Не удалось подготовить папку данных.",
    cli: cli::MESSAGES,
};

fn format_date(year: i64, month: u32, day: u32) -> String {
    format!("{day:02}.{month:02}.{year:04}")
}

fn speaker_n(n: u32) -> String {
    format!("Собеседник {n}")
}
