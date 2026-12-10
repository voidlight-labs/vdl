# Brief cadence: relatifkan path lokal di dokumen

Tanggal: 2026-12-09. Controller: sesi compiler. Arc: PR #3 (`feature/rename-v3`).

## Alasan

Repo `voidlight-labs/vdl` public. Dokumen di branch ini menulis path absolut
mesin owner (`C:<user-dir>\...`, `F:<drive>\voidlight-...`, `%<appdata-env>%`).
Owner: path absolut tidak perlu. Ini yang menahan merge PR #3.

## Delta PATH-1 (satu-satunya pekerjaan)

Ganti setiap path lokal absolut di dokumen yang diubah branch ini menjadi
bentuk portabel. Jangan ubah apa pun selain path itu: kata lain, angka,
putusan, kutipan laporan, dan urutan tetap.

Pemetaan (pakai backtick seperti asalnya):

| Asal | Jadi |
|---|---|
| `C:<user-dir>\voidlight\vld-compiler\<x>` (juga bentuk `/`) | `<x>`, path relatif repo compiler ini. Untuk repo-nya sendiri tulis "repo compiler" |
| `F:<drive>\voidlight-master-codex\<x>` (juga bentuk `/`) | `voidlight-master-codex/<x>` (path relatif di repo itu, slash maju) |
| `F:<drive>\voidlight-codex\<x>` (juga bentuk `/`) | `voidlight-codex/<x>` (path relatif di vault, slash maju) |
| `%<appdata-env>%\Temp\...`, `$TEMP\...`, `<drive>:\...`, `<gitbash-drive>/Users/...`, `<wsl-mount>/...` | deskripsi tanpa path mesin, misalnya "direktori temp di luar repo". Kalau nama direktori tempnya penting untuk mengulang (mis. `vdl-consumer-example`), pertahankan namanya saja |

Cari sendiri, jangan percaya daftar ini lengkap: jalankan grep pola path
mesin (prefix profil user Windows dengan nama user owner, dua bentuk
separator; prefix drive repo master-codex, dua bentuk separator; variabel
AppData lokal Windows; nama user; drive `A:`; mount Git Bash; mount WSL)
atas semua file `.md` yang berubah di
`git diff origin/main...HEAD --name-only`. Baseline controller: 12 file,
sekitar 155 kemunculan (`docs/crates-phase2-design.md` 7, `plan.md`-nya,
dan file di `docs/plans/crates-phase2/` serta `docs/plans/rename-v3/`).

Batas:
- Hanya file `.md` di dalam diff branch. `src/`, `tests/`, `Cargo.*` tidak
  boleh berubah.
- `docs/plans/rename-v2-echo-review-1.md` SUDAH ada di `main`, bukan bagian
  PR ini: jangan sentuh.
- `AGENTS.md` global memang memakai `F:<drive>\voidlight-codex` sebagai lokasi vault
  untuk Windows. Kalau `AGENTS.md` repo ini menyebut lokasi itu sebagai
  konvensi (bukan sebagai path mesin), boleh dibiarkan; sebutkan keputusan lo.
- Jangan commit, jangan push, jangan stash/checkout/reset.

## Bukti yang wajib

- Daftar file yang lo ubah dengan jumlah kemunculan sebelum dan sesudah.
- Output grep yang sama setelah edit: harus nol untuk semua pola path mesin
  di file-file itu (kecuali pengecualian `AGENTS.md` bila ada, sebutkan).
- `git diff --stat`: hanya file `.md`.
- Pernyataan bahwa `cargo test` tidak perlu dijalankan karena tidak ada
  perubahan kode (atau jalankan `cargo check` bila ragu).

## Laporan

Tambahkan seksi `## PATH-1` di akhir `docs/plans/rename-v3/report-cadence.md`,
TANPA path absolut. Response: Status (DONE / DONE_WITH_CONCERNS / BLOCKED),
ringkasan, bukti, hal yang tidak terverifikasi.
