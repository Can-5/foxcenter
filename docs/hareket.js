// Movement on the page: snow, the fox's eyes, its tracks. The page is complete without this file.
"use strict";
(() => {
  const kok = document.documentElement;
  const dugmesi = document.getElementById("hareket");
  const tilki = document.getElementById("tilki");
  const azalt = matchMedia("(prefers-reduced-motion: reduce)");
  const ANAHTAR = "foxcenter-hareket";
  const acik = () => kok.classList.contains("hareketli");
  const fare = { x: -1e4, y: -1e4, hiz: 0 };

  /** Snow on a canvas; it rests while out of sight. */
  function kar(tuval) {
    const cizim = tuval.getContext("2d");
    const renk = getComputedStyle(tuval).color;
    let taneler = [], en = 0, boy = 0, gorunur = false, istek = 0, son = 0;

    const tane = (y) => {
      const derinlik = Math.random();
      return { x: Math.random() * en, y, r: 1 + derinlik * 2.6, hiz: 16 + derinlik * 34, evre: Math.random() * 6.3, itme: 0 };
    };
    function olc() {
      const oran = Math.min(devicePixelRatio || 1, 2);
      en = tuval.clientWidth;
      boy = tuval.clientHeight;
      tuval.width = en * oran;
      tuval.height = boy * oran;
      cizim.setTransform(oran, 0, 0, oran, 0, 0);
      cizim.fillStyle = renk;
      taneler = Array.from({ length: Math.min(110, Math.round(en * boy / 9000)) }, () => tane(Math.random() * boy));
    }
    function kare(simdi) {
      const sure = Math.min((simdi - son) / 1000, 0.05);
      son = simdi;
      const kutu = tuval.getBoundingClientRect();
      const fx = fare.x - kutu.left, fy = fare.y - kutu.top;
      cizim.clearRect(0, 0, en, boy);
      for (const t of taneler) {
        // The pointer passing by drags the flakes near it along.
        if (Math.hypot(t.x - fx, t.y - fy) < 130) t.itme += fare.hiz * sure * 5;
        t.itme = Math.max(-160, Math.min(160, t.itme * (1 - 1.6 * sure)));
        t.evre += sure;
        t.x += (Math.sin(t.evre) * 9 + t.itme) * sure;
        t.y += t.hiz * sure;
        if (t.y > boy + 5) Object.assign(t, tane(-5));
        if (t.x < -5) t.x = en + 5;
        if (t.x > en + 5) t.x = -5;
        cizim.globalAlpha = 0.35 + t.r / 6;
        cizim.beginPath();
        cizim.arc(t.x, t.y, t.r, 0, 6.3);
        cizim.fill();
      }
      fare.hiz *= 0.9;
      istek = requestAnimationFrame(kare);
    }
    function ayarla() {
      cancelAnimationFrame(istek);
      if (!acik()) return cizim.clearRect(0, 0, en, boy);
      if (!gorunur) return;
      son = performance.now();
      istek = requestAnimationFrame(kare);
    }
    new ResizeObserver(() => {
      if (tuval.clientWidth !== en || tuval.clientHeight !== boy) olc();
    }).observe(tuval);
    new IntersectionObserver(([giris]) => {
      gorunur = giris.isIntersecting;
      ayarla();
    }).observe(tuval);
    return ayarla;
  }

  /** The fox walks along the edge of the section; how far depends on the scroll. */
  const iz = document.getElementById("iz");
  function izleriKur() {
    const SVG = "http://www.w3.org/2000/svg";
    const adet = Math.max(5, Math.floor(iz.clientWidth / 58));
    if (iz.childElementCount === adet) return;
    iz.replaceChildren(...Array.from({ length: adet }, () => {
      const pati = document.createElementNS(SVG, "svg");
      pati.setAttribute("viewBox", "0 0 24 24");
      // A paw walking to the right: the pad and four toes, as x, y, rx, ry.
      for (const olcu of [[8, 12, 5, 5.5], [11, 3.5, 2.8, 2], [17.5, 8, 3, 2], [17.5, 16, 3, 2], [11, 20.5, 2.8, 2]]) {
        const parca = document.createElementNS(SVG, "ellipse");
        ["cx", "cy", "rx", "ry"].forEach((ad, sira) => parca.setAttribute(ad, olcu[sira]));
        pati.append(parca);
      }
      return pati;
    }));
  }

  const pencere = document.querySelector(".pencere img");
  const ara = (deger) => Math.max(0, Math.min(1, deger));
  let bekleyen = false;
  function kaydir() {
    bekleyen = false;
    if (!acik()) return;
    const boy = innerHeight;
    pencere.style.setProperty("--acilis", ara((boy - pencere.parentElement.getBoundingClientRect().top) / (boy * 0.75)).toFixed(3));
    const yol = ara((boy * 0.95 - iz.getBoundingClientRect().top) / (boy * 0.6));
    [...iz.children].forEach((pati, sira) => pati.classList.toggle("basildi", sira < Math.round(yol * iz.childElementCount)));
  }
  function kaydirIste() {
    if (bekleyen) return;
    bekleyen = true;
    requestAnimationFrame(kaydir);
  }

  /** The fox looks at the pointer. */
  function bak(olay) {
    fare.hiz = olay.movementX || 0;
    fare.x = olay.clientX;
    fare.y = olay.clientY;
    if (!acik()) return;
    const kutu = tilki.getBoundingClientRect();
    const x = olay.clientX - kutu.left - kutu.width / 2, y = olay.clientY - kutu.top - kutu.height / 2;
    const uzak = Math.hypot(x, y) || 1, adim = Math.min(uzak / 60, 1);
    tilki.style.setProperty("--bx", `${(x / uzak * adim * 3).toFixed(2)}px`);
    tilki.style.setProperty("--by", `${(y / uzak * adim * 2.5).toFixed(2)}px`);
  }

  const karlar = [...document.querySelectorAll("canvas.kar")].map(kar);
  function kur(deger) {
    kok.classList.toggle("hareketli", deger);
    dugmesi.textContent = deger ? "Hareketi durdur" : "Hareketi başlat";
    for (const ayarla of karlar) ayarla();
    kaydirIste();
  }
  function kayitli() {
    try { return localStorage.getItem(ANAHTAR); } catch { return null; }
  }

  dugmesi.hidden = false;
  dugmesi.addEventListener("click", () => {
    const yeni = !acik();
    try { localStorage.setItem(ANAHTAR, yeni ? "acik" : "kapali"); } catch { /* The choice then lasts for this visit only. */ }
    kur(yeni);
  });
  azalt.addEventListener("change", () => kur(!azalt.matches));
  addEventListener("scroll", kaydirIste, { passive: true });
  addEventListener("resize", () => { izleriKur(); kaydirIste(); });
  addEventListener("pointermove", bak, { passive: true });

  const komutlar = document.querySelector(".komutlar");
  new IntersectionObserver(([giris], gozcu) => {
    if (!giris.isIntersecting) return;
    komutlar.classList.add("gorundu");
    gozcu.disconnect();
  }, { threshold: 0.25 }).observe(komutlar);

  izleriKur();
  const secim = kayitli();
  kur(secim ? secim === "acik" : !azalt.matches);
})();
