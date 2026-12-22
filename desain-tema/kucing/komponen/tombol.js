/* Grup "tombol": tombolUtama, tombolKecil, ukuran, pilihan. Semua rupa dari aset/*.svg */
window.Kucing = window.Kucing || {};
(function (K) {
  "use strict";
  var TAHAN_MIN = 75, LEPAS = 320;
  var tenang = window.matchMedia("(prefers-reduced-motion: reduce)");

  function buat(tag, kelas, induk, teks) {
    var e = document.createElement(tag);
    if (kelas) e.className = kelas;
    if (teks != null) e.textContent = teks;
    if (induk) induk.appendChild(e);
    return e;
  }
  function lapis(induk, daftar) { daftar.split(" ").forEach(function (n) { buat("i", n, induk).setAttribute("aria-hidden", "true"); }); }
  function tombol(kelas, induk) { var b = buat("button", kelas, induk); b.type = "button"; return b; }

  /* rasa tekan: tahan selama pointer/Spasi/Enter ditekan, lalu lepas dengan pantulan */
  function rasa(el) {
    var mulai = 0, tunda = 0, usai = 0, ditahan = false;
    function tekan() {
      if (el.disabled) return;
      clearTimeout(tunda); clearTimeout(usai);
      el.classList.remove("is-lepas"); el.classList.add("is-tekan");
      mulai = performance.now(); ditahan = true;
    }
    function lepas() {
      if (!ditahan) return;
      ditahan = false;
      tunda = setTimeout(function () {
        el.classList.remove("is-tekan"); el.classList.add("is-lepas");
        usai = setTimeout(function () { el.classList.remove("is-lepas"); }, LEPAS);
      }, Math.max(0, TAHAN_MIN - (performance.now() - mulai)));
    }
    el.addEventListener("pointerdown", function (ev) { if (ev.button === 0) tekan(); });
    el.addEventListener("pointerup", lepas);
    el.addEventListener("pointercancel", lepas);
    el.addEventListener("pointerenter", function (ev) { if (ev.pointerType !== "touch" && !el.disabled) el.classList.add("is-sentuh"); });
    el.addEventListener("pointerleave", function () { el.classList.remove("is-sentuh"); lepas(); });
    el.addEventListener("keydown", function (ev) {
      if (ev.key !== " " && ev.key !== "Enter") return;
      if (ev.repeat) { ev.preventDefault(); return; }
      tekan();
    });
    el.addEventListener("keyup", function (ev) { if (ev.key === " " || ev.key === "Enter") lepas(); });
    el.addEventListener("focus", function () { if (el.matches(":focus-visible")) el.classList.add("is-fokus"); });
    el.addEventListener("blur", function () { el.classList.remove("is-fokus"); lepas(); });
  }

  function aturTombol(el, label, v) {
    if (v && typeof v === "object") {
      if (v.teks != null) label.textContent = v.teks;
      if (v.mati != null) { el.disabled = !!v.mati; el.classList.toggle("is-mati", !!v.mati); if (v.mati) el.classList.remove("is-tekan", "is-sentuh", "is-lepas"); }
    } else if (v != null) label.textContent = v;
  }

  K.tombolUtama = function (wadah, opsi) {
    opsi = opsi || {};
    var el = tombol("k-tombolUtama", wadah);
    lapis(el, "bayang sisi");
    var empuk = buat("span", "empuk", el);
    ["diam", "sentuh", "tekan", "mati"].forEach(function (s) { lapis(empuk, "muka"); empuk.lastChild.classList.add(s); });
    var label = buat("span", "label", empuk, opsi.teks || "");
    var kaki = buat("span", "kaki", el);
    kaki.setAttribute("aria-hidden", "true");
    for (var n = 1; n <= 4; n++) lapis(buat("span", "jari j" + n, kaki), "cakar kubah");
    lapis(el, "fokus");
    rasa(el);
    el.addEventListener("click", function () { if (opsi.klik) opsi.klik(); });
    var api = { el: el, nilai: function () { return label.textContent; }, atur: function (v) { aturTombol(el, label, v); } };
    api.atur({ mati: !!opsi.mati });
    return api;
  };

  K.tombolKecil = function (wadah, opsi) {
    opsi = opsi || {};
    var el = tombol("k-tombolKecil", wadah);
    lapis(el, "bayang sisi");
    var empuk = buat("span", "empuk", el);
    ["diam", "sentuh", "tekan", "mati"].forEach(function (s) { lapis(empuk, "muka"); empuk.lastChild.classList.add(s); });
    lapis(empuk, "penyok ikan");
    var label = buat("span", "label", empuk, opsi.teks || "");
    lapis(el, "fokus");
    rasa(el);
    el.addEventListener("click", function () { if (opsi.klik) opsi.klik(); });
    var api = { el: el, nilai: function () { return label.textContent; }, atur: function (v) { aturTombol(el, label, v); } };
    api.atur({ mati: !!opsi.mati });
    return api;
  };

  function ayun(el, sudut, lama) {
    if (tenang.matches || !el.animate) return;
    var k = [0, 1, -0.74, 0.48, -0.28, 0.13, -0.05, 0].map(function (f) { return { transform: "rotate(" + (f * sudut).toFixed(2) + "deg)" }; });
    el.animate(k, { duration: lama, easing: "ease-in-out" });
  }
  function geser(ev, i, n) {
    var k = ev.key;
    if (k === "ArrowRight" || k === "ArrowDown") return (i + 1) % n;
    if (k === "ArrowLeft" || k === "ArrowUp") return (i - 1 + n) % n;
    if (k === "Home") return 0;
    if (k === "End") return n - 1;
    return -1;
  }

  K.ukuran = function (wadah, opsi) {
    opsi = opsi || {};
    var daftar = opsi.daftar || ["S", "M", "L", "XL", "XXL", "3XL", "4XL"], banyak = !!opsi.banyak;
    var el = buat("div", "k-ukuran", wadah);
    el.setAttribute("role", banyak ? "group" : "radiogroup");
    el.setAttribute("aria-label", "Ukuran");
    lapis(el, "tali gesper ujung");
    var pilih = {}, chips = [], fokusKe = 0;

    function segar() {
      chips.forEach(function (c, i) {
        var on = !!pilih[daftar[i]];
        c.classList.toggle("is-aktif", on);
        c.setAttribute(banyak ? "aria-pressed" : "aria-checked", on);
        if (!banyak) c.tabIndex = i === fokusKe ? 0 : -1;
      });
    }
    function set(v) {
      pilih = {};
      [].concat(v == null ? [] : v).forEach(function (x) { if (daftar.indexOf(x) >= 0) pilih[x] = true; });
      if (!banyak) fokusKe = Math.max(0, daftar.indexOf([].concat(v)[0]));
      segar();
    }
    function nilai() {
      var s = daftar.filter(function (d) { return pilih[d]; });
      return banyak ? s : (s[0] == null ? null : s[0]);
    }
    function klik(i) {
      var d = daftar[i];
      if (banyak) pilih[d] = !pilih[d];
      else { if (pilih[d]) { ayun(chips[i].firstChild, 8, 600); return; } pilih = {}; pilih[d] = true; fokusKe = i; }
      segar();
      if (pilih[d]) {
        ayun(chips[i].firstChild, 19, 1100);
        [-1, 1].forEach(function (a) { if (chips[i + a]) ayun(chips[i + a].firstChild, -a * 4.5, 700); });
      } else ayun(chips[i].firstChild, 7, 600);
      if (opsi.ubah) opsi.ubah(nilai());
    }
    daftar.forEach(function (d, i) {
      var c = tombol("chip", el);
      if (!banyak) c.setAttribute("role", "radio");
      var g = buat("span", "gantung", c);
      lapis(g, "cincin");
      ["tag diam", "tag sentuh", "tag tekan", "lonceng biasa", "lonceng terang"].forEach(function (k) {
        var e = buat("i", k, g); e.setAttribute("aria-hidden", "true");
      });
      buat("span", "label", g, d);
      lapis(c, "fokus");
      chips.push(c);
      rasa(c);
      c.addEventListener("pointerenter", function (ev) { if (ev.pointerType !== "touch") ayun(g, 5, 650); });
      c.addEventListener("click", function () { klik(i); });
      c.addEventListener("keydown", function (ev) {
        var j = geser(ev, i, daftar.length);
        if (j < 0) return;
        ev.preventDefault();
        chips[j].focus();
        chips[j].classList.add("is-fokus");
        if (!banyak) klik(j);
      });
    });
    set(opsi.aktif);
    return { el: el, nilai: nilai, atur: set };
  };

  K.pilihan = function (wadah, opsi) {
    opsi = opsi || {};
    var daftar = opsi.daftar || [];
    var el = buat("div", "k-pilihan", wadah);
    el.setAttribute("role", "radiogroup");
    lapis(el, "rakbayang rak");
    var baris = buat("div", "baris", el), opsiEl = [], aktif = Math.max(0, daftar.indexOf(opsi.aktif)), urut = 0;
    var kucing = buat("span", "kucing", el);
    kucing.setAttribute("aria-hidden", "true");
    var badan = buat("span", "badan", kucing), tidur = buat("span", "tidur", badan);
    lapis(tidur, "rebah ekor");
    lapis(badan, "lompat");
    var x = 0, jalan = null, lengkung = null;

    function pusat(i) { return baris.offsetLeft + opsiEl[i].offsetLeft + opsiEl[i].offsetWidth / 2 - 26; }
    function taruh() { x = pusat(aktif); kucing.style.transform = "translateX(" + x + "px)"; }
    function tandai() {
      opsiEl.forEach(function (o, i) { o.setAttribute("aria-checked", i === aktif); o.tabIndex = i === aktif ? 0 : -1; });
    }
    function duduk() { opsiEl.forEach(function (o, i) { o.classList.toggle("is-aktif", i === aktif); }); }
    function pindah(i, beritahu) {
      if (i === aktif || i < 0 || i >= daftar.length) return;
      var dariX = jalan ? new DOMMatrix(getComputedStyle(kucing).transform).m41 : x;
      aktif = i; tandai();
      var keX = pusat(i), no = ++urut;
      if (jalan) { jalan.cancel(); lengkung.cancel(); jalan = null; }
      kucing.classList.remove("is-lompat", "ke-kiri", "ke-kanan");
      taruh();
      if (tenang.matches || !kucing.animate) duduk();
      else {
        var lama = Math.min(560, 380 + Math.abs(keX - dariX) * 0.45), tinggi = -Math.min(24, 14 + Math.abs(keX - dariX) * 0.05);
        opsiEl.forEach(function (o) { o.classList.remove("is-aktif", "is-mendarat"); });
        kucing.classList.add("is-lompat", keX > dariX ? "ke-kanan" : "ke-kiri");
        jalan = kucing.animate([{ transform: "translateX(" + dariX + "px)" }, { transform: "translateX(" + keX + "px)" }], { duration: lama, easing: "cubic-bezier(.35,.1,.55,1)" });
        var miring = keX > dariX ? 1 : -1;
        lengkung = badan.animate([
          { transform: "translateY(0) rotate(0deg)" },
          { transform: "translateY(" + tinggi + "px) rotate(" + (-9 * miring) + "deg)", offset: 0.38, easing: "ease-in" },
          { transform: "translateY(" + tinggi * 0.85 + "px) rotate(" + (3 * miring) + "deg)", offset: 0.6, easing: "ease-in" },
          { transform: "translateY(0) rotate(" + (8 * miring) + "deg)" }], { duration: lama, easing: "ease-out" });
        jalan.onfinish = function () {
          if (no !== urut) return;
          jalan = null;
          kucing.classList.remove("is-lompat", "ke-kiri", "ke-kanan");
          duduk();
          opsiEl[aktif].classList.add("is-mendarat");
          badan.animate([{ transform: "scale(1.16,.76)" }, { transform: "scale(.95,1.07)", offset: 0.5 }, { transform: "scale(1,1)" }], { duration: 300, easing: "ease-out" });
          setTimeout(function () { if (no === urut) opsiEl[aktif].classList.remove("is-mendarat"); }, 340);
        };
      }
      if (beritahu && opsi.ubah) opsi.ubah(daftar[aktif]);
    }
    daftar.forEach(function (d, i) {
      var o = tombol("opsi", baris);
      o.setAttribute("role", "radio");
      var emp = buat("span", "empuk", o);
      ["diam", "sentuh", "tekan", "aktif"].forEach(function (s) { var e = buat("i", "bantal " + s, emp); e.setAttribute("aria-hidden", "true"); });
      buat("span", "label", emp, d);
      lapis(o, "fokus");
      opsiEl.push(o);
      rasa(o);
      o.addEventListener("click", function () { pindah(i, true); });
      o.addEventListener("keydown", function (ev) {
        var j = geser(ev, i, daftar.length);
        if (j < 0) return;
        ev.preventDefault();
        opsiEl[j].focus();
        opsiEl[j].classList.add("is-fokus");
        pindah(j, true);
      });
    });
    tandai(); duduk(); taruh();
    if (window.ResizeObserver) new ResizeObserver(function () { if (!jalan) taruh(); }).observe(el);
    return { el: el, nilai: function () { return daftar[aktif]; }, atur: function (v) { pindah(daftar.indexOf(v), false); } };
  };
})(window.Kucing);
