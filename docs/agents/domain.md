# Domain Docs

Cara skill engineering membaca dokumentasi domain repo ini saat menjelajah kode.

## Sebelum menjelajah, baca ini

- **`GLOSSARY.md`** di root repo (satu-satunya konteks di repo ini).
- **`docs/adr/`**: baca ADR yang menyentuh area yang akan dikerjakan.

Kalau berkas-berkas itu belum ada, **lanjut diam-diam**. Jangan menyoroti
ketiadaannya dan jangan menyarankan membuatnya di awal. Skill `/domain-modeling`
(dipanggil lewat `/grill-with-docs` dan `/improve-codebase-architecture`)
membuatnya saat istilah atau keputusan benar-benar sudah disepakati.

## Struktur berkas

Repo ini satu konteks (single-context):

```
/
├── GLOSSARY.md
├── docs/adr/
│   ├── 0001-....md
│   └── 0002-....md
├── rust-os/
└── ubuntu-remix/
```

## Pakai kosakata glosarium

Saat keluaranmu menyebut konsep domain (judul issue, usulan refactor, hipotesis,
nama tes), pakai istilah seperti yang didefinisikan di `GLOSSARY.md`. Jangan
bergeser ke sinonim yang sengaja dihindari glosarium.

Kalau konsep yang dibutuhkan belum ada di glosarium, itu sinyal: entah kamu
mengarang bahasa yang tidak dipakai proyek ini (pertimbangkan ulang), atau ada
celah nyata (catat untuk `/domain-modeling`).

## Tandai konflik ADR

Kalau keluaranmu bertentangan dengan ADR yang ada, sebutkan eksplisit, jangan
menimpanya diam-diam:

> _Bertentangan dengan ADR-0007 (event-sourced orders), tapi layak dibuka lagi
> karena…_
