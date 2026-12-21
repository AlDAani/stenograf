import type en from "../en/models";
import type { Widen } from "../../types";

const models: Widen<typeof en> = {
  title: "Модели",
  loading: "Загрузка",
  retry: "Повторить",
  recommended: "Рекомендуем",
  active: "Активная",
  downloaded: "Скачана",
  anyLanguage: "много языков",
  download: "Скачать",
  downloadNamed: (name: string) => `Скачать ${name}`,
  cancel: "Отмена",
  makeActive: "Сделать активной",
  delete: "Удалить",
  deleteNamed: (name: string) => `Удалить ${name}`,
  deleteQuestion: "Удалить модель?",
  verifying: "Проверка файла…",
  received: (done: string, total: string) => `${done} из ${total}`,
  timeLeft: (duration: string) => `ещё ${duration}`,
  firstModel: "Первая модель",
  otherModels: "Другие модели",
  descriptions: {
    "gigaam-v4": "Русский и английский. Точнее и в 8 раз быстрее Whisper на русской речи.",
    "gigaam-multilingual-v2": "21 язык, включая русский, английский, казахский и украинский. Втрое тяжелее GigaAM-v4.",
    "whisper-large-v3-turbo": "Около 100 языков. Лучше пишет код и английские фразы, медленнее GigaAM.",
  },
};

export default models;
