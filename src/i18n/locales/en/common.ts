import { en as plural } from "../../plural";

const common = {
  close: "Close",
  more: "More",
  retry: "Try again",
  loading: "Loading",
  clear: "Clear",
  words: (n: number, count: string) => `${count} ${plural(n, { one: "word", other: "words" })}`,
};

export default common;
