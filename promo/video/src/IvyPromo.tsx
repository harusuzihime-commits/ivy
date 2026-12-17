import React from "react";
import {
  AbsoluteFill,
  Audio,
  Easing,
  interpolate,
  OffthreadVideo,
  Sequence,
  spring,
  staticFile,
  useCurrentFrame,
  useVideoConfig,
} from "remotion";
import durasiSuara from "./durasi.json";

// warna tema Ivy (src/tema.rs)
const HITAM = "#0A0A0A";
const LATAR = "#E9E9E6";
const PUTIH = "#FFFFFF";
const UNGU = "#9B5CFF";
const UNGU_MUDA = "#E6D9FF";
const STABILO = "#D4FF1E";
const PINK = "#FFA6CF";
const HIJAU = "#7DF09B";

const JUDUL = "Impact, 'Arial Black', sans-serif";
const ISI = "'Segoe UI', Arial, sans-serif";
const FPS = 30;

// rekaman jendela Ivy sudah dipotong ke area isi (1918 x 984)
const RASIO = 1918 / 984;

type Klip = {
  src: string;
  mulai: number; // detik di rekaman
  laju?: number;
  fokus?: [number, number]; // titik zoom 0..1 di area isi
  zoom?: [number, number]; // skala awal, akhir
};

type Adegan =
  | { jenis: "hook" }
  | { jenis: "cover"; klip: Klip }
  | {
      jenis: "fitur";
      tata: "kanan" | "kiri" | "atas";
      nomor: string;
      label: string;
      warna: string;
      judul: string[];
      sub: string;
      klip: Klip;
    }
  | { jenis: "tutup" };

export const ADEGAN: Adegan[] = [
  { jenis: "hook" },
  { jenis: "cover", klip: { src: "rekaman/cover.mp4", mulai: 0, zoom: [1, 1] } },
  {
    jenis: "fitur",
    tata: "kanan",
    nomor: "01",
    label: "BERANDA",
    warna: STABILO,
    judul: ["SEMUA ALAT", "SATU LAYAR."],
    sub: "Kartu beranimasi, sidebar bisa diciutkan.",
    klip: { src: "rekaman/beranda.mp4", mulai: 0, zoom: [1, 1.05], fokus: [0.7, 0.35] },
  },
  {
    jenis: "fitur",
    tata: "atas",
    nomor: "02",
    label: "ANTRIAN",
    warna: HIJAU,
    judul: ["BANYAK JOB, SEKALI KLIK."],
    sub: "Layout semua ukuran + mockup jadi sendiri.",
    klip: { src: "rekaman/antrian.mp4", mulai: 0, laju: 1, zoom: [1, 1.12], fokus: [0.55, 0.7] },
  },
  {
    jenis: "fitur",
    tata: "kiri",
    nomor: "03",
    label: "LAYOUT POLA",
    warna: PINK,
    judul: ["POLA TERPETA", "OTOMATIS."],
    sub: "Mentahan + mockup depan & belakang. Zoom halus.",
    klip: { src: "rekaman/layout.mp4", mulai: 0, zoom: [1, 1.1], fokus: [0.5, 0.5] },
  },
  {
    jenis: "fitur",
    tata: "kanan",
    nomor: "04",
    label: "UPSCALE",
    warna: UNGU_MUDA,
    judul: ["KECIL JADI", "TAJAM."],
    sub: "Perbesar 2x–4x pakai AI, di komputer sendiri.",
    klip: { src: "rekaman/upscale.mp4", mulai: 0, zoom: [1.02, 1.3], fokus: [0.86, 0.5] },
  },
  {
    jenis: "fitur",
    tata: "kiri",
    nomor: "05",
    label: "VECTOR",
    warna: STABILO,
    judul: ["PNG JADI SVG.", "WARNA BEBAS."],
    sub: "Klik warna, ganti. Siap dibuka di Corel.",
    klip: { src: "rekaman/vector.mp4", mulai: 0, zoom: [1.02, 1.2], fokus: [0.8, 0.45] },
  },
  { jenis: "tutup" },
];

const MIN_DTK = [3.2, 3.0, 6.6, 8.8, 8.6, 6.4, 8.0, 4.8];
const SUARA_TUNDA = 8; // frame sebelum suara mulai
const durasi = durasiSuara as number[];

export const panjangAdegan = (i: number) => {
  const d = durasi[i] ?? 0;
  return Math.ceil(Math.max(MIN_DTK[i], d + 0.75) * FPS) + SUARA_TUNDA;
};
export const totalFrames = () => ADEGAN.reduce((a, _, i) => a + panjangAdegan(i), 0);

// ---------- bagian kecil

const Titik: React.FC<{ warna?: string; latar?: string }> = ({ warna = "rgba(10,10,10,0.13)", latar = LATAR }) => (
  <AbsoluteFill
    style={{
      backgroundColor: latar,
      backgroundImage: `radial-gradient(${warna} 2.2px, transparent 2.4px)`,
      backgroundSize: "34px 34px",
    }}
  />
);

const masuk = (frame: number, fps: number, tunda: number) =>
  spring({ frame: frame - tunda, fps, config: { damping: 200, stiffness: 180, mass: 0.7 } });

const Stiker: React.FC<{ teks: string; warna: string; miring?: number; ukuran?: number; style?: React.CSSProperties }> = ({
  teks,
  warna,
  miring = -3,
  ukuran = 30,
  style,
}) => (
  <div
    style={{
      display: "inline-block",
      background: warna,
      border: `4px solid ${HITAM}`,
      boxShadow: `7px 7px 0 ${HITAM}`,
      padding: "8px 20px 6px",
      fontFamily: JUDUL,
      fontSize: ukuran,
      letterSpacing: 2,
      color: HITAM,
      transform: `rotate(${miring}deg)`,
      ...style,
    }}
  >
    {teks}
  </div>
);

const Rekaman: React.FC<{ klip: Klip; lebar: number; judul: string; aksen: string }> = ({ klip, lebar, judul, aksen }) => {
  const frame = useCurrentFrame();
  const { durationInFrames } = useVideoConfig();
  const tinggi = Math.round(lebar / RASIO);
  const [z0, z1] = klip.zoom ?? [1, 1];
  const z = interpolate(frame, [0, durationInFrames], [z0, z1], {
    extrapolateRight: "clamp",
    easing: Easing.inOut(Easing.cubic),
  });
  const [fx, fy] = klip.fokus ?? [0.5, 0.5];
  return (
    <div style={{ position: "relative", width: lebar + 10 }}>
      {/* bayangan warna aksen di belakang */}
      <div
        style={{
          position: "absolute",
          left: 26,
          top: 26,
          width: lebar + 10,
          height: tinggi + 58,
          background: aksen,
          border: `5px solid ${HITAM}`,
        }}
      />
      <div
        style={{
          position: "relative",
          border: `5px solid ${HITAM}`,
          background: HITAM,
          boxShadow: `12px 12px 0 ${HITAM}`,
        }}
      >
        <div style={{ height: 48, display: "flex", alignItems: "center", gap: 12, padding: "0 18px", background: HITAM }}>
          {[STABILO, PINK, UNGU].map((w) => (
            <div key={w} style={{ width: 16, height: 16, background: w, border: `2px solid ${PUTIH}` }} />
          ))}
          <div style={{ marginLeft: 14, fontFamily: JUDUL, fontSize: 24, letterSpacing: 2, color: PUTIH }}>{judul}</div>
        </div>
        <div style={{ width: lebar, height: tinggi, overflow: "hidden", position: "relative", background: LATAR }}>
          <div
            style={{
              position: "absolute",
              left: 0,
              top: 0,
              width: lebar,
              height: tinggi,
              transform: `scale(${z})`,
              transformOrigin: `${fx * 100}% ${fy * 100}%`,
            }}
          >
            <OffthreadVideo
              src={staticFile(klip.src)}
              startFrom={Math.round(klip.mulai * FPS)}
              playbackRate={klip.laju ?? 1}
              muted
              style={{ position: "absolute", left: 0, top: 0, width: lebar, height: tinggi }}
            />
          </div>
        </div>
      </div>
    </div>
  );
};

// ---------- adegan

const Hook: React.FC = () => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();
  const baris: { t: string; w: string; latar?: string; tunda: number }[] = [
    { t: "MASIH LAYOUT BAJU", w: PUTIH, tunda: 4 },
    { t: "SATU PER SATU", w: HITAM, latar: STABILO, tunda: 16 },
    { t: "DI COREL?", w: PINK, tunda: 28 },
  ];
  const capek = masuk(frame, fps, 52);
  return (
    <AbsoluteFill style={{ background: HITAM }}>
      <Titik warna="rgba(255,255,255,0.09)" latar={HITAM} />
      <AbsoluteFill style={{ justifyContent: "center", paddingLeft: 170 }}>
        {baris.map((b) => {
          const p = masuk(frame, fps, b.tunda);
          return (
            <div key={b.t} style={{ overflow: "hidden", padding: "6px 0" }}>
              <div
                style={{
                  display: "inline-block",
                  fontFamily: JUDUL,
                  fontSize: 150,
                  lineHeight: 1.02,
                  letterSpacing: 3,
                  color: b.w,
                  background: b.latar,
                  padding: b.latar ? "0 22px" : 0,
                  border: b.latar ? `5px solid ${PUTIH}` : undefined,
                  transform: `translateY(${(1 - p) * 110}%)`,
                }}
              >
                {b.t}
              </div>
            </div>
          );
        })}
      </AbsoluteFill>
      <div style={{ position: "absolute", right: 190, bottom: 150, transform: `scale(${capek})` }}>
        <Stiker teks="CAPEK, KAN?" warna={UNGU} miring={6} ukuran={48} />
      </div>
    </AbsoluteFill>
  );
};

const Cover: React.FC<{ klip: Klip }> = ({ klip }) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();
  const p = masuk(frame, fps, 0);
  const st = masuk(frame, fps, 40);
  return (
    <AbsoluteFill>
      <Titik latar={STABILO} warna="rgba(10,10,10,0.16)" />
      <AbsoluteFill style={{ alignItems: "center", justifyContent: "center" }}>
        <div style={{ transform: `translateY(${(1 - p) * 80}px) rotate(${(1 - p) * -2}deg)`, opacity: p }}>
          <Rekaman klip={klip} lebar={1380} judul="IVY" aksen={UNGU} />
        </div>
      </AbsoluteFill>
      <div style={{ position: "absolute", left: 120, top: 92, transform: `scale(${st})` }}>
        <Stiker teks="KENALIN, IVY!" warna={PINK} ukuran={46} miring={-5} />
      </div>
    </AbsoluteFill>
  );
};

const Fitur: React.FC<{ a: Extract<Adegan, { jenis: "fitur" }> }> = ({ a }) => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();
  const pKlip = masuk(frame, fps, 2);
  const pStiker = masuk(frame, fps, 8);
  const judulMasuk = (i: number) => masuk(frame, fps, 12 + i * 6);
  const pSub = masuk(frame, fps, 26);

  const Teks = (
    <div style={{ display: "flex", flexDirection: a.tata === "atas" ? "row" : "column", alignItems: a.tata === "atas" ? "flex-start" : undefined, gap: a.tata === "atas" ? 40 : 26 }}>
      <div style={{ transform: `scale(${pStiker})`, transformOrigin: "left center", marginTop: a.tata === "atas" ? 14 : 0, flexShrink: 0 }}>
        <Stiker teks={`${a.nomor} — ${a.label}`} warna={a.warna} />
      </div>
      <div style={{ display: "flex", flexDirection: "column", gap: a.tata === "atas" ? 12 : 26 }}>
      <div>
        {a.judul.map((j, i) => (
          <div key={j} style={{ overflow: "hidden" }}>
            <div
              style={{
                fontFamily: JUDUL,
                fontSize: a.tata === "atas" ? 84 : 78,
                lineHeight: 1.04,
                letterSpacing: 2,
                color: HITAM,
                transform: `translateY(${(1 - judulMasuk(i)) * 105}%)`,
              }}
            >
              {j}
            </div>
          </div>
        ))}
      </div>
      <div
        style={{
          fontFamily: ISI,
          fontWeight: 600,
          fontSize: 30,
          lineHeight: 1.35,
          color: "#333",
          maxWidth: a.tata === "atas" ? 1000 : 470,
          opacity: pSub,
          transform: `translateY(${(1 - pSub) * 16}px)`,
        }}
      >
        {a.sub}
      </div>
      </div>
    </div>
  );

  const geser = (1 - pKlip) * (a.tata === "kiri" ? -140 : a.tata === "kanan" ? 140 : 0);
  const naik = a.tata === "atas" ? (1 - pKlip) * 120 : 0;
  const Klip = (lebar: number) => (
    <div style={{ transform: `translate(${geser}px, ${naik}px)`, opacity: Math.min(1, pKlip * 1.4) }}>
      <Rekaman klip={a.klip} lebar={lebar} judul={`IVY / ${a.label}`} aksen={a.warna} />
    </div>
  );

  return (
    <AbsoluteFill>
      <Titik />
      {a.tata === "kanan" && (
        <>
          <div style={{ position: "absolute", left: 110, top: 0, bottom: 0, width: 500, display: "flex", alignItems: "center" }}>{Teks}</div>
          <div style={{ position: "absolute", left: 660, top: 0, bottom: 0, display: "flex", alignItems: "center" }}>{Klip(1110)}</div>
        </>
      )}
      {a.tata === "kiri" && (
        <>
          <div style={{ position: "absolute", left: 110, top: 0, bottom: 0, display: "flex", alignItems: "center" }}>{Klip(1110)}</div>
          <div style={{ position: "absolute", left: 1310, top: 0, bottom: 0, width: 530, display: "flex", alignItems: "center" }}>{Teks}</div>
        </>
      )}
      {a.tata === "atas" && (
        <>
          <div style={{ position: "absolute", left: 330, top: 76, right: 200 }}>{Teks}</div>
          <div style={{ position: "absolute", left: 330, top: 300 }}>{Klip(1200)}</div>
        </>
      )}
    </AbsoluteFill>
  );
};

const Tutup: React.FC = () => {
  const frame = useCurrentFrame();
  const { fps } = useVideoConfig();
  const pLogo = masuk(frame, fps, 2);
  const pKotak = spring({ frame: frame - 14, fps, config: { damping: 14, stiffness: 160 } });
  const pTag = masuk(frame, fps, 22);
  const chip = ["ANTRIAN", "LAYOUT POLA", "MOCKUP", "GANTI PO", "UPSCALE", "VECTOR"];
  const warnaChip = [HIJAU, PUTIH, PINK, PUTIH, UNGU_MUDA, PUTIH];
  return (
    <AbsoluteFill>
      <Titik latar={STABILO} warna="rgba(10,10,10,0.16)" />
      <AbsoluteFill style={{ alignItems: "center", justifyContent: "center", flexDirection: "column", gap: 40 }}>
        <div style={{ display: "flex", alignItems: "flex-end", gap: 26 }}>
          <div
            style={{
              fontFamily: JUDUL,
              fontSize: 330,
              lineHeight: 0.86,
              letterSpacing: 18,
              color: HITAM,
              transform: `translateY(${(1 - pLogo) * 60}px)`,
              opacity: pLogo,
            }}
          >
            IVY
          </div>
          <div
            style={{
              width: 86,
              height: 86,
              background: HITAM,
              marginBottom: 14,
              transform: `scale(${pKotak})`,
            }}
          />
        </div>
        <div
          style={{
            background: HITAM,
            color: PUTIH,
            fontFamily: JUDUL,
            fontSize: 54,
            letterSpacing: 2,
            padding: "14px 34px 10px",
            boxShadow: `10px 10px 0 ${UNGU}`,
            transform: `scale(${pTag}) rotate(-1.5deg)`,
          }}
        >
          KERJA TIM MARKETING JADI LEBIH RINGAN.
        </div>
        <div style={{ display: "flex", gap: 22, marginTop: 34 }}>
          {chip.map((c, i) => {
            const p = masuk(frame, fps, 34 + i * 4);
            return (
              <div
                key={c}
                style={{
                  background: warnaChip[i],
                  border: `4px solid ${HITAM}`,
                  boxShadow: `6px 6px 0 ${HITAM}`,
                  fontFamily: JUDUL,
                  fontSize: 28,
                  letterSpacing: 1.5,
                  padding: "8px 18px 5px",
                  transform: `translateY(${(1 - p) * 40}px)`,
                  opacity: p,
                }}
              >
                {c}
              </div>
            );
          })}
        </div>
      </AbsoluteFill>
    </AbsoluteFill>
  );
};

// wipe keras di setiap pergantian adegan: tiga balok warna menyapu layar
const Sapuan: React.FC<{ warna: string[] }> = ({ warna }) => {
  const frame = useCurrentFrame();
  return (
    <AbsoluteFill style={{ pointerEvents: "none" }}>
      {warna.map((w, i) => {
        const t = frame - i * 2;
        const x = interpolate(t, [0, 9, 18], [-105, 0, 105], {
          extrapolateLeft: "clamp",
          extrapolateRight: "clamp",
          easing: Easing.inOut(Easing.cubic),
        });
        return (
          <div
            key={i}
            style={{
              position: "absolute",
              top: `${(i * 100) / warna.length}%`,
              height: `${100 / warna.length + 0.5}%`,
              left: 0,
              width: "100%",
              background: w,
              borderTop: `5px solid ${HITAM}`,
              borderBottom: `5px solid ${HITAM}`,
              transform: `translateX(${x}%)`,
            }}
          />
        );
      })}
    </AbsoluteFill>
  );
};

const WARNA_SAPU = [
  [STABILO, HITAM, UNGU],
  [UNGU, PINK, HITAM],
  [HITAM, STABILO, PINK],
  [PINK, UNGU, STABILO],
  [STABILO, PINK, HITAM],
  [UNGU, HITAM, STABILO],
  [HITAM, PINK, UNGU],
];

export const IvyPromo: React.FC = () => {
  let awal = 0;
  const isi: React.ReactNode[] = [];
  ADEGAN.forEach((a, i) => {
    const pjg = panjangAdegan(i);
    isi.push(
      <Sequence key={`a${i}`} from={awal} durationInFrames={pjg}>
        {a.jenis === "hook" && <Hook />}
        {a.jenis === "cover" && <Cover klip={a.klip} />}
        {a.jenis === "fitur" && <Fitur a={a} />}
        {a.jenis === "tutup" && <Tutup />}
      </Sequence>,
    );
    if (durasi[i] !== undefined) {
      isi.push(
        <Sequence key={`s${i}`} from={awal + SUARA_TUNDA} durationInFrames={pjg - SUARA_TUNDA + 20}>
          <Audio src={staticFile(`suara/${String(i + 1).padStart(2, "0")}.wav`)} />
        </Sequence>,
      );
    }
    if (i > 0) {
      isi.push(
        <Sequence key={`w${i}`} from={awal - 9} durationInFrames={24}>
          <Sapuan warna={WARNA_SAPU[(i - 1) % WARNA_SAPU.length]} />
        </Sequence>,
      );
    }
    awal += pjg;
  });
  return <AbsoluteFill style={{ background: LATAR }}>{isi}</AbsoluteFill>;
};

