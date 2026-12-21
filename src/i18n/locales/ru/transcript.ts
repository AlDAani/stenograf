import type en from "../en/transcript";
import type { Widen } from "../../types";
import { ru as plural } from "../../plural";

const seconds = (n: number) => `${n} ${plural(n, { one: "секунду", few: "секунды", many: "секунд", other: "секунды" })}`;

const transcript: Widen<typeof en> = {
  back: "Назад",
  openFailed: "Расшифровка не открылась",
  toLibrary: "В библиотеку",
  edited: "изменено",
  copy: "Копировать текст",
  copied: "Скопировано",
  copyFailed: "Не скопировалось",
  revealSource: { mac: "Показать исходник в Finder", windows: "Показать исходник в Проводнике" },
  reveal: { mac: "Показать в Finder", windows: "Показать в Проводнике" },
  noSpeech: "Речь не распознана",
  text: "Текст",
  find: "Найти в тексте",
  matchOf: (current, total) => `${current} из ${total}`,
  previousMatch: "Предыдущее совпадение",
  previousMatchHint: "Предыдущее (Shift+Enter)",
  nextMatch: "Следующее совпадение",
  nextMatchHint: "Следующее (Enter)",
  jumpTo: (time) => `Перейти к ${time}`,
  edit: "Править",
  editHint: "Править (F2)",
  segmentText: "Текст фрагмента",
  saving: "Сохранение",
  export: "Экспорт",
  formats: "Форматы",
  save: "Сохранить",
  toFolder: "В папку…",
  exportFolder: "Папка для экспорта",
  cannotPlay: "Не удаётся воспроизвести",
  play: "Воспроизвести",
  pause: "Пауза",
  playHint: "Воспроизвести (пробел)",
  pauseHint: "Пауза (пробел)",
  skipBack: (n) => `Назад на ${seconds(n)}`,
  skipForward: (n) => `Вперёд на ${seconds(n)}`,
  skipBackHint: (n) => `−${n} с (J)`,
  skipForwardHint: (n) => `+${n} с (L)`,
  position: "Позиция",
  speed: "Скорость",
  rate: (rate) => `${rate}×`,
  speakers: {
    me: "Я",
    them: "Собеседник",
    numbered: (n) => `Собеседник ${n}`,
  },
};

export default transcript;
