import type en from "../en/shell";
import type { Widen } from "../../types";

const shell: Widen<typeof en> = {
  appName: "Стенограф",
  sections: "Разделы",
  nav: {
    queue: "Очередь",
    library: "Библиотека",
    models: "Модели",
    settings: "Настройки",
  },
  withShortcut: (label: string, shortcut: string) => `${label} (${shortcut})`,
  inProgress: (count: string) => `${count} в работе`,
  status: {
    working: "Расшифровка идёт",
    paused: "Пауза",
    idle: "Ожидание",
  },
  dropToAdd: "Добавить в очередь",
};

export default shell;
