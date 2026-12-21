import { ru as plural } from "../../plural";
import type en from "../en/queue";
import type { Widen } from "../../types";

const queue: Widen<typeof en> = {
  title: "Очередь",
  files: (n: number, count: string) => `${count} ${plural(n, { one: "файл", few: "файла", many: "файлов", other: "файла" })}`,
  finished: (count: string) => `${count} готово`,
  failed: (n: number, count: string) => `${count} ${plural(n, { one: "ошибка", few: "ошибки", many: "ошибок", other: "ошибки" })}`,
  remaining: (eta: string) => `осталось ≈ ${eta}`,
  addFiles: "Добавить файлы",
  addFolder: "Добавить папку",
  start: "Старт",
  pause: "Пауза",
  clearFinished: "Очистить завершённые",
  pickFilesTitle: "Файлы видео или аудио",
  pickFolderTitle: "Папка с видео или аудио",
  nothingNew: "Новых видео или аудио не найдено",
  dropTitle: "Перетащите видео или аудио",
  chooseFiles: "Выбрать файлы",
  chooseFolder: "Выбрать папку",
  status: {
    queued: "В очереди",
    decoding: "Извлекаю звук",
    transcribing: "Расшифровываю",
    done: "Готово",
    failed: "Ошибка",
    canceled: "Отменено",
    skipped: "Пропущено",
  },
  took: (duration: string) => `за ${duration}`,
  left: (eta: string) => `ещё ${eta}`,
  underMinute: "< 1 мин",
  move: (title: string) => `Переместить «${title}»`,
  moveHint: "Перетащите или ↑ ↓",
  open: "Открыть расшифровку",
  stop: "Остановить",
  retry: "Повторить",
  transcribeAgain: "Расшифровать заново",
  remove: "Убрать из очереди",
};

export default queue;
