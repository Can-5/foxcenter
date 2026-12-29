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

let dil = "Rust";
let secili = KATALOG.find((oge) => oge.id === "ripgrep") ?? KATALOG[0];

function dilleriCiz() {
  const sayilar = new Map();
  for (const oge of KATALOG) sayilar.set(oge.dil, (sayilar.get(oge.dil) ?? 0) + 1);
  const diller = [...sayilar].sort((a, b) => b[1] - a[1]).map(([ad]) => ad);
  for (const ad of ["Tümü", ...diller]) {
    const oge = dugme(ad, "", () => {
      dil = ad;
      for (const diger of al("diller").children) diger.setAttribute("aria-pressed", String(diger === oge));
      listeyiCiz();
    });
    oge.setAttribute("aria-pressed", String(ad === dil));
    al("diller").append(oge);
  }
}

function listeyiCiz() {
  const uygun = KATALOG.filter((oge) => dil === "Tümü" || oge.dil === dil);
  al("sayi").textContent = dil === "Tümü" ? `${uygun.length} araç` : `Birincil dili ${dil} olan ${uygun.length} araç`;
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

function plan(oge) {
  const apt = oge.kurulum.apt;
  return apt
    ? { komut: `sudo apt-get install --yes --no-remove -- ${apt}`, kaynak: "Dağıtımınızın paket deposu, imzayı apt denetler", sudo: true, program: oge.komutlar.apt ?? oge.id }
    : { komut: `cargo install --locked --version ${oge.surum} -- ${oge.kurulum.cargo}`, kaynak: `crates.io, sürüm ${oge.surum} sabit, özeti cargo denetler`, sudo: false, program: oge.komutlar.cargo ?? oge.id };
}

function planiCiz() {
  const { komut, kaynak, sudo } = plan(secili);
  const satir = (ad, deger) => yap("div", "", yap("dt", "", ad), yap("dd", "", deger));
  al("uc").replaceChildren(
    yap("p", "", yap("span", "istem", "$ "), `foxcenter kur ${secili.id}`),
    yap("p", "baslik", `Kurulum planı: ${secili.id}`),
    yap("dl", "",
      satir("Komut", yap("strong", "", komut)),
      satir("Kaynak", kaynak),
      satir("Yetki", sudo ? "yönetici (sudo), ayrıca sorulur" : "normal kullanıcı"),
      ...(sudo ? [] : [satir("Not", "Derleme sırasında paketin ve bağımlılıklarının derleme kodu sizin yetkinizle çalışır.")])),
  );
  sor("Bu komut çalıştırılsın mı?", () => {
    if (sudo) sor("Bu adım yönetici yetkisi ister. sudo kullanılsın mı?", bitir);
    else bitir();
  });
}

function sor(soru, evet) {
  const satir = yap("p", "", `${soru} [e/H] `);
  al("uc").append(satir);
  const yanitla = (yanit, sonra) => () => {
    satir.append(yap("strong", "", yanit));
    al("yanit").replaceChildren();
    sonra();
    al("yanit").querySelector("button")?.focus({ preventScroll: true });
  };
  al("yanit").replaceChildren(
    dugme("e, onayla", "evet", yanitla("e", evet)),
    dugme("H, vazgeç", "", yanitla("H", () => {
      al("uc").append(yap("p", "", "Onay verilmedi, hiçbir şey yapılmadı."));
      basaDon();
    })),
  );
}

function bitir() {
  al("uc").append(
    yap("p", "iyi", `${secili.id} kuruldu.`),
    yap("p", "", `Çalıştırmak için: ${plan(secili).program}`),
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

dilleriCiz();
listeyiCiz();
planiCiz();
kopyalariKur();
