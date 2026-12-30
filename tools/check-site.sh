#!/usr/bin/env bash
# The plans on the website must be the program's own, for every item and distribution: tools/check-site.sh
set -euo pipefail
cd "$(dirname "$0")/.."
work=$(mktemp -d)
trap 'rm -r "$work"' EXIT
cargo build --quiet
cat > "$work/site.js" <<'JS'
// Runs the page's script with just enough of a page.
const fs = require("fs"), vm = require("vm");
const element = { addEventListener() {}, append() {}, replaceChildren() {}, querySelectorAll: () => [], querySelector: () => null, setAttribute() {}, classList: {} };
const known = {};
const page = {
  Option: class {}, setTimeout() {}, clearTimeout() {}, console,
  document: { getElementById: (id) => (known[id] ??= { ...element, value: "" }), createElement: () => ({ ...element }), querySelectorAll: () => [] },
};
vm.createContext(page);
const text = ["katalog.js", "magaza.js"].map((file) => fs.readFileSync(`docs/${file}`, "utf8")).join("\n");
vm.runInContext(text + ";globalThis.sor = (id, dagitim) => { al('dagitim').value = dagitim; return plan(KATALOG.find((o) => o.id === id)); }; globalThis.idler = KATALOG.map((o) => o.id);", page);
for (const id of page.idler) for (const distro of ["debian", "ubuntu", "fedora", "arch"]) {
  const plan = page.sor(id, distro);
  if (!plan) { console.log(id, distro, "yok"); continue; }
  for (const command of plan.komutlar) console.log(id, distro, command);
  console.log(id, distro, plan.kaynak);
  if (plan.not) console.log(id, distro, plan.not);
}
JS
node "$work/site.js" > "$work/site"
for file in catalog/*.json; do
  id=$(basename "$file" .json)
  for distro in debian ubuntu fedora arch; do
    if plan=$(target/debug/foxcenter kur "$id" --dry-run --dagitim "$distro" 2>&1); then
      sed -nE 's/^  (Komut|Kaynak|Not): +//p' <<< "$plan" | sed "s|$HOME/|~/|; s|^|$id $distro |"
    else
      echo "$id $distro yok"
    fi
  done
done > "$work/program"
diff <(sort "$work/site") <(sort "$work/program")
echo "The website shows the program's own plans ($(wc -l < "$work/site") lines)."
