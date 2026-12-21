import type en from "../en/library";
import type { Widen } from "../../types";
import { ru as plural } from "../../plural";

const library: Widen<typeof en> = {
  title: "Библиотека",
  searchPlaceholder: "Поиск по всем расшифровкам",
  search: "Поиск",
  searching: "Поиск…",
  sort: "Сортировка",
  sortDate: "Дата",
  sortTitle: "Название",
  empty: "Расшифровок пока нет",
  goToQueue: "Перейти к очереди",
  list: "Расшифровки",
  noResults: "Ничего не найдено",
  delete: "Удалить",
  cancel: "Отмена",
  deleteGroup: "Удалить расшифровку",
  deleteItem: (title) => `Удалить «${title}»`,
  matches: (n, count) =>
    `${count} ${plural(n, { one: "совпадение", few: "совпадения", many: "совпадений", other: "совпадения" })}`,
  transcripts: (n, count) =>
    `${count} ${plural(n, { one: "расшифровка", few: "расшифровки", many: "расшифровок", other: "расшифровки" })}`,
  firstShown: (count) => `показаны первые ${count}`,
};

export default library;
