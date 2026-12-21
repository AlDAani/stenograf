import { AppFrame } from "./shell";
import { SettingsProvider } from "./features/settings";
import type { Nav } from "./lib/nav";
import LibraryScreen from "./screens/library/LibraryScreen";
import ModelsScreen from "./screens/models/ModelsScreen";
import QueueScreen from "./screens/queue";
import SettingsScreen from "./screens/settings/SettingsScreen";
import TranscriptScreen from "./screens/transcript/TranscriptScreen";

function renderScreen(nav: Nav) {
  const { route } = nav;
  switch (route.name) {
    case "queue":
      return <QueueScreen nav={nav} />;
    case "library":
      return <LibraryScreen nav={nav} />;
    case "transcript":
      return <TranscriptScreen nav={nav} id={route.id} seekMs={route.seekMs} />;
    case "models":
      return <ModelsScreen nav={nav} />;
    case "settings":
      return <SettingsScreen nav={nav} />;
  }
}

export default function App() {
  return (
    <SettingsProvider>
      <AppFrame renderScreen={renderScreen} />
    </SettingsProvider>
  );
}
