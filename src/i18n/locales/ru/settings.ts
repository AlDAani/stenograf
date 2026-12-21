import type en from "../en/settings";
import type { Widen } from "../../types";

const settings: Widen<typeof en> = {
  title: "Настройки",
  loading: "Загрузка",
  retry: "Повторить",
  saving: "Сохранение…",
  saved: "Сохранено",
  sections: {
    recognition: "Распознавание",
    output: "Результат",
    queue: "Очередь",
    replacements: "Словарь замен",
    language: "Язык",
    appearance: "Оформление",
    about: "О программе",
  },
  model: {
    label: "Модель",
    none: "Нет скачанных моделей",
    download: "Скачать",
    notDownloaded: (name: string) => `${name} — не скачана`,
  },
  speech: {
    label: "Язык речи",
    bilingual: "Русский + английский",
    options: {
      auto: "Автоопределение",
      ru: "Русский",
      en: "Английский",
      uk: "Украинский",
      kk: "Казахский",
      de: "Немецкий",
      fr: "Французский",
      es: "Испанский",
    },
  },
  output: {
    label: "Куда сохранять",
    modes: {
      libraryOnly: "Только в библиотеке",
      nextToSource: "Рядом с файлом",
      folder: "В папку",
    },
    folder: "Папка",
    folderDialog: "Папка для расшифровок",
    noFolder: "Папка не выбрана",
    choose: "Выбрать",
    change: "Изменить",
    revealFolder: "Показать папку",
    reveal: "Показать",
    formats: "Форматы",
    timestamps: "Таймкоды в тексте",
    removeFillers: "Убирать слова-паразиты",
  },
  queue: {
    skipUnchanged: "Пропускать уже расшифрованные",
    autoStart: "Начинать сразу",
  },
  replacements: {
    table: "Словарь замен",
    from: "Было",
    to: "Стало",
    wholeWord: "Целое слово",
    caseSensitive: "Регистр",
    remove: "Удалить",
    fromRow: (n: number) => `Было, строка ${n}`,
    toRow: (n: number) => `Стало, строка ${n}`,
    wholeWordRow: (n: number) => `Целое слово, строка ${n}`,
    caseSensitiveRow: (n: number) => `Регистр, строка ${n}`,
    removeRow: (n: number) => `Удалить строку ${n}`,
    empty: "Замен нет",
    add: "Добавить",
    fillFrom: "Заполните поле «Было»",
  },
  appearance: {
    theme: "Тема",
    themes: { system: "Системная", light: "Светлая", dark: "Тёмная" },
  },
  interface: {
    label: "Язык интерфейса",
    options: { system: "Системный", ru: "Русский", en: "English" },
  },
  about: {
    version: "Версия",
    backend: "Ускорение",
    dataDir: "Папка данных",
    reveal: "Показать",
    open: "Открыть",
  },
};

export default settings;
