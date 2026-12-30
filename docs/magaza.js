// The store on the page: the same list, the same plan and the same questions as the program. Nothing runs.
"use strict";
const al = (id) => document.getElementById(id);

/** Makes an element. Text always goes in as text, never as HTML. */
function yap(ad, sinif, ...icerik) {
  const oge = document.createElement(ad);
  if (sinif) oge.className = sinif;
  oge.append(...icerik);
  return oge;
}
function dugme(yazi, sinif, basinca) {
  const oge = yap("button", sinif, yazi);
  oge.type = "button";
  oge.addEventListener("click", basinca);
  return oge;
}

const KATEGORILER = {
  "gelistirici-araclari": "Geliştirici araçları", "yapay-zeka-araclari": "Yapay zeka araçları", "mcp-sunuculari": "MCP sunucuları",
  uygulamalar: "Uygulamalar", eklentiler: "Eklentiler", suruculer: "Sürücüler",
};
const DAGITIMLAR = { debian: ["Debian", "apt"], ubuntu: ["Ubuntu", "apt"], fedora: ["Fedora", "dnf"], arch: ["Arch Linux", "pacman"] };
/** The program tries the methods in this order. */
const YONTEMLER = ["apt", "dnf", "pacman", "flatpak", "cargo", "npm", "pipx"];

/** The fox behind the terminal shows how the plan goes; stil.css holds the poses. */
const tilki = (hal) => al("tilki").setAttribute("data-hal", hal);
let kurulum = 0;

let secili = KATALOG.find((oge) => oge.id === "ripgrep") ?? KATALOG[0];

function yontem(oge) {
  const kendi = DAGITIMLAR[al("dagitim").value][1];
  if (!oge.dagitimlar.includes(al("dagitim").value)) return undefined;
  return YONTEMLER.find((ad) => oge.kurulum[ad] && (!["apt", "dnf", "pacman"].includes(ad) || ad === kendi));
}

function secenekleriKur() {
  const sayilar = new Map();
  for (const oge of KATALOG) sayilar.set(oge.dil, (sayilar.get(oge.dil) ?? 0) + 1);
  const diller = [...sayilar].sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0], "tr"));
  al("dagitim").append(...Object.entries(DAGITIMLAR).map(([ad, [yazi]]) => new Option(yazi, ad)));
  al("kategori").append(new Option("Tümü", ""), ...Object.entries(KATEGORILER).map(([ad, yazi]) => new Option(yazi, ad)));
  al("dil").append(new Option("Tümü", ""), ...diller.map(([ad, sayi]) => new Option(`${ad} (${sayi})`, ad)));
  al("dagitim").value = "ubuntu";
  al("dil").value = "Rust";
  for (const ad of ["kategori", "dil"]) al(ad).addEventListener("change", listeyiCiz);
  al("dagitim").addEventListener("change", () => {
    listeyiCiz();
    planiCiz();
  });
}

function listeyiCiz() {
  const uygun = KATALOG.filter((oge) =>
    (!al("dil").value || oge.dil === al("dil").value) && (!al("kategori").value || oge.kategori === al("kategori").value) && yontem(oge));
  al("sayi").textContent = uygun.length ? `${uygun.length} öğe` : "Bu seçimlere uyan öğe yok. Dili veya kategoriyi değiştirin.";
  al("ogeler").replaceChildren(...uygun.map((oge) => {
    const satir = dugme("", "", () => {
      secili = oge;
      for (const diger of al("ogeler").querySelectorAll("button")) diger.setAttribute("aria-pressed", String(diger === satir));
      planiCiz();
    });
    satir.append(yap("b", "", oge.id), yap("span", "", oge.aciklama));
    satir.setAttribute("aria-pressed", String(oge === secili));
    return yap("li", "", satir);
  }));
  // The chosen item stays in sight, without moving the page itself.
  const satir = al("ogeler").querySelector("[aria-pressed=true]")?.parentElement;
  al("ogeler").scrollTop = satir ? satir.offsetTop - al("ogeler").offsetTop : 0;
}

/** The same text as the program's plan for another distribution. */
function plan(oge) {
  const yol = yontem(oge);
  if (!yol) return undefined;
  const paket = oge.kurulum[yol];
  const depo = `${DAGITIMLAR[al("dagitim").value][0]} paket deposu, imzayı ${yol} denetler`;
  const derleme = "Derleme sırasında paketin ve bağımlılıklarının derleme kodu sizin yetkinizle çalışır.";
  const tarif = {
    apt: { komutlar: [`sudo apt-get install --yes --no-remove -- ${paket}`], kaynak: depo, sudo: true },
    dnf: { komutlar: [`sudo dnf install --assumeyes -- ${paket}`], kaynak: depo, sudo: true },
    pacman: { komutlar: [`sudo pacman -S --noconfirm --needed -- ${paket}`], kaynak: depo, sudo: true },
    flatpak: {
      komutlar: ["flatpak remote-add --user --if-not-exists -- flathub https://dl.flathub.org/repo/flathub.flatpakrepo", `flatpak install --user --noninteractive -- flathub ${paket}`],
      kaynak: "Flathub, imzayı flatpak denetler",
    },
    cargo: { komutlar: [`cargo install --locked --version ${oge.surum} -- ${paket}`], kaynak: `crates.io, sürüm ${oge.surum} sabit, özeti cargo denetler`, not: derleme },
    npm: {
      komutlar: [`npm install --global --prefix ~/.local --no-fund --no-audit -- ${paket}@${oge.surum}`], kaynak: `npmjs.com, sürüm ${oge.surum} sabit, özeti npm denetler`,
      not: "Kurulum sırasında paketin ve bağımlılıklarının kurulum betikleri sizin yetkinizle çalışabilir. Bağımlılıkların sürümü sabit değildir.",
    },
    pipx: {
      komutlar: [`pipx install ${paket}==${oge.surum}`], kaynak: `PyPI, sürüm ${oge.surum} sabit`,
      not: "Paket ve bağımlılıkları kurulurken derleme kodu çalışabilir. Bağımlılıkların sürümü sabit değildir.",
    },
  }[yol];
  return { ...tarif, program: yol === "flatpak" ? undefined : oge.komutlar?.[yol] };
}

function planiCiz() {
  clearTimeout(kurulum);
  const istem = yap("p", "", yap("span", "istem", "$ "), `foxcenter kur ${secili.id}`);
  const tarif = plan(secili);
  if (!tarif) {
    al("uc").replaceChildren(istem, yap("p", "", `${secili.id}, ${DAGITIMLAR[al("dagitim").value][0]} için katalogda yok. Listeden başka bir öğe seçin.`));
    al("yanit").replaceChildren();
    tilki("saklandi");
    return;
  }
  const satir = (ad, deger) => yap("div", "", yap("dt", "", ad), yap("dd", "", deger));
  al("uc").replaceChildren(
    istem,
    yap("p", "baslik", `Kurulum planı: ${secili.id}`),
    yap("dl", "",
      ...tarif.komutlar.map((komut) => satir("Komut", yap("strong", "", komut))),
      satir("Kaynak", tarif.kaynak),
      satir("Yetki", tarif.sudo ? "yönetici (sudo), ayrıca sorulur" : "normal kullanıcı"),
      ...(tarif.not ? [satir("Not", tarif.not)] : [])),
  );
  tilki("bekliyor");
  sor(tarif.komutlar.length > 1 ? "Bu komutlar sırayla çalıştırılsın mı?" : "Bu komut çalıştırılsın mı?", () => {
    if (tarif.sudo) {
      tilki("dikkat");
      sor("Bu adım yönetici yetkisi ister. sudo kullanılsın mı?", calistir);
    } else calistir();
  });
}

function sor(soru, evet) {
  const satir = yap("p", "", `${soru} [e/H] `);
  al("uc").append(satir);
  const yanitla = (yanit, sonra) => () => {
    satir.append(yap("strong", "", yanit));
    al("yanit").replaceChildren();
    sonra();
    (al("yanit").querySelector("button") ?? al("uc")).focus({ preventScroll: true });
  };
  al("yanit").replaceChildren(
    dugme("e, onayla", "evet", yanitla("e", evet)),
    dugme("H, vazgeç", "", yanitla("H", () => {
      al("uc").append(yap("p", "", "Onay verilmedi, hiçbir şey yapılmadı."));
      tilki("saklandi");
      basaDon();
    })),
  );
}

/** With movement on, a short bar stands for the installation. */
function calistir() {
  if (!document.documentElement.classList.contains("hareketli")) return bitir();
  const cubuk = yap("p", "cubuk");
  cubuk.setAttribute("aria-hidden", "true");
  al("uc").append(cubuk);
  kurulum = setTimeout(() => {
    const odakta = document.activeElement === al("uc");
    bitir();
    if (odakta) al("yanit").querySelector("button").focus({ preventScroll: true });
  }, 1100);
}

function bitir() {
  tilki("sevindi");
  al("uc").append(
    yap("p", "iyi", `${secili.id} kuruldu.`),
    ...(plan(secili)?.program ? [yap("p", "", `Çalıştırmak için: ${plan(secili).program}`)] : []),
    yap("p", "", `Geri almak için: foxcenter geri-al ${secili.id}`),
  );
  basaDon();
}

function basaDon() {
  al("yanit").replaceChildren(dugme("Baştan göster", "", planiCiz));
}

function kopyalariKur() {
  for (const kutu of document.querySelectorAll(".kopya")) {
    const oge = dugme("Kopyala", "", async () => {
      try {
        await navigator.clipboard.writeText(kutu.querySelector("code").textContent);
        oge.textContent = "Kopyalandı";
      } catch {
        getSelection().selectAllChildren(kutu.querySelector("code"));
        oge.textContent = "Seçildi, Ctrl+C";
      }
      setTimeout(() => { oge.textContent = "Kopyala"; }, 2500);
    });
    kutu.append(oge);
  }
}

secenekleriKur();
listeyiCiz();
planiCiz();
kopyalariKur();
