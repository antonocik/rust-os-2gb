# Issue tracker: GitHub

Issue dan spec untuk repo ini disimpan sebagai GitHub Issue di
`antonocik/rust-os-2gb`. Semua operasi memakai CLI `gh`.

## Konvensi

- **Buat issue**: `gh issue create --title "..." --body "..."`. Untuk body
  multi-baris pakai heredoc.
- **Baca issue**: `gh issue view <nomor> --json number,title,body,labels,comments`.
- **Daftar issue**: `gh issue list --state open --json number,title,body,labels,comments --jq '[.[] | {number, title, body, labels: [.labels[].name], comments: [.comments[].body]}]'`,
  tambahkan filter `--label` / `--state` sesuai kebutuhan.
- **Jadikan sub-issue**: `gh issue create --parent <induk> ...`, atau
  `gh issue edit <induk> --add-sub-issue <anak>` (`gh` 2.94+). Kalau sub-issue
  tidak tersedia, tulis `Bagian dari #<induk>` di baris pertama body anak.
- **Ketergantungan (blocking)**: pakai issue dependency bawaan GitHub.
  Tambah edge dengan `gh issue create --blocked-by <n>,<n> ...` atau
  `gh issue edit <anak> --add-blocked-by <penghalang>` (`gh` 2.94+). Versi `gh`
  lama: `gh api --method POST repos/<owner>/<repo>/issues/<anak>/dependencies/blocked_by -F issue_id=<id-db-penghalang>`,
  dengan `<id-db-penghalang>` = `gh api repos/<owner>/<repo>/issues/<n> --jq .id`
  (id database, bukan `#nomor`). Kalau dependency tidak tersedia, tulis
  `Dihalangi oleh: #<n>` di baris pertama body anak. Sebuah tiket siap
  dikerjakan kalau semua penghalangnya sudah ditutup.
- **Hitung penghalang terbuka**: `gh api repos/<owner>/<repo>/issues/<n> --jq .issue_dependencies_summary.blocked_by`
  (0 berarti bisa dimulai).
- **Komentar**: `gh issue comment <nomor> --body "..."`
- **Label**: `gh issue edit <nomor> --add-label "..."` / `--remove-label "..."`
- **Tutup**: kirim penjelasan dengan `gh issue comment`, lalu
  `gh issue close <nomor>`. Pada issue yang sudah tertutup,
  `gh issue close --comment` membuang komentarnya tapi tetap exit 0.

Repo diambil dari `git remote -v`; `gh` mendeteksinya otomatis di dalam clone.
Sebelum `gh issue create` pertama di sebuah sesi, pastikan targetnya dengan
`gh repo view --json nameWithOwner`.

## Pull request sebagai permukaan triage

**PR sebagai permukaan permintaan: tidak.** _(Ubah ke `ya` kalau repo ini
memperlakukan PR eksternal sebagai permintaan fitur; `/triage` membaca flag ini.)_

Kalau diubah ke `ya`, PR memakai label dan status yang sama dengan issue, lewat
padanan `gh pr`: `gh pr view <n>`, `gh pr view <n> --comments`, `gh pr diff <n>`,
`gh pr comment`, `gh pr edit --add-label`/`--remove-label`, `gh pr close`.

Nomor issue dan PR berbagi satu ruang nomor, jadi `#42` bisa keduanya: cek
`gh pr view 42`, lalu jatuh ke `gh issue view 42`.

## Saat sebuah skill berkata "publish ke issue tracker"

Buat GitHub Issue.

## Saat sebuah skill berkata "ambil tiket terkait"

Baca seperti **Baca issue** di atas.

## Operasi wayfinding

Dipakai oleh `/wayfinder`. **Peta** adalah satu issue dengan **issue anak**
sebagai tiket.

- **Peta**: satu issue berlabel `wayfinder:map` yang memuat body
  Catatan / Keputusan sejauh ini / Kabut. `gh issue create --label wayfinder:map`.
- **Tiket anak**: issue yang ditautkan ke peta sebagai sub-issue GitHub.
  Label: `wayfinder:<tipe>` (`research`/`prototype`/`grilling`/`task`). Setelah
  diklaim, tiket di-assign ke pengembang yang mengerjakan.
- **Frontier**: sub-issue terbuka milik peta tanpa assignee dan tanpa penghalang
  terbuka, sesuai urutan peta; yang pertama menang.
  `gh api --paginate repos/{owner}/{repo}/issues/<peta>/sub_issues --jq '.[] | select(.state == "open" and (.assignees | length) == 0 and .issue_dependencies_summary.blocked_by == 0) | "#\(.number) \(.title)"'`
- **Klaim**: `gh issue edit <n> --add-assignee @me` — tulisan pertama sesi.
- **Selesaikan**: `gh issue comment <n> --body "<jawaban>"`, `gh issue close <n>`,
  lalu tambahkan penunjuk konteks di bawah heading `## Keputusan sejauh ini`
  pada peta.
