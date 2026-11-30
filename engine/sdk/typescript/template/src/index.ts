import { log, onScenarioStart } from "@haitruongit/sdk";

// Runs once when the match starts.
onScenarioStart((): void => {
  log("Hello from my first module!");
});
