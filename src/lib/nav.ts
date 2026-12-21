// App-level navigation. App.tsx owns the current Route; screens receive `nav`.
export type Route =
  | { name: "queue" }
  | { name: "library"; query?: string }
  | { name: "transcript"; id: string; seekMs?: number }
  | { name: "models" }
  | { name: "settings" };

export interface Nav {
  route: Route;
  go: (route: Route) => void;
}

/** Props every screen component receives. */
export interface ScreenProps {
  nav: Nav;
}
