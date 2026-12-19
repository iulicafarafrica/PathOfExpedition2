// Build release cu hardening de build:
//  - --remap-path-prefix: elimina username-ul si caile locale ale cargo registry din binar
//    (string-urile de panic/locatie din crate-urile din registry)
//  - -C control-flow-guard: activeaza Control Flow Guard (CFG) pe Windows MSVC
// Flag-urile se paseaza prin RUSTFLAGS catre `tauri build`; restul argumentelor merg mai departe.
const { spawnSync } = require("child_process");
const os = require("os");
const path = require("path");

const ws = path.resolve(__dirname, "..");
const cargoHome = process.env.CARGO_HOME || path.join(os.homedir(), ".cargo");

const flags = (process.env.RUSTFLAGS || "").split(/\s+/).filter(Boolean);
for (const [from, to] of [
  [path.join(cargoHome, "registry", "src"), "cargo-registry"],
  [path.join(cargoHome, "git", "checkouts"), "cargo-git"],
  [ws, "workspace"],
]) {
  flags.push(`--remap-path-prefix=${from}=${to}`);
}
flags.push("-C", "control-flow-guard");

// CARGO_ENCODED_RUSTFLAGS separa argumentele cu \x1f (nu prin spatii), deci merge si cu spatii in cai
const env = { ...process.env, RUSTFLAGS: "", CARGO_ENCODED_RUSTFLAGS: flags.join("\x1f") };
// Crate-urile cu cod C (aws-lc-sys / ring) folosesc __FILE__ in mesajele de eroare: pe MSVC cl
// taiem prefixul caii cargo cu /d1trimfile, ca sa nu ramana username-ul nici in acele string-uri.
if (process.platform === "win32" && !/clang/i.test(process.env.CC || "")) {
  // taiem prefixul home-ului (acopera si calea scurta 8.3 folosita uneori de cl, ex. CARGO~1)
  const trim = `/d1trimfile:${os.homedir()}\\`;
  for (const key of ["CFLAGS", "CXXFLAGS"]) {
    env[key] = [process.env[key] || "", trim].filter(Boolean).join(" ");
  }
}
// rulam CLI-ul Tauri direct cu node (fara shell), ca sa functioneze si cu spatii in calea proiectului
const tauriJs = path.join(ws, "node_modules", "@tauri-apps", "cli", "tauri.js");
const r = spawnSync(process.execPath, [tauriJs, "build", ...process.argv.slice(2)], {
  cwd: ws,
  stdio: "inherit",
  env,
});
if (r.error) {
  console.error(r.error.message);
  process.exit(1);
}
process.exit(r.status === null ? 1 : r.status);
