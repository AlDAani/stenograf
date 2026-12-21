import { en as plural } from "../../plural";

const library = {
  title: "Library",
  searchPlaceholder: "Search all transcripts",
  search: "Search",
  searching: "Searching…",
  sort: "Sort",
  sortDate: "Date",
  sortTitle: "Title",
  empty: "No transcripts yet",
  goToQueue: "Go to queue",
  list: "Transcripts",
  noResults: "Nothing found",
  delete: "Delete",
  cancel: "Cancel",
  deleteGroup: "Delete transcript",
  deleteItem: (title: string) => `Delete “${title}”`,
  matches: (n: number, count: string) => `${count} ${plural(n, { one: "match", other: "matches" })}`,
  transcripts: (n: number, count: string) => `${count} ${plural(n, { one: "transcript", other: "transcripts" })}`,
  firstShown: (count: string) => `first ${count} shown`,
};

export default library;
