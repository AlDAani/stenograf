import type en from "../en/updates";
import type { Widen } from "../../types";

const updates: Widen<typeof en> = {
  title: "Обновления",
  check: "Проверить обновления",
  checking: "Проверка…",
  upToDate: "Установлена последняя версия",
  available: (version: string) => `Доступна версия ${version}`,
  currentVersion: "Текущая версия",
  newVersion: "Новая версия",
  notes: "Что нового",
  install: "Установить и перезапустить",
  downloading: "Загрузка…",
  percent: (n: number) => `${n}%`,
  restarting: "Перезапуск…",
  waiting: "Установится, когда очередь закончится",
  checkFailed: "Не удалось проверить обновления",
  installFailed: "Не удалось установить обновление",
  auto: "Обновлять автоматически",
  chip: {
    available: (version: string) => `Обновить до ${version}`,
    downloading: "Обновление…",
    waiting: "Обновление после очереди",
    restarting: "Перезапуск…",
  },
};

export default updates;
