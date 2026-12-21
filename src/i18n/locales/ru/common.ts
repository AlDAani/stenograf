import { ru as plural } from "../../plural";
import type en from "../en/common";
import type { Widen } from "../../types";

const common: Widen<typeof en> = {
  close: "Закрыть",
  more: "Ещё",
  retry: "Повторить",
  loading: "Загрузка",
  clear: "Очистить",
  words: (n: number, count: string) => `${count} ${plural(n, { one: "слово", few: "слова", many: "слов", other: "слова" })}`,
};

export default common;
