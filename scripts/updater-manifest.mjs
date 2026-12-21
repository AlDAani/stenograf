import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { parseArgs } from "node:util";

const { values: a } = parseArgs({
  options: {
    version: { type: "string" },
    notes: { type: "string", default: "" },
    platform: { type: "string" },
    url: { type: "string" },
    signature: { type: "string" },
    out: { type: "string" },
  },
});

// Merging keeps other platforms when several builds publish to one release.
const manifest = existsSync(a.out)
  ? JSON.parse(readFileSync(a.out, "utf8"))
  : { version: a.version, notes: a.notes, pub_date: new Date().toISOString(), platforms: {} };

manifest.platforms[a.platform] = { signature: readFileSync(a.signature, "utf8").trim(), url: a.url };
writeFileSync(a.out, `${JSON.stringify(manifest, null, 2)}\n`);
console.log(`latest.json: ${Object.keys(manifest.platforms).join(", ")}`);
