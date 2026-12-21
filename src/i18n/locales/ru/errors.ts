import type en from "../en/errors";
import type { Widen } from "../../types";

const errors: Widen<typeof en> = {
  io: "Не удалось прочитать или записать файл",
  decode: "Не удалось извлечь звук",
  unsupportedAudio: "Формат звука не поддерживается; установите ffmpeg",
  noAudioTrack: "В файле нет звуковой дорожки",
  sourceMissing: "Исходный файл не найден",
  modelMissing: "Модель не установлена",
  engine: "Ошибка распознавания",
  download: "Не удалось скачать",
  checksum: "Скачанная модель повреждена",
  canceled: "Отменено",
  notFound: "Не найдено",
  export: "Не удалось сохранить экспорт",
  other: "Что-то пошло не так",
};

export default errors;
