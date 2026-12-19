# Dua sasaran terpisah: kernel Rust sendiri dan distro Linux ber-userland Rust

Kebutuhan "OS yang bisa dipakai seperti Ubuntu, ditulis Rust" tidak bisa
dipenuhi satu artefak. Kami memisahkannya: `rust-os/` adalah kernel sendiri
(ring 0 sampai userland Rust, bertahun-tahun), sedangkan `ubuntu-remix/`
adalah distro berbasis kernel Linux dengan userland Rust (bisa dipakai dalam
hitungan minggu). Keduanya tidak digabung dalam satu rilis supaya tidak ada
yang mengira ISO remix adalah kernel buatan sendiri.

## Opsi yang dipertimbangkan

- **Hanya kernel sendiri**: murni, tetapi tidak bisa dipakai harian dalam waktu
  dekat; tidak ada driver, jaringan, atau aplikasi.
- **Hanya distro Linux + Rust**: cepat dipakai, tetapi menghapus nilai proyek
  (OS sendiri) dan membuat klaim "OS Rust" menyesatkan.
- **Keduanya, dengan batas jelas** (dipilih).

## Konsekuensi

- Setiap perubahan pada `rust-os/` dinilai dengan kriteria kernel (boot-test,
  persist-test), bukan kriteria distro.
- Setiap perubahan pada `ubuntu-remix/` dinilai dengan kriteria distro (ISO
  boot di 2 GB, pemasangan end-to-end).
- Peta jalan dan urutan tonggak ada di `docs/roadmap.md`.
