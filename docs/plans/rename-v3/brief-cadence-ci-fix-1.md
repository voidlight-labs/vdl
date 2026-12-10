# Brief cadence: rename v3 CI fix 1

Tanggal: 2026-12-09. Controller: sesi compiler. Arc: rename v3 (dibuka ulang
karena CI merah setelah PR dibuka).

## Temuan

PR `voidlight-labs/vdl#3` (commit `9a22a61`) gagal di job `Test (ubuntu-latest)`,
run `48199553183`. Job `Test (windows-latest)` lulus.

```
test rename::tests::plan_does_not_schedule_symlinked_folders_pointing_outside_the_project ... FAILED
panicked at src/rename.rs:1731:9:
an external symlink named like the chain must not be scheduled:
[PathMove { from: ".../root/attack-vectors.vdl", to: ".../root/vessel.vdl", is_folder: false }]
test result: FAILED. 201 passed; 1 failed; 0 ignored
```

Test itu `#[cfg(unix)]`, jadi tidak pernah dikompilasi maupun dijalankan di
Windows. Angka 335 lulus di Windows tidak mencakup test ini.

## Analisa controller (cek ulang, jangan percaya buta)

`plan_path_map` (`src/rename.rs:1054-1133`) berperilaku benar: folder symlink
`root/.links/attack-vectors` dilewati (baris 1086-1096). Satu-satunya move yang
dijadwalkan adalah file deklarasi head `attack-vectors.vdl` ke `vessel.vdl`,
memang disengaja oleh desain (`head_file_moves`, baris 1101-1114). Yang salah
adalah asersi test: `moves().is_empty()` terlalu luas, karena fixture sengaja
menaruh entity head di file `attack-vectors.vdl`.

## Delta CI-1 (satu-satunya pekerjaan)

Ubah asersi test itu di `src/rename.rs` sehingga menguji maksud namanya:

1. Tidak ada move folder sama sekali (`is_folder == true`).
2. Tidak ada move yang `from`-nya `.links/attack-vectors`.
3. Move file head `root/attack-vectors.vdl` ke `root/vessel.vdl` tetap ada
   (tepat satu move, `is_folder == false`).

Jangan ubah kode produksi `plan_path_map` atau fungsi lain. Jangan ubah test
lain. Jangan sentuh `AGENTS.md`, `docs/`, atau file laporan selain yang
ditunjuk di bawah. Jangan commit, jangan push.

## Bukti yang wajib

- `git diff --stat` menunjukkan hanya `src/rename.rs` (plus file laporan).
- Cuplikan diff asersi baru.
- `cargo test --lib rename` di Windows: lulus, sebutkan jumlah. Ini hanya
  membuktikan tidak ada regresi; test CI-1 sendiri tetap tidak jalan di
  Windows, tulis itu apa adanya.
- Kalau ada lingkungan Linux yang bisa dipakai tanpa mengubah state sistem
  (container yang sudah jalan), jalankan `cargo test --lib
  plan_does_not_schedule_symlinked_folders_pointing_outside_the_project` dan
  tempel outputnya. Kalau tidak ada, tulis "tidak ada lingkungan Linux lokal;
  bukti menunggu CI ubuntu". Jangan menyalakan VM atau menginstal apa pun.

## Laporan

Tambahkan seksi `## CI fix 1` di akhir `docs/plans/rename-v3/report-cadence.md`.
Format response: Status (DONE / DONE_WITH_CONCERNS / BLOCKED), lalu ringkasan,
bukti, dan hal yang tidak terverifikasi. Gate verdict bukan milik kamu.
