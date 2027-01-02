journal.cli.backup.config.canonical.recovery.characters = kunci pemulihan kanonis berisi karakter { $Crockford } yang tidak valid

journal.cli.backup.config.canonical.recovery.length = kunci pemulihan kanonis harus tepat 64 karakter

journal.cli.backup.config.entropy = tidak dapat membuat kunci pencadangan.

journal.cli.backup.config.hosted.delete = tidak dapat menghapus detail tersimpan cadangan terenkripsi Anda.

journal.cli.backup.config.hosted.read = tidak dapat membaca detail tersimpan cadangan terenkripsi Anda.

journal.cli.backup.config.hosted.write = tidak dapat menyimpan detail cadangan terenkripsi Anda.

journal.cli.backup.config.invalid.destination.shape = tujuan cadangan harus berupa objek { $JSON }

journal.cli.backup.config.invalid.mode = mode pencadangan harus { $byo } atau { $operated }

journal.cli.backup.config.invalid.offload.bytes = nilai byte pemindahan ke cadangan harus berupa bilangan bulat positif atau null

journal.cli.backup.config.invalid.offload.enabled = status aktif pemindahan ke cadangan harus berupa boolean

journal.cli.backup.config.invalid.offload.shape = konfigurasi pemindahan ke cadangan harus mencakup { $enabled }, { $budget_bytes }, { $floor_bytes }

journal.cli.backup.config.invalid.offload.status = status pemindahan ke cadangan harus { $ok_value }, { $skipped_value }, { $stalled_value }, atau { $error_value }

journal.cli.backup.config.invalid.restore.counters = penghitung pemulihan cadangan harus berupa bilangan bulat nonnegatif

journal.cli.backup.config.invalid.restore.scope = cakupan pemulihan cadangan harus { $day_value }, { $all_value }, atau { $journal_value }

journal.cli.backup.config.invalid.restore.status = status pemulihan cadangan harus { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value }, atau { $error_value }

journal.cli.backup.config.invalid.retention.shape = konfigurasi retensi cadangan harus mencakup { $hourly }, { $daily }, { $weekly }, { $monthly }

journal.cli.backup.config.invalid.retention.value = nilai retensi cadangan harus berupa bilangan bulat nonnegatif

journal.cli.backup.config.invalid.verification.status = status verifikasi cadangan harus { $ok_value }, { $skipped_value }, atau { $error_value }

journal.cli.backup.config.lock.timeout = tidak dapat memperoleh kunci untuk { $path } dalam { $seconds } dtk

journal.cli.backup.config.missing.credential = kredensial cadangan tidak ada: { $key }

journal.cli.backup.config.recovery.parse = kunci pemulihan harus berisi tepat 64 karakter { $Crockford } setelah dibersihkan

journal.cli.backup.config.stored.keys = kunci pencadangan harus berupa string jika ada

journal.cli.backup.config.teardown.recovery.corrupt = catatan penonaktifan dan penghapusan cadangan Anda rusak atau tidak valid.

journal.cli.backup.config.teardown.recovery.delete = tidak dapat menghapus catatan penonaktifan dan penghapusan cadangan Anda.

journal.cli.backup.config.teardown.recovery.read = tidak dapat membaca catatan penonaktifan dan penghapusan cadangan Anda.

journal.cli.backup.config.teardown.recovery.write = tidak dapat menyimpan catatan penonaktifan dan penghapusan cadangan Anda.

journal.cli.backup.config.unsupported.backend = jenis penyimpanan cadangan tidak didukung

journal.cli.backup.destination.backend.prefix = Repositori harus diawali dengan { $backend }: (misalnya { $example }).

journal.cli.backup.destination.hosted = { $company } menjalankan penyimpanan cadangan Anda, jadi tidak ada tujuan yang perlu diubah di sini. kelola di portal layanan.

journal.cli.backup.destination.refused.access = penyimpanan Anda menolak akses. periksa nama bucket, dan pastikan kredensial ini dapat membaca, menulis, dan menghapus di sana. tidak ada yang disimpan.

journal.cli.backup.destination.refused.auth.failed = tujuan menolak kredensial. tidak ada yang disimpan.

journal.cli.backup.destination.refused.backup.key.refused = penyimpanan Anda menerima kredensial ini, tetapi kunci milik jurnal Anda tidak dapat membuka cadangan di sana, jadi tidak ada yang disimpan. minta bantuan untuk masalah ini.

journal.cli.backup.destination.refused.bucket.not.found = kredensial ini tidak dapat membuka bucket dengan nama tersebut. periksa nama bucket di repositori. tidak ada yang disimpan.

journal.cli.backup.destination.refused.locked = cadangan di sana sedang sibuk. coba lagi sebentar lagi. tidak ada yang disimpan.

journal.cli.backup.destination.refused.other = tujuan tidak dapat dibuka. periksa repositori dan kredensial, lalu coba lagi. tidak ada yang disimpan.

journal.cli.backup.destination.refused.repo.missing = tidak ada cadangan ditemukan di sana dengan kredensial ini. tidak ada yang disimpan.

journal.cli.backup.destination.refused.repository.key.refused = sudah ada cadangan di sana yang tidak dapat dibuka oleh kunci pemulihan Anda. pilih tujuan lain. tidak ada yang disimpan.

journal.cli.backup.destination.refused.setup.cut.short = penyiapan sebelumnya di sana terputus dan tidak dapat diselesaikan. gunakan folder kosong di bucket Anda. tidak ada yang disimpan.

journal.cli.backup.destination.refused.timeout = tujuan tidak merespons tepat waktu. periksa repositori dan kredensial, lalu coba lagi. tidak ada yang disimpan.

journal.cli.backup.destination.setup.failed = cadangan tidak dapat disiapkan di sana ({ $reason }). tidak ada yang disimpan.

journal.cli.backup.destination.switch.confirm = untuk beralih, jalankan lagi dengan { $confirm_new_repository_flag }.

journal.cli.backup.destination.switch.lead = itu repositori yang berbeda. cadangan yang ada tetap di tempatnya tanpa diubah, dan jurnal Anda tidak akan dicadangkan ke sana atau dipulihkan dari sana.

journal.cli.backup.enable.complete = Pencadangan diaktifkan.

journal.cli.backup.enable.complete.key = Pencadangan diaktifkan. Kunci pemulihan Anda:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = Kunci pemulihan Anda (catat - ini satu-satunya cara untuk memulihkan):{ $line_break }{ $key_grid }{ $line_break }Konfirmasi dengan meneruskan kunci melalui pipe: { $command_enable }

journal.cli.backup.enable.destination.required = Atur tujuan terlebih dahulu: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = Kunci pemulihan tidak cocok.

journal.cli.backup.enable.refused.access = penyimpanan Anda menolak akses. periksa nama bucket, dan pastikan kredensial ini dapat membaca, menulis, dan menghapus di sana. tidak ada yang diaktifkan.

journal.cli.backup.enable.refused.auth.failed = tujuan menolak kredensial. tidak ada yang diaktifkan.

journal.cli.backup.enable.refused.bucket.not.found = kredensial ini tidak dapat membuka bucket dengan nama tersebut. periksa nama bucket di repositori. tidak ada yang diaktifkan.

journal.cli.backup.enable.refused.locked = cadangan di sana sedang sibuk. coba lagi sebentar lagi. tidak ada yang diaktifkan.

journal.cli.backup.enable.refused.other = tujuan tidak dapat dibuka. periksa repositori dan kredensial, lalu coba lagi. tidak ada yang diaktifkan.

journal.cli.backup.enable.refused.repository.key.refused = sudah ada cadangan di sana yang tidak dapat dibuka oleh kunci pemulihan Anda. pilih tujuan lain. tidak ada yang diaktifkan.

journal.cli.backup.enable.refused.setup.cut.short = penyiapan sebelumnya di sana terputus dan tidak dapat diselesaikan. gunakan folder kosong di bucket Anda. tidak ada yang diaktifkan.

journal.cli.backup.enable.refused.timeout = tujuan tidak merespons tepat waktu. periksa repositori dan kredensial, lalu coba lagi. tidak ada yang diaktifkan.

journal.cli.backup.enable.repository.missing = Repositori tidak ditemukan; siapkan terlebih dahulu atau atur { $recovery_setting } di konfigurasi.

journal.cli.backup.error = Kesalahan: { $message }

journal.cli.backup.existing.enable = pencadangan masih nonaktif. untuk menggunakan cadangan itu, jalankan { $command_enable } { $use_existing_backup_flag }.

journal.cli.backup.existing.lead = jurnal Anda sudah memiliki cadangan di sana. jika digunakan, salinan baru akan ditambahkan ke salinan yang ada di dalamnya. jika salinan jurnal Anda di komputer lain juga dicadangkan ke sana, kedua komputer berbagi satu cadangan: menonaktifkan dan menghapus cadangan di salah satu komputer akan menghapusnya untuk keduanya.

journal.cli.backup.existing.switch = tidak ada yang disimpan. untuk menggunakan cadangan itu, jalankan lagi dengan { $confirm_new_repository_flag } { $use_existing_backup_flag }.

journal.cli.backup.help.destination = usage: { $syntax }

journal.cli.backup.help.offload = usage: { $syntax }

journal.cli.backup.help.recovery.key = usage: { $syntax }

journal.cli.backup.help.root = usage: { $syntax }

journal.cli.backup.hosted.field = { $name } tidak ada.

journal.cli.backup.init.code = Penyiapan repositori gagal ({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = penyiapan repositori gagal.

journal.cli.backup.init.retained = penyiapan repositori gagal; status operasi yang dipertahankan perlu ditinjau.

journal.cli.backup.input.io = kesalahan I/O { $stdin_stream }.

journal.cli.backup.input.json = { $json_format } tidak valid pada { $stdin_stream }: { $error }

journal.cli.backup.input.limit = permintaan { $stdin_stream } melebihi batas input { $json_format }.

journal.cli.backup.input.object = diharapkan objek { $json_format } pada { $stdin_stream }.

journal.cli.backup.offload.media.byte.overflow = total byte media overflow

journal.cli.backup.offload.media.file.overflow = total file media overflow

journal.cli.backup.offload.preview.held = pratinjau pemindahan ke cadangan hanya-baca tidak tersedia. tidak ada pekerjaan pemindahan ke cadangan yang dimulai.

journal.cli.backup.offload.restore.day.invalid = Tanggal tidak valid.

journal.cli.backup.offload.restore.day.or.all = Gunakan tanggal atau { $all_flag }, bukan keduanya.

journal.cli.backup.offload.restore.day.required = Berikan tanggal atau { $all_flag }.

journal.cli.backup.offload.restore.heading = pemulihan pemindahan ke cadangan:

journal.cli.backup.offload.restore.reason.archive.unbound = jurnal Anda tidak dapat memastikan cadangan mana yang menyimpan beberapa file, sehingga file tersebut tidak dipulihkan

journal.cli.backup.offload.restore.reason.auth.failed = kunci yang digunakan jurnal Anda tidak dapat membuka cadangan Anda

journal.cli.backup.offload.restore.reason.backup.not.ready = cadangan Anda belum disiapkan, jadi file yang sudah dipindahkan tidak dapat diambil kembali

journal.cli.backup.offload.restore.reason.destination.admission.failed = jurnal Anda tidak dapat membuka cadangan Anda

journal.cli.backup.offload.restore.reason.failed = pemulihan berhenti sebelum selesai

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
   *[other] { $count } file tidak dapat dibaca dari cadangan Anda
}

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = cadangan terenkripsi tidak aktif di portal layanan, jadi pemulihan berhenti

journal.cli.backup.offload.restore.reason.insufficient.free.space = ruang kosong di komputer ini tidak cukup untuk mengembalikan file

journal.cli.backup.offload.restore.reason.ledger.degraded = sebagian catatan tentang apa yang ada di cadangan Anda tidak dapat dibaca, sehingga jurnal Anda tidak dapat menentukan apa yang harus dipulihkan

journal.cli.backup.offload.restore.reason.legacy.read.failed = salinan cadangan media yang dipindahkan oleh versi jurnal Anda sebelumnya tidak dapat dibaca, sehingga tidak dipulihkan

journal.cli.backup.offload.restore.reason.legacy.review.held = media yang dipindahkan oleh versi jurnal Anda sebelumnya tidak dapat dicocokkan dengan cadangan Anda, sehingga tidak dipulihkan

journal.cli.backup.offload.restore.reason.legacy.verification.failed = salinan cadangan media yang dipindahkan oleh versi jurnal Anda sebelumnya tidak cocok dengan catatannya, sehingga tidak dipulihkan

journal.cli.backup.offload.restore.reason.locked = jurnal Anda atau cadangan Anda sedang sibuk, jadi pemulihan berhenti. coba lagi beberapa menit lagi, dan jika ini terjadi lagi, minta bantuan

journal.cli.backup.offload.restore.reason.missing.file.after.restore = file yang seharusnya kembali bersama pemulihan tidak ada

journal.cli.backup.offload.restore.reason.nothing.to.restore = tidak ada item yang dipindahkan untuk dipulihkan

journal.cli.backup.offload.restore.reason.rclone.unavailable = program { $rclone_program } tidak tersedia

journal.cli.backup.offload.restore.reason.repo.missing = jurnal Anda tidak dapat menemukan cadangan Anda di tujuannya

journal.cli.backup.offload.restore.reason.restic.unavailable = program cadangan { $restic_program } tidak tersedia

journal.cli.backup.offload.restore.reason.restore.conflict = file yang berbeda sudah berada di tempat setidaknya salah satu file ini seharusnya berada, jadi file yang sudah ada di sana dipertahankan dan salinan cadangan tidak dipulihkan

journal.cli.backup.offload.restore.reason.restore.held = jurnal Anda tidak dapat melanjutkan pemulihan

journal.cli.backup.offload.restore.reason.restore.not.published = setidaknya satu file tidak dapat dikembalikan ke jurnal Anda kali ini dan tidak ada yang ditempatkan sebagai gantinya, jadi coba lagi nanti

journal.cli.backup.offload.restore.reason.segment.identity = jurnal Anda tidak dapat mencocokkan beberapa file dengan salah satu rekamannya, sehingga file tersebut tidak dipulihkan

journal.cli.backup.offload.restore.reason.segment.missing = rekaman asal beberapa file sudah tidak ada di jurnal Anda, sehingga file tersebut tidak dipulihkan

journal.cli.backup.offload.restore.reason.stream.marker.failed = file berhasil dipulihkan, tetapi pembaruan catatan jurnal setelahnya gagal

journal.cli.backup.offload.restore.reason.timeout = cadangan Anda membutuhkan waktu terlalu lama untuk merespons, jadi pemulihan berhenti

journal.cli.backup.offload.restore.reason.unknown.code = berhenti tanpa alasan ({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = file yang dipulihkan tidak cocok dengan yang seharusnya, sehingga mungkin rusak

journal.cli.backup.offload.restore.step.unreadable = jalankan pemulihan yang sama lagi. jika itu tidak mengembalikan semuanya, minta bantuan. sampai semuanya kembali, biarkan cadangan Anda apa adanya: jangan nonaktifkan pencadangan atau ubah tujuannya. cadangan itu mungkin menyimpan satu-satunya salinan dari apa yang tidak kembali.

journal.cli.backup.offload.restore.unfinished = pemulihan tidak selesai dengan baik, jadi coba lagi nanti.

journal.cli.backup.offload.status.heading = pemindahan ke cadangan:

journal.cli.backup.offload.status.invalid = status pemindahan ke cadangan tidak valid.

journal.cli.backup.offload.status.overflow = total status media overflow

journal.cli.backup.offload.use.installed = jalankan `{ $command_offload_run }` dengan perintah { $program } yang terinstal.

journal.cli.backup.output.json = tidak dapat membuat output { $json_format }.

journal.cli.backup.pause.already = pencadangan sudah dijeda.

journal.cli.backup.pause.complete = pencadangan dijeda. jalankan `{ $command_resume }` untuk memulainya lagi.

journal.cli.backup.pause.off = pencadangan nonaktif, jadi tidak ada yang dapat dijeda.

journal.cli.backup.paused = pencadangan dijeda, jadi tidak ada yang dijalankan. jalankan `{ $resume }` untuk memulainya lagi.

journal.cli.backup.payload.backend = Jenis penyimpanan tidak ada.

journal.cli.backup.payload.credential = Kredensial tidak ada: { $key }.

journal.cli.backup.payload.credentials = Kredensial tidak ada.

journal.cli.backup.payload.recovery.key = { $key_field } tidak ada.

journal.cli.backup.payload.repository = Repositori tidak ada.

journal.cli.backup.payload.unsupported = Jenis penyimpanan tidak didukung.

journal.cli.backup.prune.busy = pemeriksaan cadangan atau pembersihan lain sedang berjalan, jadi proses ini tidak dijalankan. coba lagi nanti.

journal.cli.backup.prune.complete = Pemangkasan retensi selesai.

journal.cli.backup.prune.damaged = pemeriksaan menemukan kerusakan di cadangan Anda, jadi pembersihan ditahan. minta bantuan untuk masalah ini, dan biarkan cadangan apa adanya sampai saat itu: jangan nonaktifkan pencadangan atau ubah tujuannya.

journal.cli.backup.prune.detail.failure.rclone.unavailable = Pemangkasan gagal: program { $rclone_program } tidak tersedia. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = Pemangkasan gagal: program cadangan { $restic_program } tidak tersedia. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = Pemangkasan gagal: tujuan menolak izin untuk penulisan ini.

journal.cli.backup.prune.failure.auth.failed = Pemangkasan gagal: kunci pencadangan tidak dapat membuka tujuan.

journal.cli.backup.prune.failure.binding.invalid = pemangkasan gagal: tautan jurnal Anda ke cadangan terenkripsi ditolak.

journal.cli.backup.prune.failure.binding.superseded = Pemangkasan gagal: salinan lain jurnal Anda mengambil alih cadangan terenkripsi.

journal.cli.backup.prune.failure.broker.error = Pemangkasan gagal: layanan cadangan yang dijalankan { $company } tidak dapat menyelesaikan permintaan.

journal.cli.backup.prune.failure.broker.unreachable = Pemangkasan gagal: layanan cadangan yang dijalankan { $company } tidak dapat dijangkau.

journal.cli.backup.prune.failure.bucket.not.found = Pemangkasan gagal: kredensial Anda tidak dapat membuka bucket yang disebutkan repositori.

journal.cli.backup.prune.failure.failed = Pemangkasan gagal: berhenti karena kesalahan.

journal.cli.backup.prune.failure.journal.path.unresolved = Pemangkasan gagal: tidak dapat menemukan jurnal Anda.

journal.cli.backup.prune.failure.locked = Pemangkasan gagal: cadangan di tujuan sedang terkunci, biasanya oleh proses yang masih berlangsung atau yang terputus.

journal.cli.backup.prune.failure.not.turned.on.in.portal = Pemangkasan gagal: cadangan terenkripsi tidak aktif di portal layanan.

journal.cli.backup.prune.failure.rclone.unavailable = Pemangkasan gagal: program { $rclone_program } tidak tersedia.

journal.cli.backup.prune.failure.repo.exists = Pemangkasan gagal: sudah ada cadangan di sana.

journal.cli.backup.prune.failure.repo.missing = Pemangkasan gagal: tujuan cadangan Anda tidak dapat ditemukan.

journal.cli.backup.prune.failure.repository.unsupported = Pemangkasan gagal: repositori di pengaturan cadangan Anda tidak diawali dengan { $s3_backend } atau { $b2_backend } agar cocok dengan jenis penyimpanannya.

journal.cli.backup.prune.failure.restic.unavailable = Pemangkasan gagal: program cadangan { $restic_program } tidak tersedia.

journal.cli.backup.prune.failure.timeout = Pemangkasan gagal: berjalan terlalu lama dan berhenti.

journal.cli.backup.prune.failure.unknown.code = Pemangkasan gagal: berhenti tanpa alasan ({ $code }).

journal.cli.backup.prune.failure.unreachable = Pemangkasan gagal: tujuan tidak dapat dijangkau.

journal.cli.backup.prune.skipped = Pemangkasan dilewati (tidak diaktifkan atau tidak dikonfigurasi).

journal.cli.backup.recovery.key.missing = Tidak ada kunci pemulihan yang diatur.

journal.cli.backup.restore.already.set.up = pemulihan tidak dapat dimulai: jurnal Anda sudah disiapkan, jadi tidak dapat ditimpa dengan pemulihan. untuk menggunakan cadangan, mulai jurnal baru dan pilih pemulihan saat penyiapan.

journal.cli.backup.restore.begun.backup.not.found = pemulihan gagal: pemulihan sebelumnya terhenti di tengah jalan, dan cadangan yang sedang disalinnya tidak ada di penyimpanan yang Anda masukkan. jika Anda memasukkan detail penyimpanan saat pertama kali, masukkan detail yang sama. jika tidak, jalankan `solstone journal recovery retry`. atau mulai jurnal baru dan pilih pemulihan saat penyiapan.

journal.cli.backup.restore.complete = pemulihan selesai: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = pemulihan selesai dengan masalah: { $counters }; cadangan tidak lolos pemeriksaan integritas dan mungkin rusak, jadi jurnal Anda tidak diatur untuk memakai cadangan itu ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = pemulihan selesai dengan masalah: { $counters }; pemeriksaan setelahnya tidak dapat memastikan bahwa cadangan utuh, jadi jurnal Anda tidak diatur untuk memakai cadangan itu ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = pemulihan selesai dengan masalah: { $counters }; pemulihan selesai dengan bukti yang terganggu ({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = pemulihan selesai dengan masalah: { $counters }; ringkasan pemulihan tidak ada atau berformat salah ({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = pemulihan gagal: { $counters }.

journal.cli.backup.restore.failure.access = pemulihan gagal: tujuan menolak akses dengan kredensial ini; { $counters }.

journal.cli.backup.restore.failure.auth.failed = pemulihan gagal: kunci pemulihan yang dimasukkan tidak membuka cadangan ini; { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = pemulihan gagal: jurnal Anda tidak dapat dibangun ulang dari file yang dipulihkan; { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = pemulihan gagal: kredensial ini tidak dapat membuka bucket yang disebut oleh repositori; { $counters }.

journal.cli.backup.restore.failure.credentials.refused = pemulihan gagal: tujuan menolak kredensial; { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = pemulihan gagal: tujuan cadangan tidak dapat dijangkau; { $counters }.

journal.cli.backup.restore.failure.destination.invalid = pemulihan gagal: tujuan cadangan tidak valid; { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = pemulihan gagal: jurnal yang dipulihkan tidak dapat disimpan ke tujuannya; { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = pemulihan gagal: pemindaian penuh jurnal yang dipulihkan gagal; { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = pemulihan gagal: ruang kosong tidak cukup untuk pemulihan ini, jadi tidak ada yang berubah; { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = pemulihan gagal: file yang dipulihkan tidak dapat diperiksa; { $counters }.

journal.cli.backup.restore.failure.integrity.failed = pemulihan gagal: cadangan tidak lolos pemeriksaan integritas dan mungkin rusak, jadi jurnal Anda tidak diatur untuk memakai cadangan itu; { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = pemulihan gagal: pemeriksaan setelahnya tidak dapat memastikan bahwa cadangan utuh, jadi jurnal Anda belum siap digunakan; { $counters }. jalankan pemulihan yang sama lagi, atau mulai jurnal baru sebagai gantinya.

journal.cli.backup.restore.failure.invalid.key = pemulihan gagal: kunci pemulihan yang dimasukkan tidak cocok dengan cadangan ini; { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = pemulihan gagal: jurnal Anda sudah disiapkan, jadi tidak dapat ditimpa dengan pemulihan. untuk menggunakan cadangan, mulai jurnal baru dan pilih pemulihan saat penyiapan; { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = pemulihan gagal: tidak ditemukan cadangan jurnal Anda; { $counters }.

journal.cli.backup.restore.failure.locked = pemulihan gagal: cadangan di tujuan sedang sibuk; { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = pemulihan gagal: konfirmasi pemulihan tidak dapat disimpan; { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = pemulihan gagal: kunci pemulihan tidak dapat disimpan; { $counters }.

journal.cli.backup.restore.failure.repo.missing = pemulihan gagal: tidak ada cadangan di tujuan; { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = pemulihan gagal: program cadangan { $restic_program } tidak tersedia; { $counters }.

journal.cli.backup.restore.failure.restore.failed = pemulihan gagal: pemulihan tidak selesai; { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = pemulihan gagal: file tidak dapat ditulis selama pemulihan; { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = pemulihan gagal: hasil pemulihan tidak dapat dicatat; { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = pemulihan gagal: pemulihan selesai tetapi ringkasannya tidak ada; { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = pemulihan gagal: daftar cadangan tidak valid; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = pemulihan gagal: daftar cadangan tidak dapat diambil; { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = pemulihan gagal: daftar cadangan tidak dapat dibaca; { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = pemulihan gagal: lebih dari satu cadangan cocok dan tidak ada yang dapat dipilih otomatis; { $counters }.

journal.cli.backup.restore.failure.timeout = pemulihan gagal: berjalan terlalu lama dan berhenti; { $counters }.

journal.cli.backup.restore.failure.unknown.code = pemulihan gagal: berhenti tanpa alasan ({ $code }); { $counters }.

journal.cli.backup.restore.hosted.choose.ambiguous = snapshot '{ $snapshot }' cocok dengan lebih dari satu cadangan dan tidak dapat dipilih untuk pemulihan.

journal.cli.backup.restore.hosted.choose.cancelled = pemulihan dibatalkan sebelum memilih cadangan.

journal.cli.backup.restore.hosted.choose.empty = tidak ada cadangan yang ditemukan untuk pemulihan ini.

journal.cli.backup.restore.hosted.choose.heading = cadangan yang tersedia:

journal.cli.backup.restore.hosted.choose.invalid = masukkan nomor dari daftar, ID snapshot, atau { $quit } untuk membatalkan.

journal.cli.backup.restore.hosted.choose.missing = tidak ada cadangan yang cocok ditemukan untuk snapshot '{ $snapshot }'.

journal.cli.backup.restore.hosted.choose.noninteractive = beberapa cadangan tersedia. jalankan lagi dengan { $flag } untuk memilih satu.

journal.cli.backup.restore.hosted.choose.prompt = masukkan nomor cadangan atau ID snapshot (atau { $quit } untuk membatalkan):

journal.cli.backup.restore.hosted.done = pemulihan selesai.

journal.cli.backup.restore.hosted.done.snapshot = cadangan { $snapshot } berhasil dipulihkan.

journal.cli.backup.restore.hosted.error.capability = jurnal Anda tidak dapat memulai sesi pemulihan.

journal.cli.backup.restore.hosted.error.degraded = pemulihan selesai dengan masalah dan perlu perhatian.

journal.cli.backup.restore.hosted.error.failed = pemulihan gagal.

journal.cli.backup.restore.hosted.error.operation.missing = pemulihan berhenti melaporkan status sebelum selesai.

journal.cli.backup.restore.hosted.error.portal.url = jurnal Anda mengembalikan URL persetujuan yang tidak aman atau tidak ada.

journal.cli.backup.restore.hosted.error.recovery.mismatch = snapshot atau subtree yang diminta tidak cocok dengan pemulihan yang menunggu ({ $snapshot }, { $subtree }).

journal.cli.backup.restore.hosted.error.recovery.not.hosted = jurnal Anda dijeda saat memulihkan dari penyimpanan milik Anda sendiri, bukan cadangan terenkripsi yang dioperasikan oleh { $company }. jalankan { $cmd } sebagai gantinya.

journal.cli.backup.restore.hosted.error.recovery.state = jurnal Anda dijeda dalam pemulihan ({ $state }) dan tidak dapat memulai pemulihan cadangan terenkripsi yang dioperasikan oleh { $company } saat ini. jalankan { $cmd } untuk memeriksanya.

journal.cli.backup.restore.hosted.error.refused = pemulihan ditolak.

journal.cli.backup.restore.hosted.error.subscription = cadangan terenkripsi belum aktif. selesaikan pengaktifannya di portal layanan, lalu coba pemulihan lagi.

journal.cli.backup.restore.hosted.error.timeout = batas waktu habis saat menunggu persetujuan pemulihan.

journal.cli.backup.restore.hosted.help = usage: { $cmd }{ $line_break }{ $line_break }pulihkan cadangan terenkripsi yang dioperasikan oleh { $company } selama penyiapan atau pemulihan yang dijeda untuk cadangan itu, melalui koneksi lokal jurnal yang sedang berjalan.{ $line_break }{ $line_break }opsi:{ $line_break }  { $flag_file }  baca kunci pemulihan dari file{ $line_break }  { $flag_stdin }        baca kunci pemulihan dari input standar{ $line_break }  { $flag_snap }           ID snapshot yang akan dipulihkan (atau diverifikasi saat pemulihan){ $line_break }  { $flag_sub }       verifikasi subtree yang diharapkan{ $line_break }  { $flag_wait }       detik menunggu persetujuan portal layanan (default 900){ $line_break }  { $flag_poll }      detik di antara pemeriksaan status (default 2){ $line_break }  { $flag_no_qr }                     lewati pencetakan kode QR di terminal{ $line_break }  { $flag_ascii }                  gambar kode QR di terminal dengan ASCII biasa{ $line_break }  { $flag_json }                      cetak satu hasil JSON (tautan persetujuan dikirim ke stderr)

journal.cli.backup.restore.hosted.portal = setujui pemulihan di portal layanan (browser mana saja): { $url }

journal.cli.backup.restore.hosted.prompt.key = kunci pemulihan:

journal.cli.backup.restore.hosted.usage.missing.value = nilai tidak ada untuk { $flag }.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } harus berupa bilangan bulat positif dalam detik.

journal.cli.backup.restore.hosted.usage.unknown = opsi atau argumen tidak dikenal untuk { $cmd }: { $arg }

journal.cli.backup.restore.hosted.waiting = menunggu persetujuan di portal layanan…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = Pencatatan hasil juga gagal: jurnal Anda tidak dapat dibangun ulang dari file yang dipulihkan.

journal.cli.backup.restore.recording.failure.destination.admission.failed = Pencatatan hasil juga gagal: tujuan cadangan tidak dapat dijangkau.

journal.cli.backup.restore.recording.failure.destination.invalid = Pencatatan hasil juga gagal: tujuan cadangan tidak valid.

journal.cli.backup.restore.recording.failure.destination.publish.failed = Pencatatan hasil juga gagal: jurnal yang dipulihkan tidak dapat disimpan ke tujuannya.

journal.cli.backup.restore.recording.failure.full.scan.failed = Pencatatan hasil juga gagal: pemindaian penuh jurnal yang dipulihkan gagal.

journal.cli.backup.restore.recording.failure.insufficient.free.space = Pencatatan hasil juga gagal: ruang kosong tidak cukup untuk pemulihan ini, jadi tidak ada yang berubah.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = Pencatatan hasil juga gagal: file yang dipulihkan tidak dapat diperiksa.

journal.cli.backup.restore.recording.failure.integrity.failed = Pencatatan hasil juga gagal: cadangan tidak lolos pemeriksaan integritas dan mungkin rusak, jadi jurnal Anda tidak diatur untuk memakai cadangan itu.

journal.cli.backup.restore.recording.failure.integrity.unverified = Pencatatan hasil juga gagal: pemeriksaan setelahnya tidak dapat memastikan bahwa cadangan utuh, jadi jurnal Anda belum siap digunakan.

journal.cli.backup.restore.recording.failure.invalid.key = Pencatatan hasil juga gagal: kunci pemulihan yang dimasukkan tidak cocok dengan cadangan ini.

journal.cli.backup.restore.recording.failure.journal.already.set.up = Pencatatan hasil juga gagal: jurnal Anda sudah disiapkan, jadi tidak dapat ditimpa dengan pemulihan. untuk menggunakan cadangan, mulai jurnal baru dan pilih pemulihan saat penyiapan.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = Pencatatan hasil juga gagal: tidak ditemukan cadangan jurnal Anda.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = Pencatatan hasil juga gagal: konfirmasi pemulihan tidak dapat disimpan.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = Pencatatan hasil juga gagal: kunci pemulihan tidak dapat disimpan.

journal.cli.backup.restore.recording.failure.restic.unavailable = Pencatatan hasil juga gagal: program cadangan { $restic_program } tidak tersedia.

journal.cli.backup.restore.recording.failure.restore.failed = Pencatatan hasil juga gagal: pemulihan tidak selesai.

journal.cli.backup.restore.recording.failure.restore.io.failed = Pencatatan hasil juga gagal: file tidak dapat ditulis selama pemulihan.

journal.cli.backup.restore.recording.failure.restore.record.failed = Pencatatan hasil juga gagal: hasil pemulihan tidak dapat dicatat.

journal.cli.backup.restore.recording.failure.restore.summary.missing = Pencatatan hasil juga gagal: pemulihan selesai tetapi ringkasannya tidak ada.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = Pencatatan hasil juga gagal: daftar cadangan tidak valid.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = Pencatatan hasil juga gagal: daftar cadangan tidak dapat diambil.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = Pencatatan hasil juga gagal: daftar cadangan tidak dapat dibaca.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = Pencatatan hasil juga gagal: lebih dari satu cadangan cocok dan tidak ada yang dapat dipilih otomatis.

journal.cli.backup.restore.recording.failure.unknown.code = Pencatatan hasil juga gagal: berhenti tanpa alasan ({ $code }).

journal.cli.backup.restore.unrecorded = pemulihan selesai, tetapi pencatatan hasil gagal: { $counters } ({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = pencadangan dilanjutkan. pencadangan berikutnya berjalan sesuai jadwal biasanya.

journal.cli.backup.resume.not.paused = pencadangan tidak dijeda.

journal.cli.backup.rotation.failed = Rotasi kunci gagal: gagal.

journal.cli.backup.rotation.failure.access = Rotasi kunci gagal: tujuan menolak izin untuk penulisan ini.

journal.cli.backup.rotation.failure.auth.failed = Rotasi kunci gagal: kunci pencadangan tidak dapat membuka tujuan.

journal.cli.backup.rotation.failure.backup.setup.changed = pengaturan cadangan Anda berubah sebelum penggantian ke kunci pemulihan baru selesai, jadi mengganti kunci lagi tidak dapat menyelesaikannya. jalankan `{ $command_show }` lalu simpan kunci baru itu, dan pertahankan juga kunci lama. lalu minta bantuan.

journal.cli.backup.rotation.failure.binding.invalid = rotasi kunci gagal: tautan jurnal Anda ke cadangan terenkripsi ditolak.

journal.cli.backup.rotation.failure.binding.superseded = Rotasi kunci gagal: salinan lain jurnal Anda mengambil alih cadangan terenkripsi.

journal.cli.backup.rotation.failure.broker.error = Rotasi kunci gagal: layanan cadangan yang dijalankan { $company } tidak dapat menyelesaikan permintaan.

journal.cli.backup.rotation.failure.broker.unreachable = Rotasi kunci gagal: layanan cadangan yang dijalankan { $company } tidak dapat dijangkau.

journal.cli.backup.rotation.failure.bucket.not.found = Rotasi kunci gagal: kredensial Anda tidak dapat membuka bucket yang disebutkan repositori.

journal.cli.backup.rotation.failure.credentials.refused = Rotasi kunci gagal: tujuan menolak kredensial.

journal.cli.backup.rotation.failure.failed = Rotasi kunci gagal: berhenti karena kesalahan.

journal.cli.backup.rotation.failure.journal.busy = perubahan lain pada jurnal Anda masih berjalan. coba lagi sebentar lagi.

journal.cli.backup.rotation.failure.journal.path.unresolved = Rotasi kunci gagal: tidak dapat menemukan jurnal Anda.

journal.cli.backup.rotation.failure.locked = Rotasi kunci gagal: cadangan di tujuan sedang terkunci, biasanya oleh proses yang masih berlangsung atau yang terputus.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = Rotasi kunci gagal: cadangan terenkripsi tidak aktif di portal layanan.

journal.cli.backup.rotation.failure.pds.recovery.bound = kunci pemulihan Anda tidak dapat diganti, karena server data pribadi jurnal Anda bergantung padanya.

journal.cli.backup.rotation.failure.rclone.unavailable = Rotasi kunci gagal: program { $rclone_program } tidak tersedia.

journal.cli.backup.rotation.failure.recovery.key.refused = kunci pemulihan yang dimiliki jurnal Anda tidak membuka cadangan ini, jadi kunci tidak dapat diganti di sini. minta bantuan untuk masalah ini.

journal.cli.backup.rotation.failure.repo.exists = Rotasi kunci gagal: sudah ada cadangan di sana.

journal.cli.backup.rotation.failure.repo.missing = Rotasi kunci gagal: tujuan cadangan Anda tidak dapat ditemukan.

journal.cli.backup.rotation.failure.repository.unsupported = Rotasi kunci gagal: repositori di pengaturan cadangan Anda tidak diawali dengan { $s3_backend } atau { $b2_backend } agar cocok dengan jenis penyimpanannya.

journal.cli.backup.rotation.failure.restic.unavailable = Rotasi kunci gagal: program cadangan { $restic_program } tidak tersedia.

journal.cli.backup.rotation.failure.timeout = Rotasi kunci gagal: berjalan terlalu lama dan berhenti.

journal.cli.backup.rotation.failure.unknown.code = Rotasi kunci gagal: berhenti tanpa alasan ({ $code }).

journal.cli.backup.rotation.failure.unreachable = Rotasi kunci gagal: tujuan tidak dapat dijangkau.

journal.cli.backup.rotation.key = Kunci pemulihan baru (catat):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.keys.changing = penggantian ke kunci pemulihan baru belum selesai. jalankan `{ $command_show }` lalu simpan kunci baru itu, dan pertahankan juga kunci lama. ganti kunci lagi untuk menyelesaikannya dengan kunci baru yang sama. jika tidak berhasil, minta bantuan.

journal.cli.backup.rotation.keys.replaced = jalankan `{ $command_show }` lalu simpan kunci yang ditampilkannya. itulah kunci yang membuka cadangan Anda sekarang.

journal.cli.backup.rotation.keys.unchanged = kunci pemulihan Anda tidak diganti. pertahankan kunci yang sudah Anda simpan.

journal.cli.backup.rotation.skipped = Rotasi kunci pemulihan dilewati (pencadangan tidak dikonfigurasi).

journal.cli.backup.run.complete = Pencadangan selesai (snapshot { $snapshot }).

journal.cli.backup.run.failure.access = Pencadangan gagal: tujuan menolak izin untuk penulisan ini.

journal.cli.backup.run.failure.auth.failed = Pencadangan gagal: kunci pencadangan tidak dapat membuka tujuan.

journal.cli.backup.run.failure.binding.invalid = pencadangan gagal: tautan jurnal Anda ke cadangan terenkripsi ditolak.

journal.cli.backup.run.failure.binding.superseded = Pencadangan gagal: salinan lain jurnal Anda mengambil alih cadangan terenkripsi.

journal.cli.backup.run.failure.broker.error = Pencadangan gagal: layanan cadangan yang dijalankan { $company } tidak dapat menyelesaikan permintaan.

journal.cli.backup.run.failure.broker.unreachable = Pencadangan gagal: layanan cadangan yang dijalankan { $company } tidak dapat dijangkau.

journal.cli.backup.run.failure.bucket.not.found = Pencadangan gagal: kredensial Anda tidak dapat membuka bucket yang disebutkan repositori.

journal.cli.backup.run.failure.failed = Pencadangan gagal: berhenti karena kesalahan.

journal.cli.backup.run.failure.journal.path.unresolved = Pencadangan gagal: tidak dapat menemukan jurnal Anda.

journal.cli.backup.run.failure.locked = Pencadangan gagal: cadangan di tujuan sedang terkunci, biasanya oleh proses yang masih berlangsung atau yang terputus.

journal.cli.backup.run.failure.not.turned.on.in.portal = Pencadangan gagal: cadangan terenkripsi tidak aktif di portal layanan.

journal.cli.backup.run.failure.rclone.unavailable = Pencadangan gagal: program { $rclone_program } tidak tersedia.

journal.cli.backup.run.failure.repo.exists = Pencadangan gagal: sudah ada cadangan di sana.

journal.cli.backup.run.failure.repo.missing = Pencadangan gagal: tujuan cadangan Anda tidak dapat ditemukan.

journal.cli.backup.run.failure.repository.unsupported = Pencadangan gagal: repositori di pengaturan cadangan Anda tidak diawali dengan { $s3_backend } atau { $b2_backend } agar cocok dengan jenis penyimpanannya.

journal.cli.backup.run.failure.restic.unavailable = Pencadangan gagal: program cadangan { $restic_program } tidak tersedia.

journal.cli.backup.run.failure.timeout = Pencadangan gagal: berjalan terlalu lama dan berhenti.

journal.cli.backup.run.failure.unknown.code = Pencadangan gagal: berhenti tanpa alasan ({ $code }).

journal.cli.backup.run.failure.unreachable = Pencadangan gagal: tujuan tidak dapat dijangkau.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
   *[other] Pencadangan sebagian (snapshot { $snapshot }). { $count } file tidak dapat dibaca, sehingga tidak disertakan di dalamnya. Jalankan `{ $command }` lagi setelah masalah itu diperbaiki.
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
   *[other] Pencadangan sebagian (snapshot { $snapshot }). { $count } file tidak dapat dibaca, sehingga tidak disertakan di dalamnya. Yang pertama: { $reason }. Jalankan `{ $command }` lagi setelah masalah itu diperbaiki.
}

journal.cli.backup.run.partial.snapshot.unmeasured = Pencadangan sebagian (snapshot { $snapshot }). beberapa file tidak dapat dibaca, sehingga tidak disertakan di dalamnya. Jalankan `{ $command_run }` lagi setelah masalah itu diperbaiki.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
   *[other] Pencadangan sebagian. { $count } file tidak dapat dibaca, sehingga tidak disertakan di dalamnya, dan snapshot tidak dapat dipastikan. Jalankan `{ $command }` lagi setelah masalah itu diperbaiki.
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
   *[other] Pencadangan sebagian. { $count } file tidak dapat dibaca, sehingga tidak disertakan di dalamnya, dan snapshot tidak dapat dipastikan. Yang pertama: { $reason }. Jalankan `{ $command }` lagi setelah masalah itu diperbaiki.
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = Pencadangan sebagian. beberapa file tidak dapat dibaca, sehingga tidak disertakan di dalamnya, dan snapshot tidak dapat dipastikan. Jalankan `{ $command_run }` lagi setelah masalah itu diperbaiki.

journal.cli.backup.run.skipped = Pencadangan dilewati (tidak diaktifkan atau tidak dikonfigurasi).

journal.cli.backup.run.taken.over = Pencadangan gagal: salinan lain jurnal Anda mengambil alih cadangan terenkripsi, jadi pencadangan nonaktif di sini.

journal.cli.backup.skipped.turning.off = cadangan Anda sedang dinonaktifkan dan dihapus, jadi proses ini tidak dijalankan.

journal.cli.backup.step.check.storage = jika penyimpanan atau kredensialnya berubah, pilih "ubah tujuan" di jurnal Anda. untuk hal lainnya, minta bantuan.

journal.cli.backup.step.find.storage = periksa apakah bucket dan folder Anda masih ada. jika sudah dipindahkan, pilih "ubah tujuan" di jurnal Anda. jika sudah tidak ada, minta bantuan sebelum Anda menyiapkan yang baru.

journal.cli.backup.step.if.this.stays = jika ini berlanjut, minta bantuan.

journal.cli.backup.step.link.again = jika ini salinan lama jurnal Anda, hentikan dan jangan tautkan. jika tidak, buka halaman cadangan di jurnal Anda dan pilih "siapkan pencadangan" untuk menautkannya lagi. jika sol pbc tidak lagi menyimpan cadangan lama Anda, ini memulai cadangan baru. jika tautan ditolak lagi, minta bantuan.

journal.cli.backup.step.support = minta bantuan: { $support_link }

journal.cli.backup.step.try.by.hand = jalankan `{ $command_run }` untuk mencoba lagi. jika ini terjadi lagi, minta bantuan.

journal.cli.backup.step.turn.on.in.portal.then.try = aktifkan di sana, lalu pilih "cadangkan sekarang" di jurnal Anda. 30 hari setelah cadangan terenkripsi berhenti, sol pbc menghapus cadangan yang disimpannya.

journal.cli.backup.teardown.already.off = pencadangan sudah nonaktif, jadi tidak ada yang perlu dinonaktifkan.

journal.cli.backup.teardown.backup.only.held = cadangan Anda menyimpan satu-satunya salinan dari sebagian media Anda, jadi tidak ada perubahan cadangan yang dilakukan. pulihkan semuanya dari halaman cadangan terlebih dahulu, lalu coba lagi.

journal.cli.backup.teardown.confirm = Menolak menonaktifkan dan menghapus cadangan tanpa { $yes_flag }. Tindakan ini melupakan semua snapshot.

journal.cli.backup.teardown.prelaunch.held = penonaktifan dan penghapusan cadangan Anda tidak tersedia di sini. tidak ada perubahan cadangan yang dilakukan.

journal.cli.backup.teardown.question.command = untuk menonaktifkan cadangan Anda dan juga menghapus semua ini, jalankan: { $command }

journal.cli.backup.usage.destination = { $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: kesalahan: argumen berikut wajib diisi: { $required }

journal.cli.backup.usage.missing.offload = { $command }: kesalahan: argumen berikut wajib diisi: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: kesalahan: argumen berikut wajib diisi: { $required }

journal.cli.backup.usage.missing.root = { $command }: kesalahan: argumen berikut wajib diisi: { $required }

journal.cli.backup.usage.offload = { $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.backup.usage.root = { $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.brain.arguments.invalid = { $command }: kesalahan: argumen tidak valid

journal.cli.brain.busy = Pemikiran sibuk: pemeriksaan sudah berjalan

journal.cli.brain.check.config = pemeriksaan pemikiran gagal: tidak dapat membaca konfigurasi jurnal: { $detail }

journal.cli.brain.check.failure = pemeriksaan pemikiran gagal: { $detail }

journal.cli.brain.check.fingerprint.options = sidik jari aktif yang diharapkan dan ketiadaan yang diharapkan tidak dapat digunakan bersamaan

journal.cli.brain.check.key.missing = penyedia memerlukan kunci, dan jurnal Anda tidak dapat memastikan bahwa hasilnya tersimpan.

journal.cli.brain.check.key.rejected = penyedia menolak kunci ini, dan jurnal Anda tidak dapat memastikan bahwa hasilnya tersimpan.

journal.cli.brain.check.open.directory = pembukaan turunan direktori datar gagal untuk { $path }: { $reason }

journal.cli.brain.check.random = tidak dapat membuat byte acak yang aman

journal.cli.brain.heading.blocked = Pemikiran diblokir: { $reason }

journal.cli.brain.heading.blocked.component = Pemikiran diblokir: { $reason } ({ $component })

journal.cli.brain.heading.checking = Pemikiran sedang diperiksa: { $reason }

journal.cli.brain.heading.checking.component = Pemikiran sedang diperiksa: { $reason } ({ $component })

journal.cli.brain.heading.other = Pemikiran { $state }: { $reason }

journal.cli.brain.heading.other.component = Pemikiran { $state }: { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = Pemikiran tidak berfungsi: { $reason }

journal.cli.brain.heading.unhealthy.component = Pemikiran tidak berfungsi: { $reason } ({ $component })

journal.cli.brain.heading.unknown = Pemikiran tidak diketahui: { $reason }

journal.cli.brain.heading.unknown.component = Pemikiran tidak diketahui: { $reason } ({ $component })

journal.cli.brain.help.refresh = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }Keluarkan { $json_format } alih-alih output biasa{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = usage: { $syntax }{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }tampilkan pesan bantuan ini lalu keluar

journal.cli.brain.help.root = usage: { $syntax }{ $line_break }{ $line_break }CLI status otak aktif dan penyegaran terbatas.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }Tampilkan status otak aktif{ $line_break }    { $refresh }Jalankan satu pemeriksaan otak aktif terbatas{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }tampilkan pesan bantuan ini lalu keluar

journal.cli.brain.help.status = usage: { $syntax }{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }Keluarkan { $json_format } alih-alih output biasa

journal.cli.brain.hold.capacity = kapasitas penangguhan kredensial tidak tersedia

journal.cli.brain.hold.invalid.provider = penyedia penangguhan kredensial tidak didukung

journal.cli.brain.hold.root.changed = direktori root jurnal yang lolos admisi berubah

journal.cli.brain.hold.superseded = validasi kredensial digantikan oleh yang baru

journal.cli.brain.hold.unavailable = status penangguhan kredensial tidak tersedia

journal.cli.brain.ready.byo = Pemikiran siap: model Anda sendiri

journal.cli.brain.ready.byo.checked = Pemikiran siap: model Anda sendiri, diperiksa { $age } yang lalu

journal.cli.brain.ready.byo.model = Pemikiran siap: model Anda sendiri { $model }

journal.cli.brain.ready.byo.model.checked = Pemikiran siap: model Anda sendiri { $model }, diperiksa { $age } yang lalu

journal.cli.brain.ready.local = Pemikiran siap: pemikiran lokal

journal.cli.brain.ready.local.checked = Pemikiran siap: pemikiran lokal, diperiksa { $age } yang lalu

journal.cli.brain.ready.local.model = Pemikiran siap: pemikiran lokal { $model }

journal.cli.brain.ready.local.model.checked = Pemikiran siap: pemikiran lokal { $model }, diperiksa { $age } yang lalu

journal.cli.brain.ready.other = Pemikiran siap: { $lane }

journal.cli.brain.ready.other.checked = Pemikiran siap: { $lane }, diperiksa { $age } yang lalu

journal.cli.brain.ready.other.model = Pemikiran siap: { $lane } { $model }

journal.cli.brain.ready.other.model.checked = Pemikiran siap: { $lane } { $model }, diperiksa { $age } yang lalu

journal.cli.brain.ready.spp = Pemikiran siap: pemrosesan rahasia

journal.cli.brain.ready.spp.checked = Pemikiran siap: pemrosesan rahasia, kesiapan diperiksa { $age } yang lalu

journal.cli.brain.ready.spp.model = Pemikiran siap: pemrosesan rahasia { $model }

journal.cli.brain.ready.spp.model.checked = Pemikiran siap: pemrosesan rahasia { $model }, kesiapan diperiksa { $age } yang lalu

journal.cli.brain.ready.unknown = Pemikiran siap: tidak diketahui

journal.cli.brain.ready.unknown.checked = Pemikiran siap: tidak diketahui, diperiksa { $age } yang lalu

journal.cli.brain.ready.unknown.model = Pemikiran siap: tidak diketahui { $model }

journal.cli.brain.ready.unknown.model.checked = Pemikiran siap: tidak diketahui { $model }, diperiksa { $age } yang lalu

journal.cli.brain.settlement.fingerprint.changed = kunci sidik jari terlindungi berubah setelah validasi

journal.cli.brain.settlement.publication.changed = validasi kredensial berubah setelah publikasi

journal.cli.brain.settlement.root.changed = jalur jurnal yang lolos admisi berubah

journal.cli.brain.settlement.selection.changed = pemilihan kredensial berubah selama penyegaran

journal.cli.brain.settlement.unconfirmed = publikasi validasi kredensial tidak terkonfirmasi

journal.cli.brain.settlement.validation.changed = validasi kredensial berubah setelah penyegaran

journal.cli.brain.usage = usage: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = agregat pemeriksaan memerlukan penanda pemeriksaan yang cocok

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = alasan pemeriksaan bukan bukti komponen yang valid

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = status komponen tidak cocok dengan agregat alasan

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = nilai enum diagnostik tidak diizinkan

journal.cli.brain.validation.diagnostic.key.not.allowed = kunci diagnostik tidak diizinkan

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = nilai diagnostik harus berupa string enum

journal.cli.brain.validation.does.not.match.aggregate.state = tidak cocok dengan { $token_aggregate_state }

journal.cli.brain.validation.expected.sha256.hex.string = diharapkan string heksadesimal { $token_sha_256 }

journal.cli.brain.validation.is.required.when.status.is.ok = wajib diisi saat status ok

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = tidak ada bukti yang berlaku untuk opsi tersebut tanpa penyebab berprioritas lebih tinggi

journal.cli.brain.validation.must.be.a.non.negative.integer = harus berupa bilangan bulat nonnegatif

journal.cli.brain.validation.must.be.a.sha256.hex.digest = harus berupa hash heksadesimal { $token_sha_256 }

journal.cli.brain.validation.must.be.a.string = harus berupa string

journal.cli.brain.validation.must.be.a.string.or.null = harus berupa string atau null

journal.cli.brain.validation.must.be.an.integer = harus berupa bilangan bulat

journal.cli.brain.validation.must.be.an.iso8601.timestamp = harus berupa stempel waktu { $token_iso_8601 }

journal.cli.brain.validation.must.be.an.object = harus berupa objek

journal.cli.brain.validation.must.be.evidence.recordable = harus dapat dicatat sebagai bukti

journal.cli.brain.validation.must.be.non.empty = tidak boleh kosong

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = harus null saat { $token_aggregate_state } siap

journal.cli.brain.validation.must.be.provider.key.invalid = harus { $token_provider_key_invalid }

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = harus diisi saat { $token_aggregate_state } tidak siap

journal.cli.brain.validation.non.ok.evidence.requires.reason = bukti non-ok memerlukan alasan

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted } hanya valid untuk generate

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = alasan { $token_not_attempted } harus mengulangi alasan prasyarat penyebab

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } memerlukan prasyarat non-ok

journal.cli.brain.validation.ok.evidence.requires.null.reason = bukti ok memerlukan alasan null

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = pembaruan prasyarat memerlukan status ok atau kegagalan yang dinyatakan

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = alasan tidak diizinkan untuk komponen bukti

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = agregat/alasan catatan tidak cocok dengan bukti

journal.cli.brain.validation.unknown.field = kolom tidak dikenal

journal.cli.brain.validation.unknown.top.level.field = kolom tingkat teratas tidak dikenal

journal.cli.brain.validation.unknown.value = nilai tidak dikenal

journal.cli.brain.validation.unsupported.binding.version = versi ikatan tidak didukung

journal.cli.brain.validation.unsupported.schema.version = versi skema tidak didukung

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = sidik jari otak aktif tidak tersedia

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = alasan penghentian otak bukan bukti yang dapat dicatat

journal.cli.brain.writer.brain.fingerprint.changed = sidik jari otak berubah

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = kunci sidik jari otak tidak tersedia

journal.cli.brain.writer.brain.lane.changed = opsi otak berubah

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = bukti prasyarat otak tidak aman

journal.cli.brain.writer.brain.record.changed.during.inspection = Catatan otak berubah selama pemeriksaan

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = penanda pemeriksaan penyegaran otak tidak ada

journal.cli.brain.writer.brain.refresh.permit.expired = izin penyegaran otak kedaluwarsa

journal.cli.brain.writer.brain.refresh.record.revision.changed = revisi catatan penyegaran otak berubah

journal.cli.brain.writer.brain.refresh.revision.changed = revisi penyegaran otak berubah

journal.cli.brain.writer.brain.refresh.run.id.changed = ID proses penyegaran otak berubah

journal.cli.brain.writer.brain.runtime.failure.marker.changed = penanda kegagalan runtime otak berubah

journal.cli.brain.writer.configuration.rejection.changed.after.publication = penolakan konfigurasi berubah setelah publikasi

journal.cli.brain.writer.credential.authority.changed.during.inspection = otoritas kredensial berubah selama pemeriksaan

journal.cli.brain.writer.credential.authority.changed.during.observation = otoritas kredensial berubah selama observasi

journal.cli.brain.writer.credential.authority.is.not.an.object = otoritas kredensial bukan objek

journal.cli.brain.writer.credential.authority.is.unreadable = otoritas kredensial tidak dapat dibaca

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = otoritas ikatan kredensial tidak dapat dibaca: { $error }

journal.cli.brain.writer.credential.hold.authority.changed = otoritas penangguhan kredensial berubah

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = otoritas penangguhan kredensial bukan objek

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = otoritas penangguhan kredensial tidak dapat dibaca: { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = otoritas observasi kredensial bukan objek

journal.cli.brain.writer.credential.observation.authority.is.unreadable = otoritas observasi kredensial tidak dapat dibaca

journal.cli.brain.writer.credential.observation.changed.during.refresh = observasi kredensial berubah selama penyegaran

journal.cli.brain.writer.credential.observation.changed.during.work = observasi kredensial berubah selama proses

journal.cli.brain.writer.credential.observation.identity.is.invalid = identitas observasi kredensial tidak valid

journal.cli.brain.writer.credential.observation.lacks.original.binding = observasi kredensial tidak memiliki ikatan asli

journal.cli.brain.writer.credential.observations.are.not.an.object = observasi kredensial bukan objek

journal.cli.brain.writer.credential.process.state.changed.during.inspection = status proses kredensial berubah selama pemeriksaan

journal.cli.brain.writer.credential.publication.reservation.is.absent = reservasi publikasi kredensial tidak ada

journal.cli.brain.writer.credential.rejection.changed.after.publication = penolakan kredensial berubah setelah publikasi

journal.cli.brain.writer.credential.rejection.changed.during.refresh = penolakan kredensial berubah selama penyegaran

journal.cli.brain.writer.credential.rejection.changed.during.validation = penolakan kredensial berubah selama validasi

journal.cli.brain.writer.field.must.be.an.object = { $field } harus berupa objek

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = kunci sidik jari terlindungi berubah setelah penolakan

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = kunci sidik jari terlindungi berubah selama admisi

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = kunci sidik jari terlindungi berubah selama pemeriksaan

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = kunci sidik jari terlindungi berubah selama validasi

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = kunci sidik jari terlindungi tidak ada sementara ikatan kredensial ada

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = kunci sidik jari terlindungi tidak ada sementara otoritas kredensial ada

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = kunci sidik jari terlindungi tidak tersedia

journal.cli.brain.writer.reason.is.not.recordable.evidence = alasan bukan bukti yang dapat dicatat

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = bukti penolakan penyegaran tidak cocok dengan probe-nya

journal.cli.brain.writer.rejection.receipt.root.provider.changed = root/penyedia bukti penolakan berubah

journal.cli.brain.writer.settled.credential.observation.changed.during.work = observasi kredensial yang sudah ditetapkan berubah selama proses

journal.cli.brain.writer.validation.result.does.not.match.its.credential = hasil validasi tidak cocok dengan kredensialnya

journal.cli.brain.writer.validation.result.is.not.an.object = hasil validasi bukan objek

journal.cli.offload.guidance.changed.retry = pemindahan ke cadangan berhenti karena jurnal Anda berubah saat proses itu berjalan. tidak ada yang dihapus dari komputer ini. jalankan lagi.

journal.cli.offload.guidance.changed.review = pemindahan ke cadangan berhenti karena jurnal Anda berubah saat proses itu berjalan. tidak ada yang dikeluarkan dari komputer ini. minta bantuan untuk masalah ini.

journal.cli.offload.guidance.clock = jam yang dipakai operasi ini tidak dapat dipastikan.

journal.cli.offload.guidance.journal = folder jurnal Anda tidak dapat dipastikan, jadi pemindahan ke cadangan berhenti. jalankan lagi, dan jika berhenti lagi, minta bantuan.

journal.cli.offload.guidance.platform = pelaksanaan pemindahan ke cadangan tidak tersedia di platform ini.

journal.cli.offload.guidance.start = pemindahan ke cadangan tidak dimulai.

journal.cli.offload.guidance.tool = gunakan perintah { $solstone } yang terinstal beserta alat pencadangan bawaannya.

journal.cli.offload.guidance.unfinished = pemindahan ke cadangan berhenti sebelum selesai. proses ini tidak akan menghapus file asli sebelum salinannya di cadangan Anda diperiksa. jalankan lagi, dan jika berhenti lagi, minta bantuan.

journal.cli.offload.stopped.archive.activity.busy = pemindahan ke cadangan berhenti: operasi pencadangan atau pemulihan lain sudah berjalan.

journal.cli.offload.stopped.archive.activity.unavailable = pemindahan ke cadangan berhenti: pekerjaan pencadangan atau pemulihan tidak dapat disiapkan.

journal.cli.offload.stopped.archive.cancelled = pemindahan ke cadangan berhenti: operasi arsip dibatalkan.

journal.cli.offload.stopped.archive.clock.changed = pemindahan ke cadangan berhenti: jam arsip bergerak mundur.

journal.cli.offload.stopped.archive.configuration.changed = pemindahan ke cadangan berhenti: konfigurasi arsip berubah.

journal.cli.offload.stopped.archive.configuration.unavailable = pemindahan ke cadangan berhenti: konfigurasi arsip tidak dapat dibaca.

journal.cli.offload.stopped.archive.credentials.expired = pemindahan ke cadangan berhenti: kredensial arsip kedaluwarsa.

journal.cli.offload.stopped.archive.deadline.exceeded = pemindahan ke cadangan berhenti: batas waktu operasi arsip tercapai.

journal.cli.offload.stopped.archive.invalid.credential.expiry = pemindahan ke cadangan berhenti: tanggal kedaluwarsa kredensial arsip tidak valid.

journal.cli.offload.stopped.archive.invalid.selection = pemindahan ke cadangan berhenti: sumber arsip harus berupa pilihan jalur absolut yang tidak kosong.

journal.cli.offload.stopped.archive.journal.identity.changed = pemindahan ke cadangan berhenti: jurnal Anda tidak dapat dipastikan.

journal.cli.offload.stopped.archive.not.configured = pemindahan ke cadangan berhenti: pencadangan arsip tidak dikonfigurasi.

journal.cli.offload.stopped.archive.repository.identity.changed = pemindahan ke cadangan berhenti: cadangan tidak lagi cocok.

journal.cli.offload.stopped.archive.repository.identity.invalid = pemindahan ke cadangan berhenti: cadangan tidak dapat diidentifikasi.

journal.cli.offload.stopped.archive.snapshot.identity.invalid = pemindahan ke cadangan berhenti: arsip tidak mengembalikan ID snapshot lengkap.

journal.cli.offload.stopped.archive.source.unavailable = pemindahan ke cadangan berhenti: file arsip yang disiapkan tidak dapat dipastikan.

journal.cli.offload.stopped.archive.tool.unavailable = pemindahan ke cadangan berhenti: alat arsip tidak tersedia.

journal.cli.offload.stopped.archive.unresolved.activity = pemindahan ke cadangan berhenti: jurnal Anda masih memiliki pekerjaan pencadangan atau pemulihan yang belum terselesaikan.

journal.cli.offload.stopped.binding.invalid = pemindahan ke cadangan berhenti: tautan jurnal Anda ke cadangan terenkripsi ditolak.

journal.cli.offload.stopped.binding.superseded = pemindahan ke cadangan berhenti: salinan lain dari jurnal Anda mengambil alih cadangan terenkripsi.

journal.cli.offload.stopped.broker.error = pemindahan ke cadangan berhenti: layanan cadangan yang dijalankan { $company } tidak dapat menyelesaikan permintaan.

journal.cli.offload.stopped.broker.unreachable = pemindahan ke cadangan berhenti: layanan cadangan yang dijalankan { $company } tidak dapat dijangkau.

journal.cli.offload.stopped.creation = pemindahan ke cadangan berhenti: pembuatan usulan tidak selesai.

journal.cli.offload.stopped.inputs.io = pemindahan ke cadangan berhenti: ada file di jurnal Anda yang tidak dapat dibuka atau dibaca.

journal.cli.offload.stopped.inputs.space = pemindahan ke cadangan berhenti: ruang kosong di komputer ini tidak cukup ({ $available } tersedia, { $required } diperlukan).

journal.cli.offload.stopped.native.start = pemindahan ke cadangan berhenti: permintaan untuk memulai pengarsipan ditolak (status { $status }).

journal.cli.offload.stopped.plan.incomplete = pemindahan ke cadangan berhenti: penyiapan usulan tidak selesai.

journal.cli.offload.stopped.planning = pemindahan ke cadangan berhenti: pemindahan ke cadangan tidak dapat menyiapkan usulannya.

journal.cli.offload.stopped.readback = pemindahan ke cadangan berhenti: pembacaan kembali salinan dari cadangan Anda gagal.

journal.cli.offload.stopped.readback.credentials.unavailable = pemindahan ke cadangan berhenti: kredensial baca arsip tidak tersedia.

journal.cli.offload.stopped.readback.incomplete.discovery = pemindahan ke cadangan berhenti: penelusuran arsip tidak mencakup semua node.

journal.cli.offload.stopped.readback.invalid.selection = pemindahan ke cadangan berhenti: file arsip yang dipilih tidak valid.

journal.cli.offload.stopped.readback.native.failure = pemindahan ke cadangan berhenti: file yang diarsipkan tidak dapat disiapkan.

journal.cli.offload.stopped.readback.not.configured = pemindahan ke cadangan berhenti: pembacaan file yang diarsipkan tidak dikonfigurasi.

journal.cli.offload.stopped.readback.snapshot.node.unavailable = pemindahan ke cadangan berhenti: file yang diarsipkan tidak dapat dipastikan.

journal.cli.offload.stopped.readback.target.root.changed = pemindahan ke cadangan berhenti: file tidak dapat disiapkan di jurnal Anda.

journal.cli.offload.stopped.readback.tool.changed = pemindahan ke cadangan berhenti: alat arsip yang terinstal berubah; coba lagi.

journal.cli.offload.stopped.readback.tool.failed = pemindahan ke cadangan berhenti: perintah baca arsip gagal.

journal.cli.offload.stopped.readback.tool.unavailable = pemindahan ke cadangan berhenti: alat arsip yang terinstal tidak tersedia.

journal.cli.offload.stopped.readback.unsupported = pemindahan ke cadangan berhenti: pembacaan file yang diarsipkan tidak tersedia di platform ini.

journal.cli.offload.stopped.readback.unsupported.backend = pemindahan ke cadangan berhenti: tujuan cadangan ini tidak mendukung pembacaan file yang diarsipkan.

journal.cli.offload.stopped.readback.unsupported.tool.version = pemindahan ke cadangan berhenti: versi alat arsip yang terinstal tidak didukung.

journal.cli.offload.stopped.record = pemindahan ke cadangan berhenti: penyimpanan catatan pemindahan ke cadangan gagal.

journal.cli.offload.stopped.selection = pemindahan ke cadangan berhenti: rekaman yang dipilih tidak dapat dipastikan.

journal.cli.offload.stopped.temporary.copy = pemindahan ke cadangan berhenti: pembuatan salinan sementara gagal.

journal.cli.offload.stopped.unfinished.work = pemindahan ke cadangan berhenti: jurnal Anda masih memiliki pekerjaan yang belum terselesaikan.

journal.cli.retention.proposal.eligible = kelayakan kebijakan: Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = kelayakan kebijakan: KeptForever

journal.cli.retention.proposal.no.anchor = kelayakan kebijakan: AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = penghapusan gagal sebelum usulan dicatat

journal.cli.retention.proposal.young = kelayakan kebijakan: TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = jurnal Anda tidak dapat diperiksa, jadi penghapusan ini dihentikan

journal.cli.retention.recovery.activity.busy = jurnal Anda sedang sibuk dengan pekerjaan lain

journal.cli.retention.recovery.activity.hold = operasi jurnal lain perlu perhatian sebelum penghapusan ini dapat dilanjutkan

journal.cli.retention.recovery.activity.reserved = lokasi ini direservasi untuk operasi jurnal dan tidak dapat dihapus

journal.cli.retention.recovery.path.directory = ada folder di tempat yang seharusnya berisi rekaman

journal.cli.retention.recovery.path.invalid = lokasi tersebut tidak menunjuk ke file di dalam jurnal Anda

journal.cli.retention.recovery.path.outside = ini tidak berada di dalam jurnal Anda, jadi dibiarkan apa adanya

journal.cli.retention.recovery.path.permission = file tidak dapat dibaca atau dihapus, yang biasanya berarti masalah izin

journal.cli.retention.recovery.path.unavailable = file tidak dapat dihapus; jurnal dibiarkan tidak berubah

journal.cli.retention.recovery.record.prepare = catatan penghapusan ini tidak dapat disiapkan

journal.cli.retention.recovery.record.write = catatan penghapusan ini tidak dapat ditulis

journal.cli.retention.recovery.segment.busy = proses lain sedang memproses segmen ini

journal.cli.retention.recovery.segment.gone = segmen ini sudah dihapus

journal.cli.retention.recovery.segment.live.occupied = ada data baru yang ditulis di tempat segmen ini sebelumnya, jadi segmen ini disisihkan dan tidak ditimpa

journal.cli.retention.recovery.segment.missing = tidak ada segmen seperti itu di jurnal Anda

journal.cli.retention.recovery.segment.staged = segmen ini sedang dalam proses penghapusan dan disisihkan; segmen ini tidak tercantum bersama segmen Anda lainnya sampai selesai

journal.cli.retention.recovery.segment.unconfirmed = ini tidak dapat dipastikan sudah hilang, jadi tidak dilaporkan sebagai dihapus

journal.cli.retention.recovery.segment.unfinished = penghapusan segmen ini sebelumnya tidak selesai; perlu diperiksa sebelum dapat dicoba lagi

journal.cli.retention.removal.uncertain = penghapusan tidak dapat diselesaikan atau dipastikan. pemulihan diperlukan.

journal.cli.segment.argument.missing = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen berikut wajib diisi: { $input }

journal.cli.segment.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: kesalahan: argumen tidak dikenal: { $arguments }

journal.cli.segment.check.backward = rantai mundur

journal.cli.segment.check.chain.no.day = { $prev_segment_key } diatur tanpa { $prev_day_key }

journal.cli.segment.check.chain.no.successor = segmen berikutnya tidak ditemukan, bukan ujung aliran

journal.cli.segment.check.chain.previous = segmen sebelumnya ditemukan

journal.cli.segment.check.chain.start = tidak ada segmen sebelumnya

journal.cli.segment.check.chain.tail = ujung aliran

journal.cli.segment.check.content.empty = tidak ada { $audio_file }, { $screen_file }, atau { $browser_files }

journal.cli.segment.check.content.present = file konten ada

journal.cli.segment.check.directory.absent = direktori segmen tidak ada

journal.cli.segment.check.directory.exists = direktori ada

journal.cli.segment.check.directory.missing = direktori tidak ada

journal.cli.segment.check.forward = rantai maju

journal.cli.segment.check.index = keberadaan indeks

journal.cli.segment.check.index.absent = indeks jurnal tidak tersedia

journal.cli.segment.check.index.error = kesalahan indeks jurnal: { $error } (jalankan: { $index_command })

journal.cli.segment.check.index.missing = segmen tidak terindeks

journal.cli.segment.check.index.present = segmen terindeks

journal.cli.segment.check.marker.exists = { $stream_file } ada

journal.cli.segment.check.marker.invalid = { $stream_file } { $json_format } tidak valid

journal.cli.segment.check.marker.missing = { $stream_file } tidak ada

journal.cli.segment.check.marker.no.stream = { $stream_file } tidak memiliki kolom aliran

journal.cli.segment.check.marker.valid = { $stream_file } valid

journal.cli.segment.check.next = segmen berikutnya { $path }

journal.cli.segment.check.previous.missing = segmen sebelumnya { $path } tidak ada

journal.cli.segment.day.empty = Tidak ada segmen ditemukan untuk { $day }

journal.cli.segment.guard.activity = operasi jurnal lain perlu perhatian sebelum perubahan ini dapat dilanjutkan

journal.cli.segment.guard.binding = jurnal tidak dapat diperiksa, jadi perubahan ini ditahan

journal.cli.segment.guard.reserved = lokasi ini direservasi untuk operasi jurnal dan tidak dapat diubah

journal.cli.segment.help.inspect = usage: { $syntax }{ $break }{ $break }argumen posisional:{ $break }{ $option_3 }Jalur segmen: { $example_path } (mis.{ $break }{ $syntax_line_4 }{ $break }{ $break }opsi:{ $break }{ $option_7 }tampilkan pesan bantuan ini lalu keluar{ $break }{ $option_8 }Keluarkan sebagai { $json_format }

journal.cli.segment.help.list = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }argumen posisional:{ $break }{ $option_5 }Tanggal dalam format { $day_format }{ $break }{ $break }opsi:{ $break }{ $option_8 }tampilkan pesan bantuan ini lalu keluar{ $break }{ $option_9 }Filter ke aliran tertentu{ $break }{ $option_10 }Keluarkan sebagai { $json_format }

journal.cli.segment.help.move = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }argumen posisional:{ $break }{ $option_6 }Jalur segmen: { $example_path } (mis.{ $break }{ $syntax_line_7 }{ $break }{ $break }opsi:{ $break }{ $option_10 }tampilkan pesan bantuan ini lalu keluar{ $break }{ $option_11 }Tanggal tujuan ({ $day_format }){ $break }{ $option_12 }Waktu baru ({ $time_format }), mempertahankan durasi asli{ $break }{ $option_13 }Tampilkan rencana tanpa membuat perubahan{ $break }{ $option_14 }Tampilkan progres mendetail

journal.cli.segment.help.move.limits = rekaman yang file aslinya sudah dipindahkan ke cadangan Anda tidak dapat dipindahkan sampai file itu kembali: jalankan `{ $command }` dengan tanggalnya terlebih dahulu. glow tidak dapat dipindahkan ke tempat baru, hanya kembali ke tempat asalnya.

journal.cli.segment.help.top = usage: { $syntax }{ $break }{ $break }Periksa dan kelola segmen jurnal{ $break }{ $break }argumen posisional:{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }Daftar segmen untuk satu tanggal{ $break }{ $option_7 }Tampilkan metadata segmen{ $break }{ $option_8 }Verifikasi integritas segmen{ $break }{ $option_9 }Pindahkan segmen ke tanggal/waktu lain{ $break }{ $break }opsi:{ $break }{ $option_12 }tampilkan pesan bantuan ini lalu keluar{ $break }{ $option_13 }Aktifkan output mendetail{ $break }{ $option_14 }Aktifkan logging debug

journal.cli.segment.help.verify = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }argumen posisional:{ $break }{ $option_4 }Jalur segmen: { $example_path }{ $break }{ $break }opsi:{ $break }{ $option_7 }tampilkan pesan bantuan ini lalu keluar{ $break }{ $option_8 }Verifikasi semua segmen untuk satu tanggal{ $break }{ $option_9 }Keluarkan sebagai { $json_format }

journal.cli.segment.identity.default = daftar segmen ditolak: direktori aliran bernama "{ $default_stream }" tidak dapat ditulis sebagai identitas item: { $path }

journal.cli.segment.identity.duplicate = daftar segmen ditolak: beberapa segmen berbagi aliran { $stream } kunci { $key }

journal.cli.segment.identity.encoding = daftar segmen ditolak: jalur segmen tidak dapat direpresentasikan dalam { $encoding }: { $path }

journal.cli.segment.identity.refused = daftar segmen ditolak: { $detail }

journal.cli.segment.inspect.chain = Rantai:

journal.cli.segment.inspect.events = { $quantity ->
   *[other] Peristiwa: { $entries } entri
}

journal.cli.segment.inspect.events.tracts = { $quantity ->
   *[other] Peristiwa: { $entries } entri ({ $tracts })
}

journal.cli.segment.inspect.files = File ({ $count }):

journal.cli.segment.inspect.index.error = Indeks: kesalahan ({ $error }) - jalankan: { $index_command }

journal.cli.segment.inspect.index.missing = Indeks: tidak terindeks

journal.cli.segment.inspect.index.unavailable = Indeks: tidak tersedia

journal.cli.segment.inspect.indexed = { $quantity ->
   *[other] Indeks: terindeks ({ $chunks } potongan)
}

journal.cli.segment.inspect.next = berikutnya: { $next }

journal.cli.segment.inspect.next.none = berikutnya: (tidak ada)

journal.cli.segment.inspect.next.tail = berikutnya: (ujung)

journal.cli.segment.inspect.path = Segmen: { $path }

journal.cli.segment.inspect.prev = sebelumnya: { $previous }

journal.cli.segment.inspect.prev.missing = sebelumnya: { $path } [HILANG]

journal.cli.segment.inspect.prev.none = sebelumnya: (tidak ada)

journal.cli.segment.inspect.size = Ukuran: { $size }

journal.cli.segment.inspect.stream = Aliran:  { $stream }

journal.cli.segment.inspect.stream.seq = Aliran:  { $stream } (seq { $sequence })

journal.cli.segment.inspect.talents = Modul ({ $count }):

journal.cli.segment.inspect.time = Waktu:   { $range } ({ $seconds } dtk)

journal.cli.segment.list.heading.dur = DUR

journal.cli.segment.list.heading.files = FILE

journal.cli.segment.list.heading.segment = SEGMEN

journal.cli.segment.list.heading.size = UKURAN

journal.cli.segment.list.heading.stream = ALIRAN

journal.cli.segment.list.heading.talents = MODUL

journal.cli.segment.list.heading.time = WAKTU

journal.cli.segment.missing = Segmen tidak ditemukan: { $path }

journal.cli.segment.move.day.format = Format { $to_day_flag } tidak valid: { $to_day } (diharapkan { $date_format })

journal.cli.segment.move.directory.created = direktori dibuat: { $path }

journal.cli.segment.move.directory.exists = Tujuan { $destination } sudah ada; tidak ada perubahan yang dilakukan

journal.cli.segment.move.directory.failed = langkah 1 pemindahan direktori gagal: { $error }; sumber dan indeks tetap menjadi rujukan utama

journal.cli.segment.move.directory.moved = direktori dipindahkan: { $source } -> { $destination }

journal.cli.segment.move.dry = [simulasi] Tidak ada perubahan yang dilakukan

journal.cli.segment.move.events.none = tidak ada { $event_file } untuk ditulis ulang

journal.cli.segment.move.events.rewritten = { $quantity ->
   *[other] { $count } baris { $event_file } ditulis ulang (tanggal: { $source_day }->{ $destination_day }, segmen: { $source }->{ $destination })
}

journal.cli.segment.move.exists = Segmen { $segment } sudah ada di { $day }/{ $stream }. Gunakan { $to_time_flag } untuk menentukan waktu lain.

journal.cli.segment.move.fail.ambiguous = { $quantity ->
   *[other] langkah 3 patch penerus tidak konsisten setelah pemindahan: rantai ambigu: { $count } penerus dibiarkan tanpa patch
}

journal.cli.segment.move.fail.events = langkah 2 penulisan ulang peristiwa tidak konsisten setelah pemindahan: { $detail }

journal.cli.segment.move.fail.health.marker = langkah 6 pembaruan penanda kesehatan sistem tidak konsisten setelah pemindahan: { $detail }

journal.cli.segment.move.fail.search = langkah 5 pembaruan pencarian tidak konsisten setelah pemindahan: pembaruan pencarian tidak dapat dimasukkan ke antrean: { $error }

journal.cli.segment.move.fail.successor = langkah 3 patch penerus tidak konsisten setelah pemindahan: { $detail }

journal.cli.segment.move.fail.tail.locked = langkah 4 perbaikan ujung aliran tidak konsisten setelah pemindahan: tidak dapat mengunci catatan aliran

journal.cli.segment.move.fail.tail.malformed = langkah 4 perbaikan ujung aliran tidak konsisten setelah pemindahan: catatan aliran berformat salah

journal.cli.segment.move.fail.tail.no.record = langkah 4 perbaikan ujung aliran tidak konsisten setelah pemindahan: tidak ada catatan aliran; identitas tidak ditulis ulang

journal.cli.segment.move.fail.tail.write = langkah 4 perbaikan ujung aliran tidak konsisten setelah pemindahan: publikasi atomik gagal

journal.cli.segment.move.held.changed = rekaman lain masuk setelah rekaman ini saat pemindahan dimulai, atau rekaman berikutnya berpindah. tidak ada yang diubah. jalankan perintah yang sama lagi.

journal.cli.segment.move.held.destination = cadangan Anda masih menyimpan file asli yang dipindahkan ke cadangan dari rekaman di { $path }, jadi tidak ada yang dapat dipindahkan ke sana. tidak ada yang diubah. pilih tanggal atau waktu lain. jika Anda sedang mengembalikan rekaman ke sini, minta bantuan terlebih dahulu, dan biarkan cadangan Anda apa adanya sampai saat itu: jangan nonaktifkan pencadangan atau ubah tujuannya.

journal.cli.segment.move.held.source = beberapa file asli { $path } sudah dipindahkan ke cadangan Anda, dan memindahkan rekaman ini akan memutus hubungannya dengan file tersebut. tidak ada yang diubah. untuk mengambil kembali file asli dari tanggal itu, jalankan `{ $command } { $day }`, lalu pindahkan rekaman ini.

journal.cli.segment.move.held.unknown = sebagian catatan tentang isi cadangan Anda untuk { $day } hilang atau tidak dapat dibaca, jadi jurnal Anda tidak dapat menentukan apakah rekaman ini aman untuk dipindahkan. tidak ada yang diubah. minta bantuan untuk masalah ini, dan biarkan cadangan Anda apa adanya sampai saat itu: jangan nonaktifkan pencadangan atau ubah tujuannya.

journal.cli.segment.move.markers.touched = penanda kesehatan sistem diperbarui: { $days }

journal.cli.segment.move.no.duration = Kunci segmen sumber tidak memiliki durasi

journal.cli.segment.move.no.marker = Tidak ada { $stream_file } di segmen sumber

journal.cli.segment.move.no.slot = Tidak ada slot segmen yang tersedia di dekat { $destination_segment } pada { $to_day }

journal.cli.segment.move.plan = Pindah: { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
   *[other] penerus yang akan di-patch: (ambigu: { $count } penerus)
}

journal.cli.segment.move.plan.events = baris { $event_file }: { $count }

journal.cli.segment.move.plan.index = potongan indeks: { $chunks }

journal.cli.segment.move.plan.index.error = kesalahan baca indeks: { $error } (hapus+indeks ulang akan dicoba; jalankan: { $index_command })

journal.cli.segment.move.plan.markers = penanda kesehatan sistem: { $source_day }, { $destination_day }

journal.cli.segment.move.plan.successor = penerus yang akan di-patch: { $path }

journal.cli.segment.move.plan.tail = penerus yang akan di-patch: (tidak ada - ujung aliran)

journal.cli.segment.move.running = Menjalankan pemindahan...

journal.cli.segment.move.same = Sumber dan tujuan sama

journal.cli.segment.move.search.queued = pembaruan pencarian dalam antrean

journal.cli.segment.move.stream.mismatch = Aliran tidak cocok: jalur menunjukkan '{ $path_stream }' tetapi { $stream_file } menunjukkan '{ $marker_stream }'

journal.cli.segment.move.stream.rebuilt = status aliran dibangun ulang: { $stream }

journal.cli.segment.move.successor.none = tidak ada penerus untuk di-patch (ujung aliran)

journal.cli.segment.move.successor.patched = penerus { $path } di-patch

journal.cli.segment.move.talents = { $command } akan menjalankan ulang modul pemrosesan harian pada tanggal yang terdampak

journal.cli.segment.move.time.format = Format { $to_time_flag } tidak valid: { $time } (diharapkan { $time_format })

journal.cli.segment.path.syntax = Jalur segmen harus berupa { $path_form } (mis. { $example })

journal.cli.segment.relocation.deleted = segmen dihapus oleh pemiliknya

journal.cli.segment.relocation.glow = ini adalah glow, dan glow tidak dapat dipindahkan ke tempat baru, hanya kembali ke tempat asalnya. tidak ada yang diubah.

journal.cli.segment.relocation.location = lokasi segmen tidak cocok dengan pemindahan yang direncanakan

journal.cli.segment.relocation.marker = tidak dapat membaca penanda

journal.cli.segment.relocation.successor = rekaman berikutnya tidak lagi mengikuti rekaman ini, jadi rekaman berikutnya dibiarkan apa adanya

journal.cli.segment.status.pass = LOLOS

journal.cli.segment.verify.day.result = { $quantity ->
   *[other] Ringkasan: { $passed }/{ $total } pemeriksaan lolos
}

journal.cli.segment.verify.input = { $verb } memerlukan jalur segmen atau { $day_flag }

journal.cli.segment.verify.result = { $quantity ->
   *[other] { $passed }/{ $total } pemeriksaan lolos
}

journal.cli.sol.call.activities.day.invalid = Kesalahan: tanggal '{ $value }' tidak valid

journal.cli.sol.call.activities.day.missing = Kesalahan: tanggal wajib diisi (berikan sebagai argumen atau atur { $literal_1 }).

journal.cli.sol.call.activities.empty = Tidak ada aktivitas ditemukan.

journal.cli.sol.call.activities.exists = Kesalahan: aktivitas sudah ada: { $detail }

journal.cli.sol.call.activities.facet.missing = Kesalahan: faset wajib diisi (berikan sebagai argumen atau atur { $literal_1 }).

journal.cli.sol.call.activities.facet.unknown = Kesalahan: aktivitas tidak dikenal untuk faset '{ $facet }': { $activity_type }

journal.cli.sol.call.activities.kind.option = Kesalahan: { $literal_1 } wajib diisi.

journal.cli.sol.call.activities.kind.required = Kesalahan: aktivitas wajib diisi.

journal.cli.sol.call.activities.participation.array = Kesalahan: { $literal_1 } harus berupa array

journal.cli.sol.call.activities.participation.confidence = Kesalahan: { $literal_1 }[{ $index }] '{ $literal_2 }' harus berupa angka

journal.cli.sol.call.activities.participation.context = Kesalahan: { $literal_1 }[{ $index }] '{ $literal_2 }' harus berupa string

journal.cli.sol.call.activities.participation.name = Kesalahan: { $literal_1 }[{ $index }] memerlukan string '{ $literal_2 }' yang tidak kosong

journal.cli.sol.call.activities.participation.object = Kesalahan: { $literal_1 }[{ $index }] harus berupa objek

journal.cli.sol.call.activities.participation.role = Kesalahan: { $literal_1 }[{ $index }] memiliki peran '{ $role }' yang tidak valid (harus salah satu dari ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }'])

journal.cli.sol.call.activities.participation.source = Kesalahan: { $literal_1 }[{ $index }] memiliki sumber '{ $source }' yang tidak valid (harus salah satu dari ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }', '{ $literal_6 }'])

journal.cli.sol.call.activities.patch.disallowed = Kesalahan: kolom pembaruan tidak diizinkan: { $fields }

journal.cli.sol.call.activities.patch.empty = Kesalahan: muatan pembaruan harus mencakup setidaknya satu kolom yang dapat diubah.

journal.cli.sol.call.activities.range.options = Kesalahan: { $literal_1 } tidak kompatibel dengan { $literal_2 }/{ $literal_3 }.

journal.cli.sol.call.activities.range.reversed = Kesalahan: { $literal_1 } ({ $end_day }) tidak boleh sebelum { $literal_2 } ({ $start_day })

journal.cli.sol.call.activities.segment.invalid = Kesalahan: { $literal_1 } '{ $segment }' tidak valid (diharapkan { $literal_2 })

journal.cli.sol.call.activities.source.create = Kesalahan: { $literal_1 } harus '{ $literal_2 }'.

journal.cli.sol.call.activities.source.list = Kesalahan: { $literal_1 } harus '{ $literal_2 }' atau '{ $literal_3 }'.

journal.cli.sol.call.activities.span.absent = aktivitas tidak ditemukan: { $span_id }

journal.cli.sol.call.activities.span.missing = Kesalahan: argumen '{ $literal_1 }' tidak ada.

journal.cli.sol.call.activities.stdin.json = Kesalahan: { $literal_1 } tidak valid pada stdin: { $error }

journal.cli.sol.call.activities.stdin.object = Kesalahan: diharapkan objek { $literal_1 } pada stdin.

journal.cli.sol.call.activities.title.option = Kesalahan: { $literal_1 } wajib diisi.

journal.cli.sol.call.activities.title.required = Kesalahan: judul wajib diisi.

journal.cli.sol.call.body.coverage = cakupan: { $start } sampai { $end }

journal.cli.sol.call.body.day = tanggal: { $day }

journal.cli.sol.call.body.days = jumlah hari: { $days }

journal.cli.sol.call.body.entries = entri: { $count }

journal.cli.sol.call.body.imports = impor: { $imported }

journal.cli.sol.call.body.range = rentang: { $start } sampai { $end }

journal.cli.sol.call.body.sources = sumber: { $sources }

journal.cli.sol.call.body.unreadable = respons dari aplikasi data tubuh tidak dapat dibaca.

journal.cli.sol.call.facets.accepted = Kandidat faset '{ $name_key }' diterima sebagai '{ $facet }'.

journal.cli.sol.call.facets.action = hasil { $action } untuk '{ $name_key }': { $result }

journal.cli.sol.call.facets.already.accepted = Kandidat faset '{ $name_key }' sudah diterima.

journal.cli.sol.call.facets.already.dismissed = Kandidat faset '{ $name_key }' sudah diabaikan.

journal.cli.sol.call.facets.candidate = { $name }  [{ $status }]  count={ $count }  last={ $day }

journal.cli.sol.call.facets.dismissed = Kandidat faset '{ $name_key }' diabaikan.

journal.cli.sol.call.facets.empty = Tidak ada kandidat faset ditemukan.

journal.cli.sol.call.thinking.attestation.expires = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.observed = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.reason = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.state = { $field_key }: { $value }

journal.cli.sol.call.thinking.continuing = operasi berlanjut di sisi server; { $literal_1 } menampilkan progresnya.

journal.cli.sol.call.thinking.enabled = { $field_key }: { $value }

journal.cli.sol.call.thinking.ended = operasi berakhir tanpa mengaktifkan pemrosesan rahasia; periksa { $literal_1 }.

journal.cli.sol.call.thinking.key.set = kunci sudah diatur

journal.cli.sol.call.thinking.lane = opsi aktif: { $lane }

journal.cli.sol.call.thinking.next = berikutnya: { $literal_1 }

journal.cli.sol.call.thinking.not.ready = belum siap

journal.cli.sol.call.thinking.operation = operasi: { $operation_phase }

journal.cli.sol.call.thinking.portal = lanjutkan di browser { $arrow } { $url }

journal.cli.sol.call.thinking.provenance = { $field_key }: { $value }

journal.cli.sol.call.thinking.ready = siap

journal.cli.sol.call.thinking.subscribe = { $field_key }: { $url }

journal.cli.sol.call.transcripts.actionable = { $marker } dapat ditindaklanjuti: { $literal_1 }

journal.cli.sol.call.transcripts.day.totals = { $day }  transcripts:{ $n_transcripts } percepts:{ $n_percepts }

journal.cli.sol.call.transcripts.full.raw = Kesalahan: Tidak dapat menggunakan { $literal_1 } dan { $literal_2 } secara bersamaan.

journal.cli.sol.call.transcripts.heading.percepts = Persepsi layar:

journal.cli.sol.call.transcripts.heading.transcripts = Transkrip:

journal.cli.sol.call.transcripts.length.integer = Kesalahan: opsi { $literal_1 } memerlukan bilangan bulat.

journal.cli.sol.call.transcripts.max.integer = Kesalahan: opsi { $literal_1 } memerlukan bilangan bulat.

journal.cli.sol.call.transcripts.month.empty = Tidak ada data untuk { $month }.

journal.cli.sol.call.transcripts.none = (tidak ada)

journal.cli.sol.call.transcripts.pending = { $count ->
   *[other] { $indent }{ $start } - { $end } ({ $display_count } segmen menunggu pada { $starts })
}

journal.cli.sol.call.transcripts.range.flags = Kesalahan: Tidak dapat menggabungkan { $literal_1 }, { $literal_2 }, dan { $literal_3 }/{ $literal_4 }.

journal.cli.sol.call.transcripts.segments.empty = Tidak ada segmen.

journal.cli.sol.call.transcripts.source.flags = Kesalahan: Tidak dapat menggabungkan { $literal_1 }/{ $literal_2 } dengan flag sumber individual.

journal.cli.sol.call.transcripts.speakers.heading = Pembicara untuk { $day }/{ $stream }/{ $segment }:

journal.cli.sol.call.transcripts.start.invalid = Kesalahan: waktu mulai harus berupa { $literal_1 }.

journal.cli.sol.call.transcripts.tag.owner = { $marker } tidak dapat ditindaklanjuti: { $literal_1 }

journal.cli.sol.call.transcripts.total.days = { $count ->
   *[other] Total: { $display_count } hari berisi data
}

journal.cli.sol.call.transcripts.truncated = [dipotong: total { $total } byte, { $literal_1 } { $maximum }]

journal.cli.sol.call.transcripts.unknown.voice = suara tidak dikenal

journal.cli.sol.call.typer.error = Kesalahan

journal.cli.sol.call.typer.missing.argument = Argumen '{ $name }' tidak ada.

journal.cli.sol.call.typer.missing.option = Opsi '{ $option }' tidak ada.

journal.cli.sol.call.typer.try = Coba '{ $command } { $literal_1 }' untuk bantuan.

journal.cli.sol.dispatch.unsupported.command = perintah tidak didukung.

journal.cli.sol.entities.accept.merge.candidate.accept.result.for = hasil penerimaan untuk { $source_slug } -> { $target_slug }: { $status }

journal.cli.sol.entities.accept.merge.candidate.accepted.merge.candidate = Kandidat penggabungan diterima: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.candidate.already.accepted = Kandidat penggabungan sudah diterima: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.is.permanent = Penggabungan { $merge_id } bersifat permanen.

journal.cli.sol.entities.aka.added.alias.to = Alias '{ $aka_value }' ditambahkan ke '{ $resolved_name }'.

journal.cli.sol.entities.aka.alias.already.exists.for = Alias '{ $aka_value }' sudah ada untuk '{ $resolved_name }'.

journal.cli.sol.entities.aka.alias.is.the.first.word = Alias '{ $aka_value }' adalah kata pertama dari '{ $resolved_name }' (dilewati).

journal.cli.sol.entities.ambiguities.error.status.must.be.open = Kesalahan: { $option_status } harus berupa open atau resolved.

journal.cli.sol.entities.ambiguities.from = { $spacing_2 }dari: { $sources }

journal.cli.sol.entities.ambiguities.no.entity.ambiguities.found = Tidak ada ambiguitas entitas ditemukan.

journal.cli.sol.entities.ambiguities.scope.tier = { $ambiguity_id }{ $spacing_2 }{ $name }{ $spacing_2 }[{ $status }]{ $spacing_2 }scope={ $scope }{ $spacing_2 }tier={ $tier }

journal.cli.sol.entities.ambiguities.score = { $spacing_2 }- { $candidate } score={ $score }

journal.cli.sol.entities.attach.entity.already.attached = Entitas '{ $entity }' sudah dikaitkan.

journal.cli.sol.entities.attach.entity.attached = Entitas '{ $entity }' dikaitkan.

journal.cli.sol.entities.busy = entitas itu tidak dapat diperbarui saat ini karena sedang sibuk. coba lagi sebentar lagi.

journal.cli.sol.entities.delete.approval = Menghapus akan memindahkan entitas dan kaitan fasetnya ke tong sampah; { $option_erase } akan menghapusnya permanen. Setelah pemilik menyetujui, jalankan lagi dengan { $option_yes }.

journal.cli.sol.entities.delete.entity.erased = '{ $entity_id }' dihapus permanen.

journal.cli.sol.entities.delete.entity.error.wasn.t.deleted = Kesalahan: '{ $entity_id }' tidak dihapus: { $reason }.

journal.cli.sol.entities.delete.failed.without.reason.error.wasn.t.deleted.it = Kesalahan: '{ $entity_id }' tidak dihapus.

journal.cli.sol.entities.detect.entity.detected.for = Entitas '{ $entity_name }' terdeteksi untuk { $day }.

journal.cli.sol.entities.dismiss.merge.candidate.dismiss.result.for = hasil pengabaian untuk { $source_slug } -> { $target_slug }: { $status }

journal.cli.sol.entities.dismiss.merge.candidate.dismissed.merge.candidate = Kandidat penggabungan diabaikan: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.dismiss.merge.candidate.merge.candidate.already.dismissed = Kandidat penggabungan sudah diabaikan: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found = Kesalahan: Entitas '{ $query }' tidak ditemukan.

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found.did = Kesalahan: Entitas '{ $query }' tidak ditemukan. Apakah maksud Anda: { $labels }

journal.cli.sol.entities.edge.resolution.without.query.empty.error.entity.entity.not.found = Kesalahan: Entitas 'entity' tidak ditemukan.

journal.cli.sol.entities.edge.resolution.without.query.suggestions.error.entity.entity.not.found = Kesalahan: Entitas 'entity' tidak ditemukan. Apakah maksud Anda: { $labels }

journal.cli.sol.entities.edges.unavailable = Keterkaitan tidak tersedia saat ini.

journal.cli.sol.entities.entity.error.error.entity.is.hidden = Kesalahan: Entitas '{ $name }' tersembunyi.

journal.cli.sol.entities.entity.error.error.entity.not.found = Kesalahan: Entitas '{ $name }' tidak ditemukan.

journal.cli.sol.entities.entity.error.error.invalid.entity.type = Kesalahan: Jenis entitas '{ $entity_type }' tidak valid.

journal.cli.sol.entities.entity.versions.merge = { $spacing_2 }merge={ $merge_id } ({ $description })

journal.cli.sol.entities.entity.versions.no.identity.history.for = Tidak ada riwayat identitas untuk { $entity }.

journal.cli.sol.entities.entity.versions.unknown.no.identity.history.for.entity = Tidak ada riwayat identitas untuk entitas.

journal.cli.sol.entities.error.without.name.hidden.error.entity.entity.is.hidden = Kesalahan: Entitas 'entity' tersembunyi.

journal.cli.sol.entities.evidence.default.day.unknown.day = hari-tidak-diketahui

journal.cli.sol.entities.evidence.kind.missing.unknown = tidak diketahui

journal.cli.sol.entities.history.all.evidence.rows.for = { $quantity ->
   *[other] { $total } baris bukti untuk { $entity_id } <-> { $peer }:
}

journal.cli.sol.entities.history.no.recorded.connection.history.between = Tidak ada riwayat keterkaitan yang tercatat antara { $entity_id } dan { $peer }.

journal.cli.sol.entities.history.no.visible.rows = { $quantity ->
   *[other] { $total } baris bukti untuk { $entity_id } <-> { $peer } (menampilkan 0):
}

journal.cli.sol.entities.history.range.evidence.rows.for.showing = { $quantity ->
   *[other] { $total } baris bukti untuk { $entity_id } <-> { $peer } (menampilkan { $first }-{ $last }):
}

journal.cli.sol.entities.list.attached.attached.entities = { $quantity ->
   *[other] { $count } entitas terkait:
}

journal.cli.sol.entities.list.detected.detected.for.entities = { $quantity ->
   *[other] { $count } entitas terdeteksi untuk { $day }:
}

journal.cli.sol.entities.list.hidden.hidden = { $spacing_2 }- { $name } tersembunyi ({ $entity_type }): { $description }

journal.cli.sol.entities.list.no.entities.found = Tidak ada entitas ditemukan.

journal.cli.sol.entities.list.visible.row = { $spacing_2 }- { $name } ({ $entity_type }): { $description }

journal.cli.sol.entities.merge.approval = Penggabungan tidak dapat diurungkan. Pratinjau tanpa { $option_commit }, lalu, setelah pemilik menyetujui, jalankan lagi dengan { $option_commit } { $option_yes }.

journal.cli.sol.entities.merge.candidates.facet.detections.needs.last = { $source } -> { $target }{ $spacing_2 }[{ $status }]{ $spacing_2 }facet={ $facet }{ $spacing_2 }detections={ $detections }{ $spacing_2 }needs={ $needs }{ $spacing_2 }last={ $last }

journal.cli.sol.entities.merge.candidates.no.merge.candidates.found = Tidak ada kandidat penggabungan ditemukan.

journal.cli.sol.entities.merge.failure.default.error.operation.failed = Kesalahan: operasi gagal

journal.cli.sol.entities.merge.preview.aliases.added = { $spacing_2 }alias ditambahkan: { $aliases }

journal.cli.sol.entities.merge.preview.emails.added = { $spacing_2 }email ditambahkan: { $emails }

journal.cli.sol.entities.merge.preview.facet.links.moved.merged = { $spacing_2 }kaitan faset: { $moved } dipindahkan, { $merged } digabungkan

journal.cli.sol.entities.merge.preview.merge.preview = Pratinjau penggabungan:

journal.cli.sol.entities.merge.preview.observations.moved = { $spacing_2 }observasi dipindahkan: { $observations }

journal.cli.sol.entities.merge.preview.segment.update.errors = { $spacing_2 }kesalahan pembaruan segmen: { $errors }

journal.cli.sol.entities.merge.preview.speaker.labels.updated.labels.corrections = { $quantity ->
   *[other] { $corrections_quantity ->
       *[other] { $spacing_2 }label pembicara diperbarui: { $labels } label, { $corrections } koreksi
    }
}

journal.cli.sol.entities.merge.preview.this.preview.covers.alias.and = { $spacing_2 }Pratinjau ini mencakup penambahan alias dan email; penggabungan juga dapat mengubah kaitan faset, catatan, label pembicara, dan sampel suara.

journal.cli.sol.entities.merge.preview.voice.samples.moved.added.total = { $spacing_2 }sampel suara dipindahkan: { $added } ditambahkan, total { $total }

journal.cli.sol.entities.move.entity.error.facet.from.does.not = Kesalahan: Faset '{ $from_facet }' ({ $option_from }) tidak ada.

journal.cli.sol.entities.move.entity.error.facet.to.does.not = Kesalahan: Faset '{ $to_facet }' ({ $option_to }) tidak ada.

journal.cli.sol.entities.move.entity.moved.entity.from.to = Entitas '{ $entity_name }' dipindahkan dari '{ $from_facet }' ke '{ $to_facet }'.

journal.cli.sol.entities.neighbor.count = count={ $count }

journal.cli.sol.entities.neighbor.kinds = kinds={ $kinds }

journal.cli.sol.entities.neighbor.score = score={ $score }

journal.cli.sol.entities.network.all.recorded.connections.for = { $quantity ->
   *[other] { $total } keterkaitan tercatat untuk { $entity_id }:
}

journal.cli.sol.entities.network.directed.both.directed.out.in = directed=out:{ $out_count }, in:{ $in_count }

journal.cli.sol.entities.network.directed.in.directed.in = directed=in:{ $in_count }

journal.cli.sol.entities.network.directed.out.directed.out = directed=out:{ $out_count }

journal.cli.sol.entities.network.limited.recorded.connections.for.showing = { $quantity ->
   *[other] { $total } keterkaitan tercatat untuk { $entity_id } (menampilkan { $shown }):
}

journal.cli.sol.entities.network.no.recorded.connections.for = Tidak ada keterkaitan tercatat untuk { $entity_id }.

journal.cli.sol.entities.network.seen.range.seen = seen={ $first }..{ $last }

journal.cli.sol.entities.network.seen.seen = seen={ $day }

journal.cli.sol.entities.observation.error.couldn.t.read.the.moments = tidak dapat membaca momen yang disimpan untuk '{ $name }': baris { $line_str } dalam file itu tidak valid. tidak ada yang diubah.

journal.cli.sol.entities.observations.newest.moments.for.in.newest.first = { $quantity ->
   *[other] { $total } momen untuk '{ $name }' di '{ $facet }', terbaru lebih dulu:
}

journal.cli.sol.entities.observations.nothing.with.yet = belum ada apa-apa dengan { $resolved_name }.

journal.cli.sol.entities.observations.oldest.moments.for.in.oldest.first = { $quantity ->
   *[other] { $total } momen untuk '{ $name }' di '{ $facet }', terlama lebih dulu:
}

journal.cli.sol.entities.observations.partial.most.recent.showing.the.most.recent.of = menampilkan { $shown } momen terbaru dari { $total } untuk '{ $name }'. tambahkan { $option_all } untuk melihat semuanya.

journal.cli.sol.entities.observations.partial.oldest.showing.the.oldest.of.moments = menampilkan { $shown } momen terlama dari { $total } untuk '{ $name }'. tambahkan { $option_all } untuk melihat semuanya.

journal.cli.sol.entities.observe.added.added.moments.for.in = { $quantity ->
   *[other] ditambahkan. { $count } momen untuk '{ $name }' di '{ $facet }'.
}

journal.cli.sol.entities.observe.your.journal.already.holds.that = jurnal Anda sudah menyimpan momen itu untuk '{ $resolved_name }'. tidak ada yang ditambahkan.

journal.cli.sol.entities.overview.all.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
       *[other] Ikhtisar jaringan: { $edges } sisi di antara { $entities } entitas:
    }
}

journal.cli.sol.entities.overview.kinds = Jenis: { $kinds }

journal.cli.sol.entities.overview.limited.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
       *[other] Ikhtisar jaringan: { $edges } sisi di antara { $entities } entitas (menampilkan { $shown }):
    }
}

journal.cli.sol.entities.overview.no.recorded.connections.in.the = Tidak ada keterkaitan tercatat di indeks sisi.

journal.cli.sol.entities.overview.type = type={ $entity_type }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.recorded = kandidat penggabungan dicatat: { $source } -> { $target }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.updated.status = kandidat penggabungan diperbarui: { $source } -> { $target } (status: { $status })

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.member = Kesalahan: opsi wajib { $option_member_id } tidak ada

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.revision = Kesalahan: opsi wajib { $option_revision } tidak ada

journal.cli.sol.entities.resolve.ambiguity.group.refusing.to.resolve.this.ambiguity = Menolak menyelesaikan kelompok ambiguitas ini tanpa { $option_yes }.

journal.cli.sol.entities.resolve.ambiguity.group.resolved.ambiguities.to = { $quantity ->
   *[other] { $count } ambiguitas diselesaikan sebagai { $entity_id }.
}

journal.cli.sol.entities.resolve.ambiguity.refusing.to.resolve.this.ambiguity = Menolak menyelesaikan ambiguitas ini tanpa { $option_yes }.

journal.cli.sol.entities.resolve.ambiguity.resolved.to.at = { $ambiguity_id } diselesaikan sebagai { $entity_id } pada { $resolved_at }.

journal.cli.sol.entities.resolve.day.error.day.is.required.pass = Kesalahan: tanggal wajib diisi (berikan sebagai argumen atau atur { $literal_sol_day }).

journal.cli.sol.entities.resolve.error.error.entity.is.hidden = Kesalahan: Entitas '{ $blocked_name }' tersembunyi.

journal.cli.sol.entities.resolve.error.error.entity.not.found.did = Kesalahan: Entitas '{ $entity }' tidak ditemukan. Apakah maksud Anda: { $names }

journal.cli.sol.entities.resolve.error.error.entity.not.found.in = Kesalahan: Entitas '{ $entity }' tidak ditemukan di faset '{ $facet }'.

journal.cli.sol.entities.resolve.facet.error.facet.is.required.pass = Kesalahan: faset wajib diisi (berikan sebagai argumen atau atur { $literal_sol_facet }).

journal.cli.sol.entities.restore.review.error.missing.required.option.ambiguity = Kesalahan: opsi wajib { $option_ambiguity_id } tidak ada

journal.cli.sol.entities.restore.review.error.missing.required.option.facet = Kesalahan: opsi wajib { $option_facet } tidak ada

journal.cli.sol.entities.restore.review.error.missing.required.option.source = Kesalahan: opsi wajib { $option_source_slug } tidak ada

journal.cli.sol.entities.restore.review.error.missing.required.option.target = Kesalahan: opsi wajib { $option_target_slug } tidak ada

journal.cli.sol.entities.restore.review.error.target.must.be.ambiguity = Kesalahan: { $literal_target } harus berupa ambiguity atau merge_candidate

journal.cli.sol.entities.restore.review.refusing.to.restore.review.item = Menolak memulihkan item tinjauan tanpa { $option_yes }.

journal.cli.sol.entities.restore.review.restored.review.item = Item tinjauan { $target } dipulihkan.

journal.cli.sol.entities.restore.version.refusing.to.restore.this.identity = Menolak memulihkan versi identitas ini tanpa { $option_yes }.

journal.cli.sol.entities.restore.version.restored.from.new.history.version = { $entity_id } dipulihkan dari { $version_id }; versi riwayat baru { $version }.

journal.cli.sol.entities.review.review.items.ambiguity.card.s = { $quantity ->
   *[other] { $ambiguities_quantity ->
       *[other] { $candidates_quantity ->
           *[other] Item tinjauan: { $cards } kartu ambiguitas, { $ambiguities } ambiguitas disisihkan, { $candidates } kandidat penggabungan disisihkan.
        }
    }
}

journal.cli.sol.entities.search.activity.unreadable = Aktivitas entitas yang terdeteksi tidak dapat dibaca. Jalankan `{ $command }`, perbaiki catatan yang dilaporkan, lalu coba lagi.

journal.cli.sol.entities.search.entities = { $quantity ->
   *[other] { $count } entitas:
}

journal.cli.sol.entities.search.facets = { $spacing_4 }faset: { $facets }

journal.cli.sol.entities.search.index.busy = Pencarian entitas tidak tersedia selama pengindeksan berlangsung. Coba lagi setelah proses selesai.

journal.cli.sol.entities.search.index.stale = Indeks pencarian entitas sudah usang. Jalankan `{ $command }` lalu coba lagi.

journal.cli.sol.entities.search.index.unavailable = Indeks pencarian entitas tidak tersedia. Jalankan `{ $command }` lalu coba lagi.

journal.cli.sol.entities.sweep.review.completed.entity.review.sweep = Penyisiran tinjauan entitas selesai.

journal.cli.sol.entities.sweep.review.refusing.to.run.review.sweep = Menolak menjalankan penyisiran tinjauan tanpa { $option_yes }.

journal.cli.sol.entities.update.entity.updated = Entitas '{ $resolved_name }' diperbarui.

journal.cli.sol.entities.update.entity.updated.for = Entitas '{ $entity }' diperbarui untuk { $day }.

journal.cli.sol.health.activities.count = { $space_2 }{ $activities_count }: { $value }

journal.cli.sol.health.activities.user.edited = { $space_2 }{ $activities_user_edited }: { $value }

journal.cli.sol.health.activities.with.participation = { $space_2 }{ $activities_with_participation }: { $value }

journal.cli.sol.health.activities.with.story = { $space_2 }{ $activities_with_story }: { $value }

journal.cli.sol.health.argument.unexpected = Kesalahan: argumen { $token } tidak terduga.

journal.cli.sol.health.backlog.days = { $days_quantity ->
   *[other] { $space_3 }pada { $days } hari
}

journal.cli.sol.health.backlog.days.incomplete = { $days_quantity ->
   *[other] { $space_3 }pada { $days } hari (status belum lengkap)
}

journal.cli.sol.health.backlog.media.days = { $media_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }{ $media } segmen menunggu pemrosesan media pada { $days } hari
    }
}

journal.cli.sol.health.backlog.media.days.incomplete = { $media_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }setidaknya { $media } segmen menunggu pemrosesan media pada { $days } hari (status belum lengkap)
    }
}

journal.cli.sol.health.backlog.thinking.days = { $thinking_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }{ $thinking } segmen menunggu pemikiran pada { $days } hari
    }
}

journal.cli.sol.health.backlog.thinking.days.incomplete = { $thinking_quantity ->
   *[other] { $days_quantity ->
       *[other] { $space_2 }setidaknya { $thinking } segmen menunggu pemikiran pada { $days } hari (status belum lengkap)
    }
}

journal.cli.sol.health.backlog.thinking.media.days = { $thinking_quantity ->
   *[other] { $media_quantity ->
       *[other] { $days_quantity ->
           *[other] { $space_2 }{ $thinking } segmen menunggu pemikiran, { $media } segmen menunggu pemrosesan media pada { $days } hari
        }
    }
}

journal.cli.sol.health.backlog.thinking.media.days.incomplete = { $thinking_quantity ->
   *[other] { $media_quantity ->
       *[other] { $days_quantity ->
           *[other] { $space_2 }setidaknya { $thinking } segmen menunggu pemikiran, setidaknya { $media } segmen menunggu pemrosesan media pada { $days } hari (status belum lengkap)
        }
    }
}

journal.cli.sol.health.backlog.unavailable = { $space_2 }Status analisis segmen tidak tersedia

journal.cli.sol.health.consumer = Sinyal Komponen Pemakai Data

journal.cli.sol.health.coverage.ratio = { $space_2 }{ $coverage_ratio }: { $value }

journal.cli.sol.health.facets.silent.past.day = { $space_2 }{ $facets_silent_24h }: { $value }

journal.cli.sol.health.facets.with.recent.capture = { $space_2 }{ $facets_with_recent_capture }: { $value }

journal.cli.sol.health.hours.total = { $space_2 }{ $hours_total }: { $value }

journal.cli.sol.health.hours.with.capture = { $space_2 }{ $hours_with_capture }: { $value }

journal.cli.sol.health.index = { $space_2 }search_index: { $state } (usang { $stale }, belum terindeks { $missing }, entri tanpa file { $orphaned }, gagal { $failed })

journal.cli.sol.health.index.activity.at = { $space_2 }{ $index_activity_at }: { $value }

journal.cli.sol.health.intake = Penerimaan

journal.cli.sol.health.last.segment.at = { $space_2 }{ $last_segment_at }: { $value }

journal.cli.sol.health.none = { $space_2 }tidak ada

journal.cli.sol.health.notes = Catatan

journal.cli.sol.health.profile.entities.total = { $space_2 }{ $profile_entities_total }: { $value }

journal.cli.sol.health.range = Rentang: { $start } -> { $end }

journal.cli.sol.health.silent = Detail Faset Senyap

journal.cli.sol.health.synthesis = Sintesis

journal.cli.sol.health.talent.degraded.outputs.past.day = { $space_2 }{ $talent_degraded_outputs_24h }: { $value }

journal.cli.sol.health.talent.run.failures.past.day = { $space_2 }{ $talent_run_failures_24h }: { $value }

journal.cli.sol.help.apps = Aplikasi ({ $invocation }):

journal.cli.sol.help.authority = Otoritas: { $path }

journal.cli.sol.help.command.activities.create = Buat item aktivitas sintetis baru dari flag { $argv } atau { $json } pada { $stdin }.

journal.cli.sol.help.command.activities.get = Ambil satu item aktivitas berdasarkan ID.

journal.cli.sol.help.command.activities.list = Daftar item aktivitas untuk satu tanggal atau rentang tanggal inklusif.

journal.cli.sol.help.command.activities.mute = Sembunyikan item aktivitas tanpa menghapusnya.

journal.cli.sol.help.command.activities.unmute = Pulihkan item aktivitas yang sebelumnya tersembunyi.

journal.cli.sol.help.command.activities.update = Terapkan patch flag { $argv } atau { $json } { $stdin } ke satu item aktivitas.

journal.cli.sol.help.command.awareness.imports = Baca atau perbarui status pelacakan impor.

journal.cli.sol.help.command.awareness.log = Tambahkan entri ke log kesadaran konteks harian.

journal.cli.sol.help.command.awareness.log.read = Baca entri dari log kesadaran konteks harian.

journal.cli.sol.help.command.awareness.status = Tampilkan status kesadaran konteks saat ini.

journal.cli.sol.help.command.body.day = Tampilkan data tubuh yang diimpor untuk satu hari.

journal.cli.sol.help.command.body.status = Tampilkan status data tubuh yang diimpor.

journal.cli.sol.help.command.body.window = Tampilkan data tubuh terkait yang diimpor untuk suatu rentang waktu.

journal.cli.sol.help.command.entities.accept.merge.candidate = Pratinjau atau terima satu kandidat penggabungan entitas yang tercatat.

journal.cli.sol.help.command.entities.aka = Tambahkan alias ke entitas terkait.

journal.cli.sol.help.command.entities.ambiguities = Daftar ambiguitas resolusi entitas yang dapat ditinjau.

journal.cli.sol.help.command.entities.attach = Kaitkan entitas secara permanen ke faset.

journal.cli.sol.help.command.entities.delete = Pindahkan entitas dan kaitan fasetnya ke tong sampah; { $erase_flag } menghapusnya permanen seketika. Dengan { $erase_flag }, { $from_backups_flag } juga menghapusnya dari cadangan Anda dan { $not_from_backups_flag } membiarkannya di sana. Tanpa keduanya, pengaturan tong sampah yang menentukan.

journal.cli.sol.help.command.entities.detect = Catat entitas yang terdeteksi untuk suatu tanggal di faset.

journal.cli.sol.help.command.entities.dismiss.merge.candidate = Abaikan satu kandidat penggabungan entitas yang tercatat.

journal.cli.sol.help.command.entities.entity.history = Tampilkan versi identitas tetap (bukan riwayat hubungan).

journal.cli.sol.help.command.entities.history = Tampilkan bukti keterkaitan tercatat untuk pasangan entitas.

journal.cli.sol.help.command.entities.list = Daftar entitas untuk suatu faset.

journal.cli.sol.help.command.entities.merge = Rencanakan atau commit penggabungan entitas jurnal.

journal.cli.sol.help.command.entities.merge.candidates = Daftar kandidat penggabungan entitas yang tercatat.

journal.cli.sol.help.command.entities.move = Pindahkan entitas dari satu faset ke faset lain.

journal.cli.sol.help.command.entities.network = Tampilkan keterkaitan tercatat satu-hop untuk entitas.

journal.cli.sol.help.command.entities.observations = Daftar observasi untuk entitas terkait.

journal.cli.sol.help.command.entities.observe = Tambahkan observasi ke entitas terkait.

journal.cli.sol.help.command.entities.overview = Tampilkan ikhtisar keterkaitan tercatat global.

journal.cli.sol.help.command.entities.record.merge.candidate = Catat usulan penggabungan entitas (varian sumber -> target kanonis).

journal.cli.sol.help.command.entities.resolve.ambiguity = Selesaikan atau ganti satu pilihan ambiguitas yang tersimpan.

journal.cli.sol.help.command.entities.resolve.ambiguity.group = Selesaikan kelompok kartu ambiguitas untuk kandidat entitas.

journal.cli.sol.help.command.entities.restore.review = Pulihkan satu item tinjauan yang disisihkan atau urungkan pilihan otomatis.

journal.cli.sol.help.command.entities.restore.version = Pulihkan satu versi identitas biasa.

journal.cli.sol.help.command.entities.review = Daftar kartu tinjauan entitas berkelompok dan item yang disisihkan.

journal.cli.sol.help.command.entities.search = Cari entitas berdasarkan teks, jenis, faset, atau aktivitas.

journal.cli.sol.help.command.entities.sweep.review = Jalankan penyisiran tinjauan kebijakan entitas.

journal.cli.sol.help.command.entities.update = Perbarui deskripsi entitas.

journal.cli.sol.help.command.facets.accept = Terima satu kandidat tinjauan faset.

journal.cli.sol.help.command.facets.dismiss = Abaikan satu kandidat tinjauan faset.

journal.cli.sol.help.command.facets.list.candidates = Daftar kandidat tinjauan faset yang tercatat.

journal.cli.sol.help.command.health.for.range = Tampilkan laporan kepercayaan data jurnal untuk rentang tanggal inklusif.

journal.cli.sol.help.command.health.full = Tampilkan laporan kepercayaan data jurnal lengkap untuk satu tanggal.

journal.cli.sol.help.command.health.pipeline = Wrapper tipis untuk { $pipeline_module }. Untuk pemeriksaan kepercayaan data jurnal, gunakan `{ $summary_verb }` / `{ $full_verb }` / `{ $for_range_verb }`.

journal.cli.sol.help.command.health.summary = Ringkas sinyal kepercayaan data jurnal untuk satu tanggal.

journal.cli.sol.help.command.import.top.level = Impor media melalui jurnal

journal.cli.sol.help.command.journal.agents = Daftar output agen yang tersedia untuk satu tanggal.

journal.cli.sol.help.command.journal.facet.create = Buat faset baru.{ $line_break }{ $line_break }{ $consent_flag } mencatat di log audit faset bahwa pemilik menyetujui ini. Agen{ $line_break }menyertakannya setelah pemilik menyetujui perubahan yang diusulkan agen, bukan untuk{ $line_break }perubahan yang diminta pemilik. Ini tidak mengubah apa yang dibuat.

journal.cli.sol.help.command.journal.facet.delete = Pindahkan faset dan semua isinya ke tong sampah, tempat faset dapat dipulihkan sampai dihapus permanen.{ $line_break }{ $line_break }{ $yes_flag } wajib disertakan; tanpanya perintah menolak. Setiap penghapusan dicatat di{ $line_break }log tindakan jurnal sebagai disetujui pemilik, dan { $consent_flag } diterima tetapi tidak mengubah{ $line_break }apa pun.

journal.cli.sol.help.command.journal.facet.mute = Jeda faset (sembunyikan dari daftar default).

journal.cli.sol.help.command.journal.facet.rename = Ganti nama faset.{ $line_break }{ $line_break }{ $consent_flag } mencatat di log audit faset bahwa pemilik menyetujui ini. Agen{ $line_break }menyertakannya setelah pemilik menyetujui perubahan yang diusulkan agen, bukan untuk{ $line_break }perubahan yang diminta pemilik. Ini tidak mengubah penggantian nama.

journal.cli.sol.help.command.journal.facet.show = Tampilkan ringkasan faset.

journal.cli.sol.help.command.journal.facet.unmute = Aktifkan lagi faset (tampilkan di daftar default).

journal.cli.sol.help.command.journal.facet.update = Perbarui konfigurasi faset.

journal.cli.sol.help.command.journal.facets = Daftar faset.

journal.cli.sol.help.command.journal.import = Tampilkan metadata lengkap untuk satu impor.

journal.cli.sol.help.command.journal.imports = Daftar impor terbaru dengan metadata.

journal.cli.sol.help.command.journal.read = Baca konten lengkap dari output agen.

journal.cli.sol.help.command.journal.retention.config = Tampilkan atau perbarui konfigurasi retensi.

journal.cli.sol.help.command.journal.retention.list = Daftar media asli yang siap dihapus.

journal.cli.sol.help.command.journal.search = Cari di indeks jurnal.{ $line_break }{ $line_break }Gunakan 2-4 kata kunci alih-alih pertanyaan bahasa alami; kata tanya{ $line_break }seperti { $example_terms } menambah derau di indeks kata kunci/{ $bm25 } ini. Sintaks: { $or_operator } untuk{ $line_break }salah satu istilah, frasa bertanda kutip untuk teks persis, dan { $wildcard } untuk kecocokan awalan.{ $line_break }{ $n_flag }/{ $limit_flag } adalah jumlah hasil maksimum per hari. Hasil dikelompokkan berdasarkan hari,{ $line_break }terbaru lebih dulu, hingga 20 hari per halaman. { $offset_flag } melewati hari. { $d_flag }/{ $day_flag } adalah satu{ $line_break }tanggal persis dan tidak dapat digabungkan dengan { $day_from_flag } atau { $day_to_flag }. Saat tidak ada yang{ $line_break }cocok dengan semua istilah dalam filter lain (faset, agen, aliran, kelompok{ $line_break }waktu) di seluruh jurnal, respons ditandai { $relaxed } dan hasil{ $line_break }tersebut adalah kecocokan yang lebih lemah; penilaian itu terjadi sebelum filter tanggal, sehingga{ $line_break }tanggal atau rentang yang kosong tidak berarti rentang tersebut tidak pernah menyebut istilah itu. Perluas{ $line_break }dengan menghapus istilah, lalu { $or_operator }, lalu { $wildcard }. { $json_flag } tidak mengubah output{ $line_break }karena output berupa { $json } apa pun pilihannya.{ $line_break }Baca satu hasil sebagaimana terakhir diindeks dengan `{ $command }`. Salin ketiga kolom dari hasil yang sama; jangan gunakan ID tampilannya sebagai jalur file.

journal.cli.sol.help.command.journal.storage.summary = Tampilkan ringkasan penyimpanan jurnal.

journal.cli.sol.help.command.link.authorized.clients = Daftar setiap sertifikat klien yang diizinkan: sidik jari kunci, label, terakhir terlihat (tampilan datar).

journal.cli.sol.help.command.link.confirm = konfirmasi tanda jurnal untuk tautan yang menunggunya

journal.cli.sol.help.command.link.join = gabung ke { $solstone } dengan kode singkat atau tautan pemasangan

journal.cli.sol.help.command.link.list = Cetak setiap perangkat yang dipasangkan beserta waktu terakhir terlihatnya.

journal.cli.sol.help.command.link.local.network.close = Tutup jurnal Anda untuk perangkat di jaringan Anda.

journal.cli.sol.help.command.link.local.network.open = Buka jurnal Anda untuk perangkat di jaringan Anda.

journal.cli.sol.help.command.link.local.network.status = Tampilkan apakah jurnal Anda terbuka untuk perangkat di jaringan Anda.

journal.cli.sol.help.command.link.observer.pause = jeda perangkat tertaut (belum tersedia).

journal.cli.sol.help.command.link.open = buka jurnal yang disajikan di browser Anda

journal.cli.sol.help.command.link.pair = Mulai tautan pemasangan, cetak kredensial siap gabung, tunggu secara opsional.

journal.cli.sol.help.command.link.private.link.disable = Nonaktifkan jaringan pribadi.

journal.cli.sol.help.command.link.private.link.setup = Siapkan jaringan pribadi.

journal.cli.sol.help.command.link.private.link.status = Tampilkan status jaringan pribadi.

journal.cli.sol.help.command.link.serve = sajikan jurnal yang dipasangkan melalui jembatan tautan lokal

journal.cli.sol.help.command.link.set.label = Atur atau bersihkan label pemilik untuk perangkat yang dipasangkan.

journal.cli.sol.help.command.link.status = Laporkan pendaftaran, status { $listen_ws }, jumlah tunnel aktif, endpoint relai.

journal.cli.sol.help.command.link.top.level.status = tampilkan status tautan dan versi jurnal jarak jauh yang terdeteksi

journal.cli.sol.help.command.link.unpair = Cabut perangkat yang dipasangkan. Koneksi ulang berikutnya dari perangkat itu gagal pada handshake { $tls }.

journal.cli.sol.help.command.moved.navigate = Dipindahkan ke `{ $command }`.

journal.cli.sol.help.command.settings.convey.status = Tampilkan status jaringan { $convey } dan URL dasbor.

journal.cli.sol.help.command.settings.identity.set = Perbarui identitas pemilik jurnal.

journal.cli.sol.help.command.settings.identity.show = Tampilkan konfigurasi identitas jurnal.

journal.cli.sol.help.command.settings.keys.clear = Hapus kunci API dari konfigurasi jurnal.

journal.cli.sol.help.command.settings.keys.set = Atur kunci API di konfigurasi jurnal.

journal.cli.sol.help.command.settings.keys.show = Tampilkan status kunci API yang dikonfigurasi.

journal.cli.sol.help.command.settings.keys.validate = Validasi semua kunci API yang dikonfigurasi tanpa menyimpan hasilnya secara default.

journal.cli.sol.help.command.settings.processing.set = Atur mode pemrosesan yang ditunda dan waktu untuk mengosongkan antrean.

journal.cli.sol.help.command.settings.processing.show = Tampilkan pengaturan yang berlaku untuk pemrosesan yang ditunda.

journal.cli.sol.help.command.settings.show = Tampilkan ringkasan pengaturan jurnal.

journal.cli.sol.help.command.settings.transcribe.set.backend = Atur mesin transkripsi.

journal.cli.sol.help.command.settings.transcribe.show = Tampilkan konfigurasi mesin transkripsi.

journal.cli.sol.help.command.speakers.attribute.segment = Jalankan atribusi pembicara (Lapisan 1-3) pada satu segmen.{ $line_break }{ $line_break }Mengklasifikasikan setiap kalimat menggunakan deteksi pemilik, heuristik struktural,{ $line_break }dan pencocokan sidik suara akustik.  Secara opsional menulis { $labels_file }{ $line_break }dan mengumpulkan sidik suara berkeyakinan tinggi.

journal.cli.sol.help.command.speakers.backfill = Jalankan atribusi pembicara di semua segmen yang memiliki embedding.{ $line_break }{ $line_break }Memproses segmen dari yang paling lama lebih dulu untuk membangun sidik suara secara bertahap.{ $line_break }Melewati segmen yang sudah memiliki { $labels_file } (aman dijalankan ulang).

journal.cli.sol.help.command.speakers.backfill.last.seen = Memproses yang tertinggal untuk { $last_seen_field } pada baris metadata sidik suara yang sudah ada.

journal.cli.sol.help.command.speakers.backfill.resume = Lanjutkan operasi pemrosesan yang tertinggal untuk atribusi pembicara yang terputus atau gagal.

journal.cli.sol.help.command.speakers.backfill.status = Tampilkan status operasi pemrosesan yang tertinggal untuk atribusi pembicara.

journal.cli.sol.help.command.speakers.bootstrap = Bootstrap sidik suara dari segmen satu pembicara.{ $line_break }{ $line_break }Memindai seluruh jurnal untuk segmen dengan { $speakers_file } yang mencantumkan tepat{ $line_break }satu pembicara. Di segmen tersebut, semua embedding bukan-pemilik milik pembicara{ $line_break }tersebut. Menyimpannya sebagai sidik suara menggunakan sentroid pemilik untuk{ $line_break }pengurangan suara pemilik.

journal.cli.sol.help.command.speakers.build.from.tags = Bangun sentroid suara pemilik dari tag pemilik manual yang divalidasi.

journal.cli.sol.help.command.speakers.confirm.owner = Konfirmasi kandidat suara pemilik di browser.{ $line_break }{ $line_break }Perintah native { $confirm_verb } tidak menyimpan sentroid. Tinjau dan konfirmasi kandidat di browser di { $speakers_page }.

journal.cli.sol.help.command.speakers.correct = Koreksi satu atribusi pembicara segera.

journal.cli.sol.help.command.speakers.day.segments = Daftar segmen tinjauan pembicara untuk satu tanggal.

journal.cli.sol.help.command.speakers.detect = Jalankan deteksi kandidat suara pemilik.

journal.cli.sol.help.command.speakers.discover = Temukan pembicara tidak dikenal yang berulang di berbagai segmen.

journal.cli.sol.help.command.speakers.dismiss.cluster = Abaikan kelompok penemuan saat ini dari tampilan daftar.

journal.cli.sol.help.command.speakers.dismissals = Daftar pengabaian kelompok pembicara yang digabungkan.

journal.cli.sol.help.command.speakers.identify = Identifikasi kelompok pembicara tidak dikenal yang ditemukan.

journal.cli.sol.help.command.speakers.identify.operation = Tampilkan satu operasi identifikasi pembicara, dengan detail disamarkan.

journal.cli.sol.help.command.speakers.identify.operations = Daftar operasi identifikasi pembicara, dengan detail disamarkan.

journal.cli.sol.help.command.speakers.identify.undo = Urungkan operasi identifikasi pembicara yang di-commit.

journal.cli.sol.help.command.speakers.keep.separate.list = Daftar pernyataan pemisahan pembicara yang digabungkan.

journal.cli.sol.help.command.speakers.link.import = Kaitkan nama peserta impor sebagai alias (aka) pada entitas yang sudah ada.

journal.cli.sol.help.command.speakers.merge.names = Gabungkan varian nama pembicara ke entitas kanonis.

journal.cli.sol.help.command.speakers.owner.ready = periksa apakah deteksi suara pemilik siap ditampilkan.

journal.cli.sol.help.command.speakers.presence = Tampilkan siapa yang berada di sekitar kelompok suara tidak dikenal yang ditemukan.

journal.cli.sol.help.command.speakers.propagate.correction = Pratinjau atau terapkan penyebaran koreksi dengan cakupan terbatas.{ $line_break }{ $line_break }Pembalikan menggunakan perintah yang sama dengan dua ID pembicara ditukar.

journal.cli.sol.help.command.speakers.rebuild.owner = Bangun ulang sentroid suara pemilik dari tag pemilik manual saat ini.

journal.cli.sol.help.command.speakers.reject.owner = Tolak generasi kandidat suara pemilik yang ditampilkan.

journal.cli.sol.help.command.speakers.repair = Perbaiki kontaminasi suara pembicara non-{ $person_type } tanpa belajar ulang darinya.{ $line_break }{ $line_break }Memeriksa identitas dan sidik suara, menghapus kontaminasi sidik suara non-{ $person_type },{ $line_break }lalu memperbarui label segmen menggunakan atribusi baru berdasarkan status saat ini.

journal.cli.sol.help.command.speakers.repair.resume = Lanjutkan operasi perbaikan pembicara yang terputus atau gagal.

journal.cli.sol.help.command.speakers.repair.status = Tampilkan status operasi perbaikan pembicara.

journal.cli.sol.help.command.speakers.resolve.names = Selesaikan varian nama pembicara menggunakan kemiripan sidik suara.{ $line_break }{ $line_break }Membandingkan sentroid sidik suara di antara semua entitas. Pasangan dengan kemiripan{ $line_break }kosinus > 0,90 ditandai sebagai orang yang sama. Varian yang tidak ambigu{ $line_break }(nama pendek adalah kata pertama dari nama lengkap) digabung otomatis dengan menambahkan{ $line_break }nama pendek sebagai alias (aka) pada entitas kanonis.

journal.cli.sol.help.command.speakers.seed.from.imports = Isi awal sidik suara dari segmen impor dengan transkrip berlabel pembicara.{ $line_break }{ $line_break }Memindai aliran impor untuk segmen yang memiliki { $transcript_file }{ $line_break }(dengan label pembicara) dan embedding audio. Memetakan setiap embedding ke pembicara{ $line_break }melalui penyelarasan berbasis waktu, mencocokkan pembicara dengan entitas yang sudah ada, dan menyimpan{ $line_break }embedding sebagai sidik suara dengan pengaman kontaminasi suara pemilik.

journal.cli.sol.help.command.speakers.sentences = Daftar ID kalimat untuk satu sumber tinjauan pembicara.

journal.cli.sol.help.command.speakers.status = Tampilkan status subsistem pembicara sebagai { $json }.

journal.cli.sol.help.command.speakers.suggest = Sarankan peluang kurasi pembicara.

journal.cli.sol.help.command.speakers.tag.owner = Tandai satu kalimat sebagai suara pemilik.

journal.cli.sol.help.command.speakers.wipe = Pindahkan setiap file suara pembicara di jurnal ke tong sampah.{ $line_break }{ $line_break }Tanpa { $commit_flag }, mencetak laporan tentang apa yang akan dipindahkan. Dengan{ $line_break }{ $commit_flag }, memindahkan NPZ embedding segmen, label/koreksi pembicara,{ $line_break }sidik suara per entitas, sentroid pemilik, snapshot kandidat suara pemilik,{ $line_break }dan kumpulan kemungkinan pembicara ke tong sampah, tempat semuanya dapat dipulihkan sampai{ $line_break }dihapus permanen. { $erase_flag } menghapusnya permanen seketika.{ $line_break }{ $line_break }Dengan { $erase_flag }, { $from_backups_flag } juga menghapusnya dari cadangan Anda dan{ $line_break }{ $not_from_backups_flag } membiarkannya di sana. Tanpa keduanya, pengaturan tong sampah{ $line_break }yang menentukan.

journal.cli.sol.help.command.status.top.level = Tampilkan status jaringan jurnal.

journal.cli.sol.help.command.thinking.clear.local.endpoint = Hapus endpoint penyedia lokal milik Anda sendiri.

journal.cli.sol.help.command.thinking.confidential.disable = Nonaktifkan pemrosesan rahasia.

journal.cli.sol.help.command.thinking.confidential.enable = Aktifkan pemrosesan rahasia.

journal.cli.sol.help.command.thinking.confidential.recheck = Periksa ulang pemrosesan rahasia.

journal.cli.sol.help.command.thinking.confidential.status = Tampilkan status pemrosesan rahasia.

journal.cli.sol.help.command.thinking.keys.clear = Hapus kunci API dari konfigurasi jurnal.

journal.cli.sol.help.command.thinking.keys.set = Atur kunci API di konfigurasi jurnal.

journal.cli.sol.help.command.thinking.keys.show = Tampilkan status kunci API yang dikonfigurasi.

journal.cli.sol.help.command.thinking.keys.validate = Validasi kunci API yang dikonfigurasi.

journal.cli.sol.help.command.thinking.local.availability = Tampilkan ketersediaan model lokal.

journal.cli.sol.help.command.thinking.local.bootstrap = Mulai penyiapan model lokal.

journal.cli.sol.help.command.thinking.local.bootstrap.cancel = Batalkan penyiapan model lokal.

journal.cli.sol.help.command.thinking.local.bootstrap.status = Tampilkan status penyiapan model lokal.

journal.cli.sol.help.command.thinking.local.models = Daftar model lokal.

journal.cli.sol.help.command.thinking.local.readiness = Tampilkan kesiapan penyedia lokal.

journal.cli.sol.help.command.thinking.local.status = Tampilkan status penyedia lokal.

journal.cli.sol.help.command.thinking.providers.set.active = Atur penyedia dan model yang digunakan untuk semua pemikiran.

journal.cli.sol.help.command.thinking.providers.show = Tampilkan konfigurasi penyedia.

journal.cli.sol.help.command.thinking.set.local.endpoint = Atur endpoint penyedia lokal milik Anda sendiri.

journal.cli.sol.help.command.transcripts.read = Baca konten transkrip untuk satu tanggal, segmen, atau rentang waktu.

journal.cli.sol.help.command.transcripts.scan = Daftar rentang cakupan transkrip untuk satu tanggal.

journal.cli.sol.help.command.transcripts.segments = Daftar segmen untuk satu tanggal.

journal.cli.sol.help.command.transcripts.speakers = Daftar baris koreksi pembicara untuk satu segmen transkrip.

journal.cli.sol.help.command.transcripts.stats = Tampilkan jumlah cakupan transkrip harian untuk satu bulan.

journal.cli.sol.help.command.usage = Penggunaan: { $syntax }

journal.cli.sol.help.computer = Komputer ini

journal.cli.sol.help.desc.about = tampilkan versi dan info build jurnal

journal.cli.sol.help.desc.call = panggil { $api_term } aplikasi jurnal (untuk skrip dan penggunaan admin)

journal.cli.sol.help.desc.import = impor file atau arsip ke jurnal Anda

journal.cli.sol.help.desc.journal = mulai, hentikan, buka, atau periksa jurnal di komputer ini

journal.cli.sol.help.desc.link = pasangkan komputer ini sebagai perangkat dengan jurnal di komputer lain

journal.cli.sol.help.desc.mcp = hubungkan agen pemrograman ({ $claude_code }, { $codex }, { $gemini_cli }) ke jurnal Anda

journal.cli.sol.help.desc.skills = kelola file skill agen pemrograman lokal

journal.cli.sol.help.desc.status = tampilkan status jaringan dan pemasangan jurnal

journal.cli.sol.help.desc.update = periksa dan instal pembaruan { $solstone_name }

journal.cli.sol.help.journal = Jurnal Anda

journal.cli.sol.help.operation = Operasi: { $operation }

journal.cli.sol.help.parameter = { $shape ->
   *[count] { $syntax } [jumlah]
    [multiple] { $syntax } [berulang]
    [multiple_count] { $syntax } [berulang, jumlah]
    [required] { $syntax } [wajib]
    [required_count] { $syntax } [wajib, jumlah]
    [required_multiple] { $syntax } [wajib, berulang]
    [required_multiple_count] { $syntax } [wajib, berulang, jumlah]
}

journal.cli.sol.help.parameter.default = { $shape ->
   *[plain] { $syntax } [default: { $default_value }]
    [count] { $syntax } [default: { $default_value }, jumlah]
    [multiple] { $syntax } [default: { $default_value }, berulang]
    [multiple_count] { $syntax } [default: { $default_value }, berulang, jumlah]
    [required] { $syntax } [wajib, default: { $default_value }]
    [required_count] { $syntax } [wajib, default: { $default_value }, jumlah]
    [required_multiple] { $syntax } [wajib, default: { $default_value }, berulang]
    [required_multiple_count] { $syntax } [wajib, default: { $default_value }, berulang, jumlah]
}

journal.cli.sol.help.parameter.default.flag = { $shape ->
   *[plain] { $syntax } [default: { $default_value }, nilai flag: { $flag_value }]
    [count] { $syntax } [default: { $default_value }, nilai flag: { $flag_value }, jumlah]
    [multiple] { $syntax } [default: { $default_value }, nilai flag: { $flag_value }, berulang]
    [multiple_count] { $syntax } [default: { $default_value }, nilai flag: { $flag_value }, berulang, jumlah]
    [required] { $syntax } [wajib, default: { $default_value }, nilai flag: { $flag_value }]
    [required_count] { $syntax } [wajib, default: { $default_value }, nilai flag: { $flag_value }, jumlah]
    [required_multiple] { $syntax } [wajib, default: { $default_value }, nilai flag: { $flag_value }, berulang]
    [required_multiple_count] { $syntax } [wajib, default: { $default_value }, nilai flag: { $flag_value }, berulang, jumlah]
}

journal.cli.sol.help.parameter.flag = { $shape ->
   *[plain] { $syntax } [nilai flag: { $flag_value }]
    [count] { $syntax } [nilai flag: { $flag_value }, jumlah]
    [multiple] { $syntax } [nilai flag: { $flag_value }, berulang]
    [multiple_count] { $syntax } [nilai flag: { $flag_value }, berulang, jumlah]
    [required] { $syntax } [wajib, nilai flag: { $flag_value }]
    [required_count] { $syntax } [wajib, nilai flag: { $flag_value }, jumlah]
    [required_multiple] { $syntax } [wajib, nilai flag: { $flag_value }, berulang]
    [required_multiple_count] { $syntax } [wajib, nilai flag: { $flag_value }, berulang, jumlah]
}

journal.cli.sol.help.section.arguments = Argumen:

journal.cli.sol.help.section.commands = Perintah:

journal.cli.sol.help.section.options = Opsi:

journal.cli.sol.help.title = { $solstone_name } - jurnal Anda, dari baris perintah

journal.cli.sol.help.tools = Alat

journal.cli.sol.import.already.started = sudah dimulai{ $line_break }

journal.cli.sol.import.argument.media = argumen berikut wajib diisi: media

journal.cli.sol.import.argument.unexpected = argumen tidak terduga: { $arguments }

journal.cli.sol.import.argument.unknown = argumen tidak dikenal: { $token }

journal.cli.sol.import.duplicate.entries = { $entries_quantity ->
   *[other] { $solstone_import }: sudah diimpor pada { $date } ({ $entries } entri); dilewati
}

journal.cli.sol.import.duplicate.entries.literal = { $solstone_import }: sudah diimpor pada { $date } ({ $entries } entri); dilewati{ $line_break }

journal.cli.sol.import.duplicate.entries.literal.unknown = { $solstone_import }: sudah diimpor pada tanggal tidak diketahui ({ $entries } entri); dilewati{ $line_break }

journal.cli.sol.import.duplicate.entries.unknown = { $entries_quantity ->
   *[other] { $solstone_import }: sudah diimpor pada tanggal tidak diketahui ({ $entries } entri); dilewati
}

journal.cli.sol.import.duplicate.imported = { $solstone_import }: sudah diimpor pada { $date }; dilewati{ $line_break }

journal.cli.sol.import.duplicate.imported.unknown = { $solstone_import }: sudah diimpor pada tanggal tidak diketahui; dilewati{ $line_break }

journal.cli.sol.import.duplicate.skipping = { $solstone_import }: impor duplikat; dilewati{ $line_break }

journal.cli.sol.import.duplicate.staged = { $solstone_import }: sudah disiapkan sebagai { $import_id }; dilewati{ $line_break }

journal.cli.sol.import.duplicate.staged.unknown = { $solstone_import }: sudah disiapkan sebagai tidak diketahui; dilewati{ $line_break }

journal.cli.sol.import.help = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }Impor media melalui jurnal{ $line_break }

journal.cli.sol.import.host.option = `{ $option }` hanya dapat digunakan bersama `{ $solstone_journal_importer }` di perangkat tempat jurnal Anda berada.

journal.cli.sol.import.journal.unreachable = { $solstone_import }: tidak dapat terhubung ke jurnal. Jalankan jurnal dengan '{ $solstone_journal_up }' lalu coba lagi.{ $line_break }

journal.cli.sol.import.notice.failed = tidak dapat menampilkan pemberitahuan tanggal impor: { $error }

journal.cli.sol.import.queued = pemrosesan dalam antrean{ $line_break }

journal.cli.sol.import.response.malformed = { $solstone_import }: tidak dapat membaca respons jurnal{ $line_break }

journal.cli.sol.import.size.failed = tidak dapat menampilkan ukuran impor: { $error }

journal.cli.sol.import.size.skipped = { $skipped } dilewati{ $line_break }

journal.cli.sol.import.size.total = { $recordings_quantity ->
   *[other] { $recordings } rekaman pada { $days_quantity ->
       *[other] { $days } hari
    }
}

journal.cli.sol.import.stage.failed = { $solstone_import }: penyiapan impor gagal: { $error }{ $line_break }

journal.cli.sol.import.staged.failed = { $solstone_import }: { $staged_path } disiapkan tetapi pemrosesan tidak dimasukkan ke antrean: { $error }{ $line_break }

journal.cli.sol.import.staged.malformed = { $solstone_import }: { $staged_path } disiapkan tetapi pemrosesan tidak dimasukkan ke antrean: tidak dapat membaca respons jurnal{ $line_break }

journal.cli.sol.import.staged.path = disiapkan { $path }{ $line_break }

journal.cli.sol.import.staged.timestamp = stempel waktu { $timestamp }{ $line_break }

journal.cli.sol.import.staged.unreachable = { $solstone_import }: { $staged_path } disiapkan tetapi pemrosesan tidak dimasukkan ke antrean: tidak dapat terhubung ke jurnal{ $line_break }

journal.cli.sol.import.task.queued = tugas pemrosesan { $task_id } dalam antrean{ $line_break }

journal.cli.sol.import.task.started = sudah dimulai sebagai tugas { $task_id }{ $line_break }

journal.cli.sol.import.usage.error = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }Impor media melalui jurnal{ $line_break }{ $solstone_import }: kesalahan: { $error }{ $line_break }

journal.cli.sol.journal.facet.delete.yes = Kesalahan: { $yes } wajib disertakan untuk menghapus faset.

journal.cli.sol.launcher.cycle.mac = { $solstone_name }: siklus tautan simbolis peluncur native terdeteksi. Instal ulang aplikasi jurnal.

journal.cli.sol.launcher.cycle.unix = { $solstone_name }: siklus tautan simbolis peluncur native terdeteksi. Instal ulang { $solstone_name } dan { $sibling }.

journal.cli.sol.launcher.dangling.mac = { $solstone_name }: tautan simbolis peluncur native menggantung: { $path }. Instal ulang aplikasi jurnal.

journal.cli.sol.launcher.dangling.unix = { $solstone_name }: tautan simbolis peluncur native menggantung: { $path }. Instal ulang { $solstone_name } dan { $sibling }.

journal.cli.sol.launcher.executable.mac = { $solstone_name }: program sejajar { $sibling } native tidak dapat dijalankan: { $path }. Instal ulang aplikasi jurnal.

journal.cli.sol.launcher.executable.unix = { $solstone_name }: program sejajar { $sibling } native tidak dapat dijalankan: { $path }. Instal ulang { $solstone_name } dan { $sibling }.

journal.cli.sol.launcher.missing.mac = { $solstone_name }: program sejajar { $sibling } native tidak ada: { $path }. Instal ulang aplikasi jurnal.

journal.cli.sol.launcher.missing.unix = { $solstone_name }: program sejajar { $sibling } native tidak ada: { $path }. Instal ulang { $solstone_name } dan { $sibling }.

journal.cli.sol.link.argument.expected = argumen { $option }: memerlukan satu argumen

journal.cli.sol.link.argument.unrecognized = argumen tidak dikenal: { $unknown }

journal.cli.sol.link.bundle.chain.empty = { $chain_pem } tidak berisi sertifikat

journal.cli.sol.link.bundle.chain.incomplete = { $chain_pem } berisi sertifikat tidak lengkap

journal.cli.sol.link.bundle.endpoint.ip = endpoint { $lan } tidak memiliki IP

journal.cli.sol.link.bundle.endpoint.port = endpoint { $lan } memiliki port tidak valid

journal.cli.sol.link.bundle.endpoints.list = { $peer_json } { $local_endpoints } harus berupa daftar

journal.cli.sol.link.bundle.endpoints.objects = entri { $peer_json } { $local_endpoints } harus berupa objek

journal.cli.sol.link.bundle.exists = Jalur kredensial sudah ada: { $path }. Hapus dan jalankan ulang jika memasangkan ulang.

journal.cli.sol.link.bundle.exists.spent = Jalur kredensial sudah ada: { $path }. Kode pemasangan sudah terpakai; buat kode baru dan jalankan ulang setelah menghapusnya.

journal.cli.sol.link.bundle.files.incomplete = kumpulan file bundel kredensial tidak lengkap

journal.cli.sol.link.bundle.files.missing = file bundel { $pl } tidak ada: { $paths }

journal.cli.sol.link.bundle.home.missing = tidak dapat me-resolve direktori home untuk kredensial pemasangan perangkat ini.

journal.cli.sol.link.bundle.invalid = bundel tautan tidak valid untuk label '{ $label }' di { $path }: { $error }. Jalankan `{ $solstone_link_join }` untuk memasangkan perangkat ini.

journal.cli.sol.link.bundle.multiple = beberapa bundel tautan ditemukan: { $labels }. berikan { $label } untuk memilih satu.

journal.cli.sol.link.bundle.none = tidak ada bundel tautan ditemukan di { $path }. jalankan `{ $solstone_link_join }` untuk memasangkan perangkat ini.

journal.cli.sol.link.bundle.path.missing = bundel { $pl } tidak ditemukan: { $path }

journal.cli.sol.link.bundle.peer.invalid = { $peer_json } tidak valid di { $path }: { $error }

journal.cli.sol.link.confirm.done = tanda jurnal Anda sudah dikonfirmasi. tidak ada yang perlu dilakukan.{ $line_break }

journal.cli.sol.link.confirm.error = { $solstone_link_confirm }: kesalahan: { $error }{ $line_break }

journal.cli.sol.link.confirm.help = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $line_break }Konfirmasi tanda jurnal untuk tautan yang menunggunya.{ $line_break }{ $line_break }opsi:{ $line_break }{ $h_help }{ $space_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $label_label }{ $space_2 }Label bundel tautan (default: satu-satunya tautan yang dipasangkan){ $line_break }{ $mark_mark }{ $space_4 }dua kata tanda yang ditampilkan tampilan jaringan jurnal Anda.{ $line_break }{ $space_17 }diperlukan saat tidak ada terminal untuk bertanya kepada Anda.{ $line_break }

journal.cli.sol.link.confirm.success = dipasangkan.{ $line_break }

journal.cli.sol.link.confirm.usage.error = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $solstone_link_confirm }: kesalahan: { $error }{ $line_break }

journal.cli.sol.link.held = menunggu Anda mengonfirmasi tanda jurnal Anda. apa pun yang sedang menunggu tidak akan masuk ke jurnal Anda sampai Anda melakukannya.{ $line_break }saat siap, jalankan: { $solstone_link_confirm } { $label_1 } { $label }{ $line_break }

journal.cli.sol.link.join.code.insecure = tautan ini menggunakan alamat relai tanpa HTTPS. dapatkan tautan pemasangan baru dari jurnal Anda.

journal.cli.sol.link.join.code.invalid = Kode pemasangan tidak cocok dengan bentuk yang diterima. Gunakan tautan pemasangan seperti { $https_go_solstone_app_p }... dari '{ $solstone_call_link_pair }'.

journal.cli.sol.link.join.code.malformed = Tautan pemasangan berformat salah. Gunakan nilai { $https_go_solstone_app_p }... lengkap dari output pemasangan.

journal.cli.sol.link.join.code.nonlocal = Tautan pemasangan mengarah ke alamat di luar jaringan lokal yang akan dihubungi klien ini.

journal.cli.sol.link.join.help = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $line_break }opsi:{ $line_break }{ $h_help }{ $space_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $home_home }{ $space_4 }{ $url } dasar penerima{ $line_break }{ $code_code }{ $space_4 }{ $url } tautan pemasangan{ $line_break }{ $as_as_role }{ $space_3 }Tag opsional untuk bergabung sebagai{ $line_break }{ $label_label }{ $space_2 }Label kredensial lokal (default ke nama host komputer ini){ $line_break }{ $mark_mark }{ $space_4 }dua kata tanda yang ditampilkan tampilan jaringan jurnal Anda.{ $line_break }{ $space_17 }diperlukan saat tidak ada terminal untuk bertanya kepada Anda.{ $line_break }

journal.cli.sol.link.join.invalid.role = peran tidak valid; diharapkan salah satu dari: { $phone }, { $observer }{ $line_break }

journal.cli.sol.link.join.lock.error = { $solstone_link_join }: kesalahan: { $err }{ $line_break }

journal.cli.sol.link.join.paired = dipasangkan.{ $line_break }kredensial: { $path }{ $line_break }

journal.cli.sol.link.join.pairing.unavailable = Titik integrasi pemasangan tautan tidak tersedia.{ $line_break }

journal.cli.sol.link.join.required.code = argumen berikut wajib diisi: { $code }

journal.cli.sol.link.join.response.large = Respons pemasangan { $local_endpoints } terlalu besar.{ $line_break }

journal.cli.sol.link.join.scope = { $join } dan { $confirm } hanya menggunakan koneksi lama. gunakan tautan pemasangan untuk aplikasi lama dari jurnal Anda.

journal.cli.sol.link.join.target.host = Target tautan pemasangan tidak memiliki host.

journal.cli.sol.link.join.target.port = Target tautan pemasangan tidak memiliki port eksplisit.

journal.cli.sol.link.join.usage.error = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $solstone_link_join }: kesalahan: { $error }{ $line_break }

journal.cli.sol.link.label.character = { $label } hanya boleh berisi huruf, angka, '-', '_', dan '.'

journal.cli.sol.link.label.empty = { $label } tidak boleh kosong

journal.cli.sol.link.label.length = { $label } harus maksimal 80 karakter

journal.cli.sol.link.label.separator = { $label } tidak boleh berisi pemisah jalur

journal.cli.sol.link.label.start = { $label } tidak boleh dimulai dengan '.'

journal.cli.sol.link.label.traversal = { $label } tidak boleh berisi '..'

journal.cli.sol.link.mark.ask.identified = cocok dengan jurnal Anda? ketik { $yes } atau { $no }:

journal.cli.sol.link.mark.ask.unavailable = ketik { $continue } untuk tetap memasangkan, atau { $cancel } untuk berhenti:

journal.cli.sol.link.mark.confirm.cancel = pemasangan dibatalkan. dapatkan tautan pemasangan baru dari jurnal Anda lalu jalankan { $solstone_link_join } lagi saat siap.{ $line_break }

journal.cli.sol.link.mark.confirm.mismatch = tidak dipasangkan.{ $line_break }Anda mengatakan tanda ini tidak cocok dengan yang ditampilkan jurnal Anda, jadi komputer ini tidak dipasangkan. Anda mungkin menempelkan tautan yang salah, atau ada yang tidak beres. dapatkan tautan pemasangan baru dari jurnal Anda lalu jalankan { $solstone_link_join } lagi, atau kirim email ke { $support_solstone_app } dan kami akan membantu.{ $line_break }

journal.cli.sol.link.mark.confirm.terminal = { $solstone_link_confirm } tidak dapat menanyakan tanda jurnal Anda di sini. jalankan di terminal, atau berikan dua kata tanda tersebut dengan { $mark_word_word }.{ $line_break }

journal.cli.sol.link.mark.confirm.unavailable = komputer ini tidak dapat menentukan tanda jurnal, jadi kata-kata yang Anda berikan tidak dapat dicocokkan. menunggu Anda mengonfirmasi tanda jurnal Anda. apa pun yang sedang menunggu tidak akan masuk ke jurnal Anda sampai Anda melakukannya. jalankan { $solstone_link_confirm } di terminal untuk memutuskan sendiri.{ $line_break }

journal.cli.sol.link.mark.confirm.wrong = tidak dipasangkan.{ $line_break }kata-kata tanda yang Anda berikan tidak cocok dengan tanda jurnal, jadi komputer ini tidak dipasangkan. periksa kata-kata tersebut, dapatkan tautan pemasangan baru dari jurnal Anda lalu jalankan { $solstone_link_join } lagi.{ $line_break }

journal.cli.sol.link.mark.join.cancel = pemasangan dibatalkan. tidak ada yang disimpan komputer ini yang dikirim ke jurnal itu melalui tautan ini. dapatkan tautan pemasangan baru dari jurnal Anda lalu jalankan { $solstone_link_join } lagi saat siap.{ $line_break }

journal.cli.sol.link.mark.join.mismatch = tidak dipasangkan.{ $line_break }Anda mengatakan tanda ini tidak cocok dengan yang ditampilkan jurnal Anda, jadi komputer ini tidak dipasangkan, dan tidak ada yang disimpannya yang dikirim ke jurnal itu melalui tautan ini. Anda mungkin menempelkan tautan yang salah, atau ada yang tidak beres. dapatkan tautan pemasangan baru dari jurnal Anda lalu jalankan { $solstone_link_join } lagi, atau kirim email ke { $support_solstone_app } dan kami akan membantu.{ $line_break }

journal.cli.sol.link.mark.join.unverifiable = tidak dapat diverifikasi.{ $line_break }komputer ini tidak dapat menentukan tanda jurnal, jadi kata-kata yang Anda berikan tidak dapat dicocokkan. komputer ini tidak dipasangkan, dan tidak ada yang disimpannya yang dikirim ke jurnal itu melalui tautan ini. dapatkan tautan pemasangan baru dari jurnal Anda lalu jalankan { $solstone_link_join } di terminal untuk memutuskan sendiri.{ $line_break }

journal.cli.sol.link.mark.join.wrong = tidak dipasangkan.{ $line_break }kata-kata tanda yang Anda berikan tidak cocok dengan tanda jurnal, jadi komputer ini tidak dipasangkan, dan tidak ada yang disimpannya yang dikirim ke jurnal itu melalui tautan ini. periksa kata-kata tersebut, dapatkan tautan pemasangan baru dari jurnal Anda lalu jalankan { $solstone_link_join } lagi.{ $line_break }

journal.cli.sol.link.mark.prompt.identified = satu langkah lagi: periksa tanda jurnal Anda.{ $line_break }{ $line_break }{ $space_2 }tanda jurnal Anda: { $spoken }{ $line_break }{ $line_break }jurnal Anda menampilkan tanda yang sama di tampilan jaringan. tanda harus cocok persis.{ $line_break }cocok dengan jurnal Anda? ketik { $yes } atau { $no }:{ $line_break }

journal.cli.sol.link.mark.prompt.unavailable = satu langkah lagi: periksa tanda jurnal Anda.{ $line_break }{ $line_break }{ $space_2 }tanda jurnal Anda: tidak tersedia saat ini{ $line_break }{ $line_break }tidak dapat diverifikasi.{ $line_break }komputer ini tidak dapat menentukan tanda jurnal Anda, jadi tidak ada yang dapat dibandingkan. { $continue } hanya jika Anda yakin tautan berasal dari jurnal Anda.{ $line_break }ketik { $continue } untuk tetap memasangkan, atau { $cancel } untuk berhenti:{ $line_break }

journal.cli.sol.link.mark.terminal.required = { $solstone_link_join } tidak dapat menanyakan tanda jurnal Anda di sini. jalankan di terminal, atau berikan dua kata tanda tersebut dengan { $mark_word_word }.{ $line_break }

journal.cli.sol.link.mark.usage = berikan dua kata tanda jurnal Anda, seperti { $mark_bramble_quokka }.{ $line_break }

journal.cli.sol.link.open.error = { $solstone_link_open }: kesalahan: { $error }{ $line_break }

journal.cli.sol.link.open.failed = tidak dapat memperoleh tautan browser dari { $solstone_link_serve }. coba lagi.{ $line_break }

journal.cli.sol.link.open.help = usage: { $solstone_link_open_usage }{ $line_break }{ $line_break }Buka jurnal yang disajikan di browser Anda.{ $line_break }{ $line_break }argumen posisional:{ $line_break }{ $path_arg }{ $space_13 }Halaman yang akan dibuka (default: { $slash }){ $line_break }{ $line_break }opsi:{ $line_break }{ $h_help }{ $space_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $label_label }{ $space_2 }Label bundel tautan (default: satu-satunya tautan yang dipasangkan){ $line_break }

journal.cli.sol.link.open.manual = buka tautan ini di browser Anda dalam 30 detik. tautan ini hanya berfungsi sekali:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.manual.open = buka tautan ini di browser Anda:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.old.serve = tautan ini sedang disajikan oleh versi lama. mulai ulang { $solstone_link_serve }, lalu coba lagi.{ $line_break }

journal.cli.sol.link.open.opened = jurnal Anda berhasil dibuka di browser Anda.{ $line_break }

journal.cli.sol.link.open.path.invalid = { $path } harus dimulai dengan { $slash }

journal.cli.sol.link.open.stopped = tautan ini tidak sedang disajikan. sajikan dengan { $solstone_link_serve }, lalu coba lagi.{ $line_break }

journal.cli.sol.link.open.unverified = tidak dapat memastikan bahwa akun Anda yang menyajikan tautan ini, jadi tidak ada tautan browser yang diminta.{ $line_break }

journal.cli.sol.link.open.usage.error = usage: { $solstone_link_open_usage }{ $line_break }{ $solstone_link_open }: kesalahan: { $error }{ $line_break }

journal.cli.sol.link.pair.closed = Pemasangan gagal: waktu pemasangan sudah habis atau kedaluwarsa. Buat kode pemasangan baru lalu coba lagi.

journal.cli.sol.link.pair.enrollment = Relai menolak pendaftaran perangkat ({ $endpoint } { $http } { $status }).

journal.cli.sol.link.pair.failed = Pemasangan gagal ({ $code }). Buat kode pemasangan baru lalu coba lagi.

journal.cli.sol.link.pair.listener = Tidak dapat terhubung ke penerima pemasangan.

journal.cli.sol.link.pair.rejected = Pemasangan gagal ({ $http } { $status }): waktu pemasangan sudah habis atau kode sudah digunakan.

journal.cli.sol.link.relay.abnormal = Koneksi relai tertutup tidak normal. Coba lagi atau gunakan { $direct } di { $lan_vpn }.

journal.cli.sol.link.relay.closed = Waktu pemasangan relai sudah habis. Jalankan ulang { $solstone_link_join } dengan kode baru.

journal.cli.sol.link.relay.offline = relai melaporkan jurnal Anda offline. mulai jurnal atau gunakan { $direct } di LAN/VPN.

journal.cli.sol.link.relay.overflow = Relai untuk sementara kelebihan beban. Coba lagi atau gunakan { $direct } di { $lan_vpn }.

journal.cli.sol.link.relay.stalled = Koneksi relai macet. Coba lagi atau gunakan { $direct } di { $lan_vpn }.

journal.cli.sol.link.relay.unauthorized = relai menolak token perangkat ini. jalankan ulang { $solstone_link_join } untuk perangkat ini.

journal.cli.sol.link.relay.unknown = relai tidak mengenal jurnal ini. jalankan ulang { $solstone_link_join }.

journal.cli.sol.link.relay.unpaid = relai menolak koneksi. jika Anda dapat menjangkau jurnal Anda secara langsung, beralihlah ke { $direct }.

journal.cli.sol.link.relay.upgrade = Relai menolak upgrade WebSocket. Periksa { $relay_url } lalu coba lagi.

journal.cli.sol.link.response.attestation = Respons pemasangan tidak memiliki { $home_attestation }

journal.cli.sol.link.response.cert = Respons pemasangan tidak memiliki { $client_cert }

journal.cli.sol.link.response.chain = Respons pemasangan tidak memiliki { $ca_chain }

journal.cli.sol.link.response.endpoints = Respons pemasangan { $local_endpoints } harus berupa array.

journal.cli.sol.link.response.instance = Respons pemasangan tidak memiliki { $instance_id }

journal.cli.sol.link.response.key = Respons pemasangan tidak memiliki kunci klien yang dibuat

journal.cli.sol.link.serve.bind.failed = tidak dapat mengikat { $value_127_0_0_1 }{ $port }: binding gagal

journal.cli.sol.link.serve.bind.in.use = tidak dapat mengikat { $value_127_0_0_1 }{ $port }: alamat sudah digunakan. `{ $solstone_link_serve }` lain atau Convey mungkin sudah menggunakan port itu.

journal.cli.sol.link.serve.bridge.failed = Penyiapan jembatan tautan native gagal sebelum menyajikan. Coba lagi setelah menginstal ulang { $solstone_core }.

journal.cli.sol.link.serve.credentials.invalid = Kredensial tautan tidak valid. Jalankan { $solstone_link_join } sebelum { $solstone_link_serve }.

journal.cli.sol.link.serve.endpoint.failed = tidak dapat membuat endpoint pribadi untuk tautan ini, jadi { $solstone_link_serve } tidak dimulai. coba lagi sebentar lagi.

journal.cli.sol.link.serve.endpoint.in.use = { $solstone_link_serve } lain sedang berjalan untuk tautan ini. hentikan, lalu coba lagi.

journal.cli.sol.link.serve.forward.direct = meneruskan { $value_127_0_0_1 }{ $port } -> { $mark } melalui koneksi langsung{ $line_break }

journal.cli.sol.link.serve.forward.direct.unnamed = meneruskan { $value_127_0_0_1 }{ $port } -> jurnal Anda melalui koneksi langsung{ $line_break }

journal.cli.sol.link.serve.forward.either = meneruskan { $value_127_0_0_1 }{ $port } -> { $mark } melalui koneksi langsung atau relai{ $line_break }

journal.cli.sol.link.serve.forward.either.unnamed = meneruskan { $value_127_0_0_1 }{ $port } -> jurnal Anda melalui koneksi langsung atau relai{ $line_break }

journal.cli.sol.link.serve.forward.relay = meneruskan { $value_127_0_0_1 }{ $port } -> { $mark } hanya melalui relai{ $line_break }

journal.cli.sol.link.serve.forward.relay.unnamed = meneruskan { $value_127_0_0_1 }{ $port } -> jurnal Anda hanya melalui relai{ $line_break }

journal.cli.sol.link.serve.help.access = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $open_usage }{ $line_break }{ $line_break }opsi:{ $line_break }{ $h_help }{ $space_12 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $label_label }{ $space_9 }Label bundel tautan{ $line_break }{ $port_port }{ $space_11 }Port loopback untuk menyajikan (default: 5015){ $line_break }{ $relay_url_relay_url }{ $line_break }{ $space_24 }Timpa { $url } relai{ $line_break }{ $direct }{ $space_14 }Hanya langsung: jangkau jurnal melalui koneksi{ $line_break }{ $space_24 }langsung, bukan relai. gunakan saat jurnal Anda dapat{ $line_break }{ $space_24 }dijangkau langsung (jaringan/vpn yang sama) untuk menghindari{ $line_break }{ $space_24 }ketergantungan relai.{ $line_break }{ $relay_only }{ $space_10 }Hanya relai: jangkau jurnal melalui relai,{ $line_break }{ $space_24 }bukan koneksi langsung. gunakan saat koneksi langsung{ $line_break }{ $space_24 }tidak boleh dicoba, meskipun jurnal Anda dapat dijangkau{ $line_break }{ $space_24 }secara lokal.{ $line_break }{ $open }{ $space_16 }Akses terbuka: akun mana pun di komputer ini dapat menggunakan{ $line_break }{ $space_24 }port tersebut. tanpa itu, { $solstone_link_serve }{ $line_break }{ $space_24 }hanya menjawab akun Anda: perintah { $solstone }{ $line_break }{ $space_24 }melalui endpoint pribadi, dan browser Anda{ $line_break }{ $space_24 }melalui { $solstone_link_open }.{ $line_break }

journal.cli.sol.link.serve.mark.unnamed = bundel tautan ini tidak memiliki ID jurnal, jadi tidak dapat dinamai. jalankan ulang { $solstone_link_join }.{ $line_break }

journal.cli.sol.link.serve.policy.conflict = argumen { $direct }: tidak diizinkan bersama argumen { $relay_only }

journal.cli.sol.link.serve.port.invalid = argumen { $port }: nilai int tidak valid: '{ $value }'

journal.cli.sol.link.serve.port.range = { $port } harus antara 1 dan 65535

journal.cli.sol.link.serve.private = port ini hanya menjawab akun Anda. untuk membuka jurnal Anda di browser, jalankan { $solstone_link_open }.

journal.cli.sol.link.serve.runtime.unavailable = Runtime tautan native tidak tersedia. Instal ulang { $solstone_core } lalu coba lagi.

journal.cli.sol.link.serve.unavailable = Titik integrasi penyajian tautan tidak tersedia.{ $line_break }

journal.cli.sol.link.serve.usage.error = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $line_break }{ $solstone_link_serve }: kesalahan: { $error }{ $line_break }

journal.cli.sol.link.serve.warning = peringatan: hanya untuk pengembangan pada sistem tepercaya.{ $line_break }jembatan ini memberi pemanggil lokal otoritas { $api } jurnal penuh milik pemilik yang dipasangkan.{ $line_break }jalankan hanya di tempat Anda memercayai semua perangkat lunak yang berjalan di sistem ini.

journal.cli.sol.link.sighting.certainty = { $line_break }{ $line_break }ini kurang pasti dibandingkan koneksi langsung.

journal.cli.sol.link.sighting.claim.unshown = yang menjawab:{ $space_2 }identitas yang diklaim tidak dapat ditampilkan (diklaim, tidak diverifikasi)

journal.cli.sol.link.sighting.claimed = yang menjawab:{ $space_2 }{ $spoken } (diklaim, tidak diverifikasi)

journal.cli.sol.link.sighting.direct = jurnal tidak dikenal terlihat di { $addr }:

journal.cli.sol.link.sighting.journal = jurnal Anda: { $space_3 }{ $spoken }

journal.cli.sol.link.sighting.no.identity = yang menjawab:{ $space_2 }tidak ada identitas yang diberikan

journal.cli.sol.link.sighting.relay = jurnal tidak dikenal terlihat melalui relai:

journal.cli.sol.link.sighting.reset = { $line_break }{ $line_break }jika Anda baru saja mengatur ulang jurnal Anda, pasangkan perangkat ini lagi.

journal.cli.sol.link.status.access.open = Akses: akun mana pun di komputer ini; endpoint pribadi di { $endpoint }{ $line_break }

journal.cli.sol.link.status.access.private = Akses: hanya akun Anda, di { $endpoint }{ $line_break }

journal.cli.sol.link.status.error = { $solstone_link_status }: kesalahan: { $error }{ $line_break }

journal.cli.sol.link.status.help = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $line_break }Tampilkan status tautan dan versi jurnal jarak jauh yang terdeteksi.{ $line_break }{ $line_break }opsi:{ $line_break }{ $h_help }{ $space_5 }tampilkan pesan bantuan ini lalu keluar{ $line_break }{ $label_label }{ $space_2 }Label bundel tautan (default: satu-satunya tautan yang dipasangkan){ $line_break }

journal.cli.sol.link.status.label = Label: { $label }{ $line_break }

journal.cli.sol.link.status.live = Status: { $state }{ $line_break }

journal.cli.sol.link.status.persist.warning = Peringatan: perubahan koneksi mungkin tidak tersimpan. simpan kredensial Anda; status sebelumnya mungkin masih ada di disk.{ $line_break }

journal.cli.sol.link.status.stopped = Status: berhenti{ $line_break }

journal.cli.sol.link.status.unverified = Status: tidak diverifikasi: sesuatu ada di endpoint pribadinya, tetapi tidak dapat dipastikan milik Anda{ $line_break }

journal.cli.sol.link.status.usage.error = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $solstone_link_status }: kesalahan: { $error }{ $line_break }

journal.cli.sol.link.status.version.fresh = Versi jurnal: { $version }{ $line_break }

journal.cli.sol.link.status.version.last = Versi jurnal: { $version } (terakhir diketahui){ $line_break }

journal.cli.sol.link.status.version.unknown = Versi jurnal: tidak diketahui{ $line_break }

journal.cli.sol.link.transport.credential = materi kredensial tautan tidak valid. jalankan ulang { $solstone_link_join } untuk perangkat ini.

journal.cli.sol.link.transport.enroll.rejected = Pendaftaran relai ditolak dengan { $http } { $status }. Jalankan ulang { $solstone_link_join } jika atestasi bundel sudah usang.

journal.cli.sol.link.transport.enrollment = Kredensial tautan atau pendaftaran relai gagal. Jalankan ulang { $solstone_link_join } jika mencoba lagi tidak memperbaikinya.

journal.cli.sol.link.transport.framing = Framing aliran { $spl } gagal saat menyajikan. Coba lagi; pasangkan ulang jika berlanjut.

journal.cli.sol.link.transport.http = Respons jurnal melalui tautan tidak dapat diurai. Perbarui kedua peer atau coba lagi.

journal.cli.sol.link.transport.io = I/O transport tautan gagal saat menyajikan. Periksa apakah jurnal dapat dijangkau di { $lan_vpn } atau relai, lalu coba lagi.

journal.cli.sol.link.transport.json = { $json } relai atau jembatan tidak dapat diurai. Periksa { $url } relai lalu coba lagi.

journal.cli.sol.link.transport.no.endpoint = Tidak ada endpoint jurnal yang tersedia. Jalankan ulang { $solstone_link_join } atau berikan { $relay_url } kecuali sengaja menggunakan { $direct }.

journal.cli.sol.link.transport.not.paired = Kredensial tautan tidak ada. Jalankan { $solstone_link_join } sebelum { $solstone_link_serve }.

journal.cli.sol.link.transport.offset = Pencarian offset lokal gagal. Periksa jam sistem lalu coba lagi.

journal.cli.sol.link.transport.pair.data = data pemasangan yang tersimpan tidak valid. jalankan ulang { $solstone_link_join } untuk perangkat ini.

journal.cli.sol.link.transport.refresh.rejected = penyegaran token relai ditolak dengan { $http } { $status }. jalankan ulang { $solstone_link_join } untuk perangkat ini.

journal.cli.sol.link.transport.rejected = Jurnal yang dipasangkan menolak permintaan tautan dengan { $http } { $status }.

journal.cli.sol.link.transport.tls = Handshake tautan aman gagal. Jalankan ulang { $solstone_link_join } jika sertifikat jurnal atau pemasangan berubah.

journal.cli.sol.link.unpaired.instructions = Perangkat ini tidak dapat terhubung ke jurnal Anda dengan pemasangan tersimpan. Untuk memasangkannya lagi, hentikan '{ $solstone_link_serve }', hapus folder { $path }, jalankan '{ $solstone_link_join_code_new_pa }', lalu mulai '{ $solstone_link_serve }' lagi.{ $line_break }

journal.cli.sol.moved = '{ $command }' dipindahkan ke '{ $journal_command } { $command }'; jalankan itu sebagai gantinya.{ $line_break }(perintah yang menjalankan jurnal di komputer ini berada di bawah '{ $journal_command }'; lihat '{ $journal_help }'.)

journal.cli.sol.moved.navigate = Dipindahkan ke `{ $solstone_journal_navigate }` — jalankan itu sebagai gantinya.{ $line_break }

journal.cli.sol.profile.cadence = Frekuensi:

journal.cli.sol.profile.description = description: { $value }

journal.cli.sol.profile.detached = faset tidak lagi terkait: { $detached_label }

journal.cli.sol.profile.entity.id = entity_id: { $value }

journal.cli.sol.profile.full.interactions = { $space_2 }recent_interactions_count_30d: { $value }

journal.cli.sol.profile.full.interval = { $space_2 }avg_interval_days: { $value }

journal.cli.sol.profile.full.last.seen = { $space_2 }last_seen: { $value }

journal.cli.sol.profile.full.quiet = { $space_2 }gone_quiet_days: { $value }

journal.cli.sol.profile.identity = { $name } · { $kind } · facets={ $facets } · self={ $self_value } · hidden={ $hidden }

journal.cli.sol.profile.interactions = recent_interactions_count_30d: { $value }

journal.cli.sol.profile.interval = avg_interval_days: { $value }

journal.cli.sol.profile.last.seen = last_seen: { $value }

journal.cli.sol.profile.name = name: { $value }

journal.cli.sol.profile.not.found = profil tidak ditemukan: { $name }

journal.cli.sol.profile.quiet = gone_quiet_days: { $value }

journal.cli.sol.profile.type = type: { $value }

journal.cli.sol.resident.platform = sinyal penghentian tidak tersedia di platform ini

journal.cli.sol.resident.signal = penyiapan sinyal residen { $solstone_name } native gagal: { $error }

journal.cli.sol.resident.startup = penulisan data yang tertunda saat mulai residen { $solstone_name } native gagal: { $error }

journal.cli.sol.root.inspect = resolusi root proyek { $solstone_name } native gagal: tidak dapat memeriksa file executable saat ini: { $error }

journal.cli.sol.root.package = resolusi root proyek { $solstone_name } native gagal: tidak dapat menemukan checkout Git kode sumber atau paket { $solstone_name } yang terinstal dari { $path }

journal.cli.sol.skills.agent.invalid = { $skill_command }: kesalahan: { $agent_flag } { $agent } tidak didukung

journal.cli.sol.skills.agent.required = { $skill_command }: kesalahan: { $agent_flag } memerlukan nilai

journal.cli.sol.skills.argument.invalid = { $skill_command }: kesalahan: argumen { $argument } tidak dikenal

journal.cli.sol.skills.bundle.linked = bundel skill berisi entri tertaut atau khusus

journal.cli.sol.skills.cleanup.failed = segarkan skill tingkat pengguna: { $path } terinstal; pembersihan skill lama di { $backup } gagal: { $error }

journal.cli.sol.skills.config.decode = kesalahan penguraian jurnal konfigurasi: { $kind }

journal.cli.sol.skills.config.not.directory = { $path } bukan direktori

journal.cli.sol.skills.copy.special = file khusus tidak diizinkan di pohon direktori skill tingkat pengguna

journal.cli.sol.skills.copy.symlink = tautan simbolis tidak diizinkan di pohon direktori skill tingkat pengguna

journal.cli.sol.skills.cwd.failed = { $solstone }: cwd skill native tidak tersedia: { $error }. Jalankan perintah ini dari direktori yang dapat diakses.

journal.cli.sol.skills.exe.current = tidak dapat menentukan exe saat ini: { $error }

journal.cli.sol.skills.exe.parent = exe saat ini tidak memiliki direktori induk

journal.cli.sol.skills.file.utf = { $skill_file } bukan { $encoding } yang valid: { $error }

journal.cli.sol.skills.home.absolute = home harus berupa jalur absolut

journal.cli.sol.skills.home.missing = { $solstone }: home skill native tidak tersedia. Atur { $home } ke direktori home Anda.

journal.cli.sol.skills.identity.census = pembacaan inventaris gagal: { $detail }

journal.cli.sol.skills.identity.home.must.be.absolute = home harus absolut

journal.cli.sol.skills.identity.installation.identity.is.unsupported.for.android = identitas instalasi tidak didukung untuk Android

journal.cli.sol.skills.identity.io.clone.namespace.directory = kloning direktori namespace: { $error }

journal.cli.sol.skills.identity.io.clone.namespace.registry = kloning registri namespace: { $error }

journal.cli.sol.skills.identity.io.open.home.directory = buka direktori home: { $error }

journal.cli.sol.skills.identity.io.open.namespace.directory = buka direktori namespace: { $error }

journal.cli.sol.skills.identity.io.open.namespace.registry = buka registri namespace: { $error }

journal.cli.sol.skills.identity.io.read.namespace.registry = baca registri namespace: { $error }

journal.cli.sol.skills.identity.io.stat.storage.directory = stat direktori penyimpanan: { $error }

journal.cli.sol.skills.identity.io.stat.storage.file = stat file penyimpanan: { $error }

journal.cli.sol.skills.identity.namespace.entry.is.not.lowercase.hex = entri namespace bukan heksadesimal huruf kecil

journal.cli.sol.skills.identity.namespace.registry.entries.limit = registri namespace melebihi 1024 entri

journal.cli.sol.skills.identity.namespace.registry.size.limit = registri namespace melebihi 16 MiB

journal.cli.sol.skills.identity.path.escapes.its.absolute.root = jalur keluar dari root absolutnya

journal.cli.sol.skills.identity.path.must.be.absolute.and.nul.free = jalur harus absolut dan bebas NUL

journal.cli.sol.skills.identity.root = tidak dapat menurunkan token root dari { $path }: { $detail }

journal.cli.sol.skills.identity.storage.directory.does.not.have.private.mode = direktori penyimpanan tidak memiliki mode { $mode }

journal.cli.sol.skills.identity.storage.directory.is.not.owned.by.the.current.user = instalasi ini tidak dapat digunakan dari profil komputer ini.

journal.cli.sol.skills.identity.storage.file.does.not.have.private.mode = file penyimpanan tidak memiliki mode { $mode }

journal.cli.sol.skills.identity.storage.file.is.not.owned.by.the.current.user = instalasi ini tidak dapat digunakan dari profil komputer ini.

journal.cli.sol.skills.install.done = terinstal { $agent } { $skill } -> { $path }

journal.cli.sol.skills.journal.absolute = jurnal yang dipilih harus berupa jalur absolut

journal.cli.sol.skills.journal.resolved = jalur jurnal hasil resolve bukan jalur absolut

journal.cli.sol.skills.operation.error = kesalahan: { $operation } { $path }: { $detail }

journal.cli.sol.skills.owner.base = tidak dapat menggunakan { $path } sebagai direktori home Anda: { $detail }

journal.cli.sol.skills.path.absolute = jalur harus absolut

journal.cli.sol.skills.path.ancestor.absent = tidak ada direktori di atasnya yang ditemukan untuk { $path }

journal.cli.sol.skills.path.canonical = kanonisasi direktori di atasnya { $path } gagal: { $error }

journal.cli.sol.skills.path.inspect = pemeriksaan direktori di atasnya { $path } gagal: { $error }

journal.cli.sol.skills.path.overlap = jalur { $path } tumpang tindih dengan jurnal terlindungi

journal.cli.sol.skills.path.resolved.overlap = jalur direktori di atasnya hasil resolve { $path } tumpang tindih dengan jurnal terlindungi

journal.cli.sol.skills.payload.failed = { $solstone }: root muatan skill native tidak tersedia: { $detail }. Instal ulang { $solstone } dan { $core }.

journal.cli.sol.skills.payload.project = kesalahan: diharapkan skill proyek di { $path }

journal.cli.sol.skills.payload.umbrella = kesalahan: diharapkan skill induk bawaan di { $skill_file } ({ $path })

journal.cli.sol.skills.project.agent = kesalahan: { $agent_flag } { $agent } tidak didukung bersama { $project_flag }; gunakan { $all_option } atau { $claude_option }

journal.cli.sol.skills.project.agent.v2 = kesalahan: { $agent_flag } { $agent } tidak didukung bersama { $project_flag }; gunakan { $all_option }, { $claude_option }, atau { $agents_option }

journal.cli.sol.skills.project.missing = diharapkan skill proyek di { $path }

journal.cli.sol.skills.publish.rollback = publikasi skill gagal: { $error }; pemulihan gagal: { $restore }; jalur cadangan: { $path }

journal.cli.sol.skills.registry.unknown = registri instalasi tidak diketahui

journal.cli.sol.skills.remove.directory = menolak menghapus yang bukan direktori

journal.cli.sol.skills.remove.done = dikeluarkan { $agent } { $skill } -> { $path }

journal.cli.sol.skills.remove.retired = dikeluarkan { $agent } { $skill } (skill produk yang sudah dihentikan) -> { $path }

journal.cli.sol.skills.remove.stale = dikeluarkan { $agent } { $skill } (usang) -> { $path }

journal.cli.sol.skills.remove.symlink = menolak menghapus yang bukan tautan simbolis

journal.cli.sol.skills.replace.done = diganti { $agent } { $skill } -> { $path }

journal.cli.sol.skills.skip.absent = dilewati { $agent } { $skill } (tidak ada yang perlu dikeluarkan)

journal.cli.sol.skills.skip.all = tidak ada direktori konfigurasi agen pemrograman AI ditemukan — melewati pendaftaran skill

journal.cli.sol.skills.skip.config = dilewati { $agent } (direktori konfigurasi tidak ada di { $path })

journal.cli.sol.skills.status.absent = { $agent } { $skill } tidak terinstal

journal.cli.sol.skills.status.header = agen       skill                status

journal.cli.sol.skills.status.installed = { $agent } { $skill } terinstal

journal.cli.sol.skills.subcommand.invalid = { $skill_command }: kesalahan: subperintah { $command_name } tidak dikenal

journal.cli.sol.skills.subcommand.missing = { $skill_command }: kesalahan: subperintah tidak ada

journal.cli.sol.skills.symlink.unsupported = pembuatan tautan simbolis tidak didukung

journal.cli.sol.skills.target.ineligible = target tidak memenuhi syarat untuk instalasi

journal.cli.sol.skills.target.parent = target tidak memiliki direktori induk

journal.cli.sol.skills.target.preserved = jalur target tumpang tindih dengan jurnal terlindungi atau dipertahankan

journal.cli.sol.skills.tree.directory = pohon direktori skill memerlukan direktori biasa

journal.cli.sol.skills.tree.linked = entri tertaut tidak diizinkan di pohon direktori skill tingkat pengguna

journal.cli.sol.skills.tree.reference = referensi skill bawaan memerlukan direktori dengan { $skill_file } biasa

journal.cli.sol.skills.tree.special = entri khusus tidak diizinkan di pohon direktori skill tingkat pengguna

journal.cli.sol.skills.usage = Penggunaan: { $syntax }

journal.cli.sol.skills.warning.existing = peringatan { $agent } { $skill } -> { $path } (konten yang ada di target dipertahankan)

journal.cli.sol.skills.warning.retired = peringatan { $agent } { $skill } -> { $path } (tidak cocok dengan skill { $retired_skill } yang sudah dihentikan; konten yang ada di { $path } dipertahankan)

journal.cli.sol.skills.warning.stale = peringatan { $agent } { $skill } -> { $path } (konten yang ada di target usang dipertahankan)

journal.cli.sol.skills.warnings = Peringatan:

journal.cli.sol.speakers.attribute.segment.accumulated.voiceprints = { $line_break }Sidik suara terkumpul:

journal.cli.sol.speakers.attribute.segment.by.method = { $line_break }Berdasarkan metode:

journal.cli.sol.speakers.attribute.segment.embeddings = { $quantity ->
   *[other] { $spacing_2 }{ $entity_id }: { $embeddings } embedding
}

journal.cli.sol.speakers.attribute.segment.resolved = Terselesaikan:{ $spacing_2 }{ $resolved }

journal.cli.sol.speakers.attribute.segment.sentences = Kalimat:        { $count }

journal.cli.sol.speakers.attribute.segment.unmatched = Tidak cocok:    { $count }

journal.cli.sol.speakers.attribute.segment.wrote = { $line_break }Ditulis: { $path }

journal.cli.sol.speakers.backfill.completed.count = Jumlah selesai:       { $spacing_11 }{ $count }

journal.cli.sol.speakers.backfill.elapsed.s = Waktu berlalu:{ $spacing_19 }{ $elapsed } dtk

journal.cli.sol.speakers.backfill.error.count = Jumlah kesalahan: { $spacing_15 }{ $count }

journal.cli.sol.speakers.backfill.errors.and.more = { $spacing_2 }... dan { $count } lagi

journal.cli.sol.speakers.backfill.failure.detail = Detail kegagalan:    { $spacing_12 }{ $detail }

journal.cli.sol.speakers.backfill.failure.stage = Tahap kegagalan:    { $spacing_13 }{ $stage }

journal.cli.sol.speakers.backfill.last.seen.entities.seen = Entitas terlihat:{ $spacing_12 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.pending.by.entity = { $line_break }Menunggu per entitas:

journal.cli.sol.speakers.backfill.last.seen.rows.pending = Baris menunggu: { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.rows.written = Baris ditulis:  { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.speaker.label.files.read = File label pembicara dibaca: { $count }

journal.cli.sol.speakers.backfill.last.seen.voiceprint.rows.scanned = Baris sidik suara dipindai:{ $spacing_2 }{ $count }

journal.cli.sol.speakers.backfill.note.backfill.operation.has.immutable = Catatan: operasi pemrosesan yang tertinggal { $id } memiliki flag yang tidak dapat diubah.{ $line_break }Untuk melanjutkan dengan pengaturan yang kompatibel, coba:{ $line_break }{ $spacing_2 }{ $command } { $option_operation_id } { $id } { $option_commit }{ $line_break }

journal.cli.sol.speakers.backfill.operation.id = ID operasi:        { $spacing_14 }{ $op_id }

journal.cli.sol.speakers.backfill.pending.count = Jumlah menunggu:    { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.protected.skipped = Dilindungi (dilewati):    { $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.selected.for.backfill = Dipilih (yang tertinggal):  { $spacing_5 }{ $count }

journal.cli.sol.speakers.backfill.starting.speaker.attribution.backfill = Memulai pemrosesan yang tertinggal untuk atribusi pembicara...

journal.cli.sol.speakers.backfill.status = Status:      { $spacing_20 }{ $status }

journal.cli.sol.speakers.backfill.total.planned.count = Total direncanakan:       { $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.total.segments.scanned = Total segmen dipindai:       { $spacing_4 }{ $count }

journal.cli.sol.speakers.bootstrap.bootstrapping.voiceprints.from.single.speaker = Melakukan bootstrap sidik suara dari segmen satu pembicara...

journal.cli.sol.speakers.bootstrap.stats.embeddings.saved = Embedding disimpan: { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.duplicate = Embedding dilewati (duplikat): { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.owner = Embedding dilewati (pemilik): { $count }

journal.cli.sol.speakers.bootstrap.stats.entities.created = Entitas dibuat: { $count }

journal.cli.sol.speakers.bootstrap.stats.segments.scanned = Segmen dipindai: { $count }

journal.cli.sol.speakers.bootstrap.stats.single.speaker.segments = Segmen satu pembicara: { $count }

journal.cli.sol.speakers.bootstrap.stats.top.speakers.by.embedding.count = Pembicara teratas berdasarkan jumlah embedding:

journal.cli.sol.speakers.bootstrap.stats.unique.speakers = Pembicara unik: { $count }

journal.cli.sol.speakers.build.from.tags.guidance = Panduan: { $guidance }

journal.cli.sol.speakers.build.from.tags.manual.tags = Tag manual: { $tags }

journal.cli.sol.speakers.build.from.tags.next.step = Langkah berikutnya: { $step }

journal.cli.sol.speakers.build.from.tags.observed = Terdeteksi: { $observed }

journal.cli.sol.speakers.build.from.tags.owner.centroid.already.confirmed = Sentroid pemilik sudah dikonfirmasi.

journal.cli.sol.speakers.build.from.tags.owner.centroid.confirmed.from.manual = Sentroid pemilik dikonfirmasi dari tag manual (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.build.from.tags.owner.manual.tags.are.not = Tag manual pemilik belum siap.

journal.cli.sol.speakers.build.from.tags.reason = Alasan: { $reason }

journal.cli.sol.speakers.build.from.tags.threshold = Ambang: { $threshold }

journal.cli.sol.speakers.confirm.owner.review.error.owner.voice.candidates.must = kesalahan: Kandidat suara pemilik harus dikonfirmasi di browser.{ $line_break }Tinjau dan konfirmasi di { $review_entry }

journal.cli.sol.speakers.correct.line.corrected = Dikoreksi { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }: { $new_speaker }

journal.cli.sol.speakers.day.segments.showing.of.segments.limit = { $quantity ->
   *[other] Menampilkan { $shown } dari { $total } segmen (batas { $limit })
}

journal.cli.sol.speakers.discover.cluster.samples.across.segments = { $quantity ->
   *[other] { $segments_quantity ->
       *[other] { $spacing_2 }Kelompok { $cluster }: { $samples } sampel di { $segments } segmen
    }
}

journal.cli.sol.speakers.discover.found.unknown.speaker.cluster.s = { $quantity ->
   *[other] Ditemukan { $clusters } kelompok pembicara tidak dikenal:{ $line_break }
}

journal.cli.sol.speakers.discover.no.recurring.unknown.speakers.found = Tidak ada pembicara tidak dikenal yang berulang ditemukan.

journal.cli.sol.speakers.discover.sid = { $spacing_4 }- { $day }/{ $stream }/{ $segment } sid={ $sentence_id }: { $text }

journal.cli.sol.speakers.discovery.error.try.again = coba lagi

journal.cli.sol.speakers.discovery.warnings.warning = Peringatan: { $reason_code }: { $message }

journal.cli.sol.speakers.discovery.warnings.warning.count = Peringatan: { $reason_code }: { $message } count={ $count }

journal.cli.sol.speakers.errors.errors = { $line_break }Kesalahan ({ $count }):

journal.cli.sol.speakers.follow.backfill.backfill.in.progress.status.completed = Pemrosesan yang tertinggal sedang berlangsung: status={ $status_kind }, completed={ $completed }/{ $total }, pending={ $pending }

journal.cli.sol.speakers.follow.backfill.backfill.not.completed.status.to = { $line_break }Pemrosesan yang tertinggal tidak selesai (status: { $status_kind }).{ $line_break }Untuk memeriksa status:{ $line_break }{ $spacing_2 }{ $command_1 } { $operation_id }{ $line_break }Untuk melanjutkan:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.follow.repair.start.repair.in.progress.segments.repaired = Perbaikan sedang berlangsung, segmen diperbaiki sejauh ini: { $count }

journal.cli.sol.speakers.follow.repair.start.repair.running = Perbaikan berjalan: { $operation_id }

journal.cli.sol.speakers.identify.error.inspect.operations.with.solstone.call = Periksa operasi dengan: { $command }

journal.cli.sol.speakers.identify.error.inspect.this.operation.with.solstone = Periksa operasi ini dengan: { $command } { $operation_id }

journal.cli.sol.speakers.identify.error.retry.with.the.same.request = Coba lagi dengan { $option_request_id } { $request_id } yang sama.

journal.cli.sol.speakers.identify.name.required.usage = Penggunaan: { $command } { $syntax }{ $line_break }Coba '{ $help_command }' untuk bantuan.{ $line_break }{ $box_left } Kesalahan { $box_top }{ $line_break }{ $box_edge } Nilai tidak valid: nama atau { $entity_option } wajib diisi{ $box_padding }{ $box_edge }{ $line_break }{ $box_bottom }{ $line_break }

journal.cli.sol.speakers.parse.stream.layout.option.error.invalid.value.for.stream = Kesalahan: nilai tidak valid untuk { $option_stream_layout }

journal.cli.sol.speakers.presence.candidate.meeting.unvoiced.screen.meeting.days.voice.no = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.meeting.voiced.screen.meeting.days.voice.yes = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.candidate.mention.unvoiced.setting.speakers.voice.no = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.mention.voiced.setting.speakers.voice.yes = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.cluster.statements.segments.conversations = { $quantity ->
   *[other] { $segments_quantity ->
       *[other] { $conversations_quantity ->
           *[other] Kelompok { $cluster }: { $statements } ucapan, { $segments } segmen, { $conversations } percakapan
        }
    }
}

journal.cli.sol.speakers.presence.cluster.was.not.found.run = Kelompok { $cluster_id } tidak ditemukan.{ $line_break }Jalankan '{ $command }' untuk menghasilkan ID kelompok yang valid.{ $line_break }

journal.cli.sol.speakers.presence.co.presence = { $line_break }Kehadiran bersama:

journal.cli.sol.speakers.presence.evidence.complete = Bukti: lengkap

journal.cli.sol.speakers.presence.evidence.gap.s = { $quantity ->
   *[other] Bukti: { $gaps } bagian yang kosong
}

journal.cli.sol.speakers.presence.mentions = { $line_break }Penyebutan:

journal.cli.sol.speakers.presence.no.candidate.entities.found = Tidak ada entitas kandidat ditemukan.

journal.cli.sol.speakers.propagate.applied.applied.statements.in.segments = { $quantity ->
   *[other] { $segment_count_quantity ->
       *[other] Diterapkan: { $statement_count } ucapan di { $segment_count } segmen
    }
}

journal.cli.sol.speakers.propagate.errors = { $line_break }Kesalahan:

journal.cli.sol.speakers.propagate.nothing.else.would.change = Tidak ada lagi yang akan berubah.

journal.cli.sol.speakers.propagate.reverse.with.solstone.call.commit = Balikkan dengan: { $command } { $operation } { $old_speaker } { $new_speaker } { $option_commit }

journal.cli.sol.speakers.propagate.would.change.would.change.statements.in.segments = { $quantity ->
   *[other] { $segment_count_quantity ->
       *[other] Akan mengubah: { $statement_count } ucapan di { $segment_count } segmen
    }
}

journal.cli.sol.speakers.rebuild.owner.guidance = Panduan: { $step }

journal.cli.sol.speakers.rebuild.owner.next.step = Langkah berikutnya: { $next_step }

journal.cli.sol.speakers.rebuild.owner.override.applied.true = Opsi timpa diterapkan: true

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuild.did.not = Pembangunan ulang sentroid pemilik tidak menulis apa pun.

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuilt.principal.cluster = Sentroid pemilik dibangun ulang (principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.rebuild.owner.owner.centroid.unchanged.evidence.already = Sentroid pemilik tidak berubah; bukti sudah cocok.

journal.cli.sol.speakers.reject.owner.error.version.is.required = Kesalahan: { $option_version } wajib diisi.

journal.cli.sol.speakers.repair.check.status.advice.to.check.status.solstone.call = { $line_break }Untuk memeriksa status:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.dry.run.complete = Selesai:  { $spacing_2 }{ $complete }

journal.cli.sol.speakers.repair.dry.run.entities.with.voiceprints.to.remove = { $line_break }Entitas dengan sidik suara yang akan dikeluarkan: { $entities }

journal.cli.sol.speakers.repair.dry.run.gaps.detected = { $line_break }Bagian yang kosong terdeteksi ({ $gaps }):

journal.cli.sol.speakers.repair.dry.run.mode.dry.run = Mode: { $spacing_6 }simulasi

journal.cli.sol.speakers.repair.dry.run.rows = { $quantity ->
   *[other] { $spacing_2 }- { $id } ({ $rows } baris)
}

journal.cli.sol.speakers.repair.dry.run.segments.to.repair = { $line_break }Segmen yang akan diperbaiki: { $segments }

journal.cli.sol.speakers.repair.in.progress.status.advice = { $line_break }Perbaikan mungkin masih berjalan di jurnal. Jangan mulai perbaikan lain.{ $line_break }Untuk memeriksa status:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.refused.run.again = setelah itu diperbaiki, jalankan perbaikan lagi.

journal.cli.sol.speakers.repair.starting.speaker.contamination.repair = Memulai perbaikan kontaminasi suara pembicara...

journal.cli.sol.speakers.repair.status.clean = Bersih:{ $spacing_5 }{ $clean }

journal.cli.sol.speakers.repair.status.last.failure = Kegagalan terakhir: { $stage } ({ $code })

journal.cli.sol.speakers.repair.status.left.older.transcript = { $quantity ->
   *[other] dibiarkan apa adanya: { $count } segmen yang di dalamnya jawaban Anda tentang siapa yang berbicara berasal dari transkrip sebelumnya
}

journal.cli.sol.speakers.repair.status.left.recording.unusable = { $quantity ->
   *[other] dibiarkan apa adanya: { $count } segmen dengan file, atau pilihan sebelumnya tentang siapa yang dimaksud oleh suatu nama, yang tidak dapat digunakan
}

journal.cli.sol.speakers.repair.status.left.rerun = menjalankan perbaikan lagi tidak akan mengubah ini. log jurnal Anda menyebutkan masing-masing beserta alasannya.

journal.cli.sol.speakers.repair.status.left.samples.unusable = { $quantity ->
   *[other] dibiarkan apa adanya: { $count } file sidik suara yang tidak dapat diubah oleh perbaikan
}

journal.cli.sol.speakers.repair.status.segments.repaired = Segmen diperbaiki: { $count }

journal.cli.sol.speakers.repair.status.status = Status: { $spacing_4 }{ $status }

journal.cli.sol.speakers.repair.stopped.advice.to.resume.solstone.call.speakers = { $line_break }Untuk melanjutkan:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.report.only = HANYA LAPORAN — sertakan { $option_commit } untuk menyimpan.{ $line_break }

journal.cli.sol.speakers.resolve.names.ambiguous = { $line_break }Ambigu ({ $count }):

journal.cli.sol.speakers.resolve.names.auto.merged = { $line_break }Digabung otomatis ({ $count }):

journal.cli.sol.speakers.resolve.names.entities.with.voiceprints = Entitas dengan sidik suara: { $count }

journal.cli.sol.speakers.resolve.names.high.similarity.pairs = Pasangan kemiripan tinggi: { $count }

journal.cli.sol.speakers.resolve.names.kept.separate = { $line_break }dilewati karena Anda memilih untuk membiarkan mereka terpisah ({ $count }):

journal.cli.sol.speakers.resolve.names.merging.name.variants.can.t = Menggabungkan varian nama tidak dapat diurungkan. Tinjau laporan tanpa { $option_commit }, lalu, setelah pemilik menyetujui, jalankan lagi dengan { $option_commit } { $option_yes }.

journal.cli.sol.speakers.resolve.names.pairs.compared = Pasangan dibandingkan: { $count }

journal.cli.sol.speakers.resolve.names.resolving.speaker.name.variants = Menyelesaikan varian nama pembicara...

journal.cli.sol.speakers.seed.from.imports.seeding.voiceprints.from.import.segments = Mengisi awal sidik suara dari segmen impor...

journal.cli.sol.speakers.seed.from.imports.segments.with.speakers = Segmen dengan pembicara: { $count }

journal.cli.sol.speakers.seed.from.imports.speakers.by.embedding.count = Pembicara berdasarkan jumlah embedding:

journal.cli.sol.speakers.seed.from.imports.unmatched.speakers = { $line_break }Pembicara tidak cocok ({ $count }):

journal.cli.sol.speakers.sentences.sentences.for = Kalimat untuk { $day }/{ $stream }/{ $segment }/{ $source }:

journal.cli.sol.speakers.tag.owner.owner.sentence.already.tagged = Kalimat pemilik sudah ditandai: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.tagged.owner.sentence = Kalimat pemilik ditandai: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.voice.saved.updating = suara Anda sudah disimpan. jurnal Anda saat ini sedang memberi label ulang percakapan sebelumnya dari semua bulan.

journal.cli.sol.speakers.tag.owner.voice.saved.waiting = suara Anda sudah disimpan. percakapan sebelumnya akan diperbarui dalam satu hari.

journal.cli.sol.speakers.tag.owner.voice.unsaved = suara Anda belum disimpan. jalankan { $command } untuk melihat alasannya.

journal.cli.sol.speakers.wipe.couldn.t.erase.now.it = tidak dapat dihapus permanen sekarang; menunggu di tong sampah

journal.cli.sol.speakers.wipe.erase.needs.commit = { $option_erase } memerlukan { $option_commit }

journal.cli.sol.speakers.wipe.erased.erased = dihapus permanen

journal.cli.sol.speakers.wipe.files.b = { $quantity ->
   *[other] { $label }: { $files } file ({ $bytes } B)
}

journal.cli.sol.speakers.wipe.in.the.trash = di tong sampah

journal.cli.sol.speakers.wipe.in.the.trash.erases = di tong sampah; akan dihapus permanen { $day }

journal.cli.sol.speakers.wipe.total.files.b = { $quantity ->
   *[other] total{ $spacing_14 }: { $files } file ({ $bytes } B)
}

journal.cli.sol.unsupported = Perintah native { $solstone_name } tidak didukung.

journal.cli.sol.update.argument.automatic.conflict = { $automatic_flag } dan { $unattended_flag } hanya dapat digabungkan dengan { $json_flag }

journal.cli.sol.update.argument.automatic.missing = { $automatic_flag } memerlukan { $automatic_values }

journal.cli.sol.update.argument.automatic.value = { $automatic_flag } menerima { $automatic_values }, bukan '{ $value }'

journal.cli.sol.update.argument.lane.missing = { $lane_flag } memerlukan nilai

journal.cli.sol.update.argument.lane.utf8 = { $lane_flag } harus berupa { $encoding } yang valid

journal.cli.sol.update.argument.lane.value = opsi rilis '{ $lane }' tidak valid; pilih { $lane_values }

journal.cli.sol.update.argument.mode.conflict.v2 = pilih salah satu dari { $check_flag }, { $hold_flag }, atau { $unhold_flag }

journal.cli.sol.update.argument.unknown = flag tidak dikenal: { $flag }

journal.cli.sol.update.argument.utf8 = argumen harus berupa { $encoding } yang valid

journal.cli.sol.update.argument.version.conflict = { $version_flag } tidak dapat digabungkan dengan { $check_flag }, { $hold_flag }, atau { $unhold_flag }

journal.cli.sol.update.argument.version.format = format versi '{ $version }' tidak valid; harus berupa { $version_format } atau { $revision_format }

journal.cli.sol.update.argument.version.missing = { $version_flag } memerlukan nilai

journal.cli.sol.update.argument.version.numeric = format versi '{ $version }' tidak valid; komponen harus berupa angka

journal.cli.sol.update.argument.version.revision = revisi platform tidak valid dalam '{ $version }'; revisi harus berupa digit angka

journal.cli.sol.update.argument.version.utf8 = { $version_flag } harus berupa { $encoding } yang valid

journal.cli.sol.update.argument.yes.conflict = { $yes_flag } tidak dapat digabungkan dengan { $check_flag }, { $hold_flag }, atau { $unhold_flag }

journal.cli.sol.update.automatic.choice = tidak dapat menyimpan pilihan Anda.

journal.cli.sol.update.automatic.home = tidak dapat menemukan direktori data Anda.

journal.cli.sol.update.automatic.ineligible = instalasi ini tidak dapat memperbarui dirinya sendiri. pembaruan otomatis berfungsi pada instalasi dari { $install_url }.

journal.cli.sol.update.automatic.ineligible.generic = instalasi ini tidak dapat memperbarui dirinya sendiri.

journal.cli.sol.update.automatic.linux = { $automatic_command } berfungsi pada linux.

journal.cli.sol.update.automatic.mixed = pembaruan otomatis tidak tersedia jika hanya sebagian { $brand } yang diinstal sebagai paket sistem. untuk memperbarui, jalankan { $update_command }.

journal.cli.sol.update.automatic.off = pembaruan otomatis nonaktif. untuk memperbarui, jalankan { $update_command }.

journal.cli.sol.update.automatic.on = pembaruan otomatis aktif. jurnal Anda tidak pernah dimulai ulang sendiri; versi baru mulai berjalan saat jurnal dimulai ulang berikutnya.

journal.cli.sol.update.automatic.package.add = diinstal dari paket. untuk mendapatkan pembaruan melalui pembaru sistem Anda, tambahkan repositori { $brand }: { $package_url }

journal.cli.sol.update.automatic.prefix = nama direktori instalasi tidak dapat dimasukkan ke dalam file layanan.

journal.cli.sol.update.automatic.run = { $result ->
    [up-to-date] pembaruan otomatis: terkini
    [installed] pembaruan otomatis: versi baru diinstal
    [off] pembaruan otomatis: pembaruan otomatis nonaktif
    [paused] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil
    [held] pembaruan otomatis: pembaruan ditahan
    [hold-unknown] pembaruan otomatis: penahanan pembaruan tidak dapat dibaca
    [offline] pembaruan otomatis: tidak dapat terhubung ke layanan pembaruan
    [metered] pembaruan otomatis: menunggu koneksi yang tidak terukur
    [waiting-for-signed-installer] pembaruan otomatis: menunggu rilis berikutnya
    [busy] pembaruan otomatis: pembaruan lain sedang berjalan
    [not-eligible] pembaruan otomatis: instalasi ini tidak dapat memperbarui dirinya sendiri
   *[failed] pembaruan otomatis: pembaruan tidak berhasil ({ $code })
}

journal.cli.sol.update.automatic.session = tidak dapat menyiapkan pemeriksaan pembaruan harian. sesi systemd akun Anda mungkin tidak berjalan.

journal.cli.sol.update.automatic.status = { $choice ->
    [on] pembaruan otomatis: aktif
    [off] pembaruan otomatis: nonaktif
    [unasked] pembaruan otomatis: belum diaktifkan
   *[paused] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil
}

journal.cli.sol.update.automatic.status.checked = { $choice ->
    [on] pembaruan otomatis: aktif · terakhir diperiksa { $date }
    [off] pembaruan otomatis: nonaktif · terakhir diperiksa { $date }
    [unasked] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date }
   *[paused] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date }
}

journal.cli.sol.update.automatic.status.off.result = { $result ->
    [up-to-date] pembaruan otomatis: nonaktif · terkini
    [installed] pembaruan otomatis: nonaktif · versi baru diinstal
    [off] pembaruan otomatis: nonaktif · pembaruan otomatis nonaktif
    [paused] pembaruan otomatis: nonaktif · berhenti setelah dua percobaan yang tidak berhasil
    [held] pembaruan otomatis: nonaktif · pembaruan ditahan
    [hold-unknown] pembaruan otomatis: nonaktif · penahanan pembaruan tidak dapat dibaca
    [offline] pembaruan otomatis: nonaktif · tidak dapat terhubung ke layanan pembaruan
    [metered] pembaruan otomatis: nonaktif · menunggu koneksi yang tidak terukur
    [waiting-for-signed-installer] pembaruan otomatis: nonaktif · menunggu rilis berikutnya
    [busy] pembaruan otomatis: nonaktif · pembaruan lain sedang berjalan
    [not-eligible] pembaruan otomatis: nonaktif · instalasi ini tidak dapat memperbarui dirinya sendiri
   *[failed] pembaruan otomatis: nonaktif · pembaruan tidak berhasil ({ $code })
}

journal.cli.sol.update.automatic.status.off.result.checked = { $result ->
    [up-to-date] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · terkini
    [installed] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · versi baru diinstal
    [off] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · pembaruan otomatis nonaktif
    [paused] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · berhenti setelah dua percobaan yang tidak berhasil
    [held] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · pembaruan ditahan
    [hold-unknown] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · penahanan pembaruan tidak dapat dibaca
    [offline] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · tidak dapat terhubung ke layanan pembaruan
    [metered] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · menunggu koneksi yang tidak terukur
    [waiting-for-signed-installer] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · menunggu rilis berikutnya
    [busy] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · pembaruan lain sedang berjalan
    [not-eligible] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · instalasi ini tidak dapat memperbarui dirinya sendiri
   *[failed] pembaruan otomatis: nonaktif · terakhir diperiksa { $date } · pembaruan tidak berhasil ({ $code })
}

journal.cli.sol.update.automatic.status.on.result = { $result ->
    [up-to-date] pembaruan otomatis: aktif · terkini
    [installed] pembaruan otomatis: aktif · versi baru diinstal
    [off] pembaruan otomatis: aktif · pembaruan otomatis nonaktif
    [paused] pembaruan otomatis: aktif · berhenti setelah dua percobaan yang tidak berhasil
    [held] pembaruan otomatis: aktif · pembaruan ditahan
    [hold-unknown] pembaruan otomatis: aktif · penahanan pembaruan tidak dapat dibaca
    [offline] pembaruan otomatis: aktif · tidak dapat terhubung ke layanan pembaruan
    [metered] pembaruan otomatis: aktif · menunggu koneksi yang tidak terukur
    [waiting-for-signed-installer] pembaruan otomatis: aktif · menunggu rilis berikutnya
    [busy] pembaruan otomatis: aktif · pembaruan lain sedang berjalan
    [not-eligible] pembaruan otomatis: aktif · instalasi ini tidak dapat memperbarui dirinya sendiri
   *[failed] pembaruan otomatis: aktif · pembaruan tidak berhasil ({ $code })
}

journal.cli.sol.update.automatic.status.on.result.checked = { $result ->
    [up-to-date] pembaruan otomatis: aktif · terakhir diperiksa { $date } · terkini
    [installed] pembaruan otomatis: aktif · terakhir diperiksa { $date } · versi baru diinstal
    [off] pembaruan otomatis: aktif · terakhir diperiksa { $date } · pembaruan otomatis nonaktif
    [paused] pembaruan otomatis: aktif · terakhir diperiksa { $date } · berhenti setelah dua percobaan yang tidak berhasil
    [held] pembaruan otomatis: aktif · terakhir diperiksa { $date } · pembaruan ditahan
    [hold-unknown] pembaruan otomatis: aktif · terakhir diperiksa { $date } · penahanan pembaruan tidak dapat dibaca
    [offline] pembaruan otomatis: aktif · terakhir diperiksa { $date } · tidak dapat terhubung ke layanan pembaruan
    [metered] pembaruan otomatis: aktif · terakhir diperiksa { $date } · menunggu koneksi yang tidak terukur
    [waiting-for-signed-installer] pembaruan otomatis: aktif · terakhir diperiksa { $date } · menunggu rilis berikutnya
    [busy] pembaruan otomatis: aktif · terakhir diperiksa { $date } · pembaruan lain sedang berjalan
    [not-eligible] pembaruan otomatis: aktif · terakhir diperiksa { $date } · instalasi ini tidak dapat memperbarui dirinya sendiri
   *[failed] pembaruan otomatis: aktif · terakhir diperiksa { $date } · pembaruan tidak berhasil ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result = { $result ->
    [up-to-date] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terkini
    [installed] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · versi baru diinstal
    [off] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · pembaruan otomatis nonaktif
    [paused] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · berhenti setelah dua percobaan yang tidak berhasil
    [held] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · pembaruan ditahan
    [hold-unknown] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · penahanan pembaruan tidak dapat dibaca
    [offline] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · tidak dapat terhubung ke layanan pembaruan
    [metered] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · menunggu koneksi yang tidak terukur
    [waiting-for-signed-installer] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · menunggu rilis berikutnya
    [busy] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · pembaruan lain sedang berjalan
    [not-eligible] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · instalasi ini tidak dapat memperbarui dirinya sendiri
   *[failed] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · pembaruan tidak berhasil ({ $code })
}

journal.cli.sol.update.automatic.status.paused.result.checked = { $result ->
    [up-to-date] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · terkini
    [installed] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · versi baru diinstal
    [off] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · pembaruan otomatis nonaktif
    [paused] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · berhenti setelah dua percobaan yang tidak berhasil
    [held] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · pembaruan ditahan
    [hold-unknown] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · penahanan pembaruan tidak dapat dibaca
    [offline] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · tidak dapat terhubung ke layanan pembaruan
    [metered] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · menunggu koneksi yang tidak terukur
    [waiting-for-signed-installer] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · menunggu rilis berikutnya
    [busy] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · pembaruan lain sedang berjalan
    [not-eligible] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · instalasi ini tidak dapat memperbarui dirinya sendiri
   *[failed] pembaruan otomatis: berhenti setelah dua percobaan yang tidak berhasil · terakhir diperiksa { $date } · pembaruan tidak berhasil ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result = { $result ->
    [up-to-date] pembaruan otomatis: belum diaktifkan · terkini
    [installed] pembaruan otomatis: belum diaktifkan · versi baru diinstal
    [off] pembaruan otomatis: belum diaktifkan · pembaruan otomatis nonaktif
    [paused] pembaruan otomatis: belum diaktifkan · berhenti setelah dua percobaan yang tidak berhasil
    [held] pembaruan otomatis: belum diaktifkan · pembaruan ditahan
    [hold-unknown] pembaruan otomatis: belum diaktifkan · penahanan pembaruan tidak dapat dibaca
    [offline] pembaruan otomatis: belum diaktifkan · tidak dapat terhubung ke layanan pembaruan
    [metered] pembaruan otomatis: belum diaktifkan · menunggu koneksi yang tidak terukur
    [waiting-for-signed-installer] pembaruan otomatis: belum diaktifkan · menunggu rilis berikutnya
    [busy] pembaruan otomatis: belum diaktifkan · pembaruan lain sedang berjalan
    [not-eligible] pembaruan otomatis: belum diaktifkan · instalasi ini tidak dapat memperbarui dirinya sendiri
   *[failed] pembaruan otomatis: belum diaktifkan · pembaruan tidak berhasil ({ $code })
}

journal.cli.sol.update.automatic.status.unasked.result.checked = { $result ->
    [up-to-date] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · terkini
    [installed] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · versi baru diinstal
    [off] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · pembaruan otomatis nonaktif
    [paused] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · berhenti setelah dua percobaan yang tidak berhasil
    [held] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · pembaruan ditahan
    [hold-unknown] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · penahanan pembaruan tidak dapat dibaca
    [offline] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · tidak dapat terhubung ke layanan pembaruan
    [metered] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · menunggu koneksi yang tidak terukur
    [waiting-for-signed-installer] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · menunggu rilis berikutnya
    [busy] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · pembaruan lain sedang berjalan
    [not-eligible] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · instalasi ini tidak dapat memperbarui dirinya sendiri
   *[failed] pembaruan otomatis: belum diaktifkan · terakhir diperiksa { $date } · pembaruan tidak berhasil ({ $code })
}

journal.cli.sol.update.catalogue.download = tidak dapat mengambil katalog rilis.

journal.cli.sol.update.catalogue.key = kunci rilis dalam build ini tidak dapat dibaca.

journal.cli.sol.update.catalogue.lane = opsi rilis tidak dikenal: { $lane }

journal.cli.sol.update.catalogue.latest = penanda rilis terbaru berformat salah.

journal.cli.sol.update.catalogue.pin = katalog rilis menyebutkan kunci rilis yang berbeda.

journal.cli.sol.update.catalogue.release = katalog rilis tidak cocok dengan rilis yang diminta.

journal.cli.sol.update.catalogue.schema.bad.catalogue.revision = katalog rilis tidak valid: revisi katalog tidak valid.

journal.cli.sol.update.catalogue.schema.bad.desktop.version = katalog rilis tidak valid: versi desktop tidak valid.

journal.cli.sol.update.catalogue.schema.bad.installer = katalog rilis tidak valid: penginstal tidak valid.

journal.cli.sol.update.catalogue.schema.bad.version = katalog rilis tidak valid: versi tidak valid.

journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema = katalog rilis tidak valid: penginstal berada dalam skema yang tidak didukung.

journal.cli.sol.update.catalogue.schema.key.id = katalog rilis tidak valid: ID kunci.

journal.cli.sol.update.catalogue.schema.no.journal.version = katalog rilis tidak valid: tidak ada versi jurnal.

journal.cli.sol.update.catalogue.schema.no.version = katalog rilis tidak valid: tidak ada versi.

journal.cli.sol.update.catalogue.schema.not.json = katalog rilis tidak valid: bukan JSON.

journal.cli.sol.update.catalogue.schema.unsupported.protocol = katalog rilis tidak valid: protokol tidak didukung.

journal.cli.sol.update.catalogue.schema.unsupported.schema = katalog rilis tidak valid: skema tidak didukung.

journal.cli.sol.update.catalogue.signature = katalog rilis tidak lolos pemeriksaan tanda tangannya.

journal.cli.sol.update.catalogue.version = versi platform yang diminta tidak valid.

journal.cli.sol.update.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }perbarui jurnal dan aplikasi { $brand } yang terinstal.{ $line_break }{ $line_break }opsi:{ $line_break }{ $indent_2 }{ $check_option }{ $gap_6 }periksa apakah pembaruan tersedia tanpa mengubah apa pun{ $line_break }{ $indent_2 }{ $json_option }{ $gap_7 }keluarkan output sebagai JSON{ $line_break }{ $indent_2 }{ $lane_option }{ $gap_7 }opsi rilis yang diikuti ({ $lane_values }){ $line_break }{ $indent_2 }{ $version_option }{ $gap_4 }versi target tertentu untuk diinstal{ $line_break }{ $indent_2 }{ $hold_option }{ $gap_7 }tahan pembaruan agar pembaruan berikutnya tidak menginstalnya{ $line_break }{ $indent_2 }{ $unhold_option }{ $gap_5 }lepaskan penahanan pembaruan{ $line_break }{ $indent_2 }{ $yes_option }{ $gap_8 }terima pertanyaan pembaruan tanpa interaksi{ $line_break }{ $indent_2 }{ $automatic_option }{ $gap_2 }{ $automatic_values }: apakah jurnal Anda memperbarui dirinya sendiri sekali sehari{ $line_break }{ $indent_2 }{ $help_option }{ $gap_7 }tampilkan pesan bantuan ini

journal.cli.sol.update.receipt.claimed.twice = komponen { $component } diklaim oleh bukti berbasis direktori dan bukti paket

journal.cli.sol.update.receipt.duplicate.roles = komponen jurnal dan CLI sama-sama tercatat

journal.cli.sol.update.receipt.incomplete = bukti instalasi tidak lengkap atau tidak didukung. gunakan penginstal asli untuk memulihkannya.

journal.cli.sol.update.receipt.key.duplicate = kunci duplikat { $key }

journal.cli.sol.update.receipt.key.outside = kunci di luar bagian

journal.cli.sol.update.receipt.line.invalid = baris berformat salah: { $line }

journal.cli.sol.update.receipt.line.pair = bukan key=value

journal.cli.sol.update.receipt.native.file = { $receipt_file } native bukan file biasa

journal.cli.sol.update.receipt.native.malformed = { $receipt_file } native berformat salah: { $detail }

journal.cli.sol.update.receipt.native.route = rute bukti native harus berupa tree

journal.cli.sol.update.receipt.native.schema = { $schema_field } bukti native harus 1

journal.cli.sol.update.receipt.native.version = versi terinstal tidak cocok dengan { $journal_field } bukti

journal.cli.sol.update.receipt.package.file = { $config_file } paket bukan file biasa

journal.cli.sol.update.receipt.package.malformed = { $config_file } paket berformat salah: { $detail }

journal.cli.sol.update.receipt.section.duplicate = bagian duplikat [{ $section }]

journal.cli.sol.update.receipt.section.key.duplicate = kunci duplikat { $key } di bagian [{ $section }]

journal.cli.sol.update.receipt.section.unclosed = header bagian belum ditutup

journal.cli.sol.update.receipt.section.unknown = bagian tidak dikenali di { $config_file }: { $section }

journal.cli.sol.update.receipt.unrecorded = jurnal ini diinstal dari paket tanpa penginstal { $brand }, jadi { $update_command } belum dapat memperbaruinya. jalankan { $install_command } sekali. perintah itu mencocokkan file yang terinstal dengan rilis yang ditandatangani, dan { $update_command } akan memperbaruinya setelah itu.

journal.cli.sol.update.receipt.user.file = { $config_file } tingkat pengguna bukan file biasa

journal.cli.sol.update.receipt.user.malformed = { $config_file } tingkat pengguna berformat salah: { $detail }

journal.cli.sol.update.report.available = pembaruan tersedia.

journal.cli.sol.update.report.available.package.add = pembaruan tersedia. diinstal dari paket. untuk mendapatkan pembaruan melalui pembaru sistem Anda, tambahkan repositori { $brand }: { $package_url }

journal.cli.sol.update.report.available.package.configured = pembaruan tersedia. diinstal dari paket. pembaruan datang melalui pembaru sistem Anda.

journal.cli.sol.update.report.catalogue.invalid = metadata rilis yang dipilih tidak valid.

journal.cli.sol.update.report.checkout = salinan ini adalah checkout Git kode sumber. instal jurnal versi rilis untuk memperbaruinya.

journal.cli.sol.update.report.current = jurnal Anda sudah terkini.

journal.cli.sol.update.report.current.package.add = jurnal Anda sudah terkini. diinstal dari paket. untuk mendapatkan pembaruan melalui pembaru sistem Anda, tambahkan repositori { $brand }: { $package_url }

journal.cli.sol.update.report.current.package.configured = jurnal Anda sudah terkini. diinstal dari paket. pembaruan datang melalui pembaru sistem Anda.

journal.cli.sol.update.report.held = pembaruan ditahan. jalankan { $unhold_command } untuk melepaskannya.

journal.cli.sol.update.report.hold.changed = penahanan pembaruan tidak dapat dibaca. tidak ada yang diubah.

journal.cli.sol.update.report.hold.off = pembaruan tidak lagi ditahan.

journal.cli.sol.update.report.hold.on = pembaruan ditahan.

journal.cli.sol.update.report.hold.save = tidak dapat menyimpan penahanan pembaruan. periksa izin direktori data Anda.

journal.cli.sol.update.report.hold.unreadable = penahanan pembaruan tidak dapat dibaca.

journal.cli.sol.update.report.install.directory = direktori instalasi tidak dapat diidentifikasi.

journal.cli.sol.update.report.installer.arguments = argumen penginstal tidak valid.

journal.cli.sol.update.report.installer.failed = instalasi tidak berhasil. gunakan penginstal asli untuk memulihkan.

journal.cli.sol.update.report.installer.fetch = tidak dapat mengambil penginstal.

journal.cli.sol.update.report.installer.run = tidak dapat menjalankan penginstal.

journal.cli.sol.update.report.installer.tookover = jurnal Anda diperbarui. sekarang jurnal diperbarui dengan penginstal { $brand }, dari tempatnya saat ini.

journal.cli.sol.update.report.installer.updated = jurnal Anda diperbarui.

journal.cli.sol.update.report.linux = { $update_command } tersedia di linux.

journal.cli.sol.update.report.mode = mode ini bukan pembaruan.

journal.cli.sol.update.report.owner.unknown = tidak dapat mengidentifikasi cara salinan { $brand } ini diinstal. gunakan penginstal yang menginstalnya untuk memperbaruinya.

journal.cli.sol.update.report.unknown = status pembaruan tidak diketahui.

journal.cli.sol.update.summary.failure = { $code }: { $message }

journal.cli.sol.update.summary.hold.held = penahanan: ditahan

journal.cli.sol.update.summary.hold.unheld = penahanan: tidak ditahan

journal.cli.sol.update.summary.hold.unknown = penahanan: tidak diketahui

journal.cli.sol.update.summary.journal = jurnal: { $value }

journal.cli.sol.update.summary.lane = opsi: { $value }

journal.cli.sol.update.summary.platform = platform: { $value }

journal.cli.sol.update.summary.route = rute: { $value }

journal.cli.sol.update.summary.target = tersedia: { $available } (jurnal { $journal })

journal.cli.sol.usage = Penggunaan: { $syntax }

journal.cli.top.crashed.attempts = { $name } (percobaan: { $attempts })

journal.cli.top.crashed.crashed = { $name } (Berhenti mendadak; percobaan: { $attempts })

journal.cli.top.crashed.heading.attention = Layanan yang perlu perhatian:

journal.cli.top.crashed.heading.crashed = Berhenti mendadak:

journal.cli.top.crashed.retrying = { $name } (Mencoba lagi; percobaan: { $attempts })

journal.cli.top.error.apply = penerapan terminal gagal: { $detail }

journal.cli.top.error.journal.config = konfigurasi jurnal: { $detail }

journal.cli.top.error.screen = masuk layar terminal gagal: { $detail }

journal.cli.top.error.stdin.not.tty = stdin bukan terminal

journal.cli.top.error.stdout.not.tty = stdout bukan terminal

journal.cli.top.error.terminal = kegagalan terminal: { $detail }

journal.cli.top.error.transport = kegagalan transport: { $detail }

journal.cli.top.error.width = pembacaan lebar terminal gagal: { $detail }

journal.cli.top.error.width.unavailable = lebar terminal tidak tersedia

journal.cli.top.footer.empty = q: Keluar

journal.cli.top.footer.multi = ↑/↓: Navigasi  q: Keluar

journal.cli.top.header.last.log = Log Terakhir

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = Runtime

journal.cli.top.header.service = Layanan

journal.cli.top.header.task = Tugas

journal.cli.top.header.uptime = Waktu Aktif

journal.cli.top.malformed.events = peristiwa berformat salah: { $count } ({ $reason })

journal.cli.top.observe.describe = deskripsi

journal.cli.top.observe.idle = [IDLE]

journal.cli.top.observe.idle.locked = [IDLE] terkunci

journal.cli.top.observe.live.badge = [LIVE]

journal.cli.top.observe.recent = Terbaru: { $segments }

journal.cli.top.observe.screencast = screencast { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures = { $quantity ->
   *[other] { $count } frame
}

journal.cli.top.observe.transcribe = transkripsi

journal.cli.top.observe.voice = suara { $hits }

journal.cli.top.queued = dalam antrean: { $commands }

journal.cli.top.reconnecting = (menghubungkan kembali)

journal.cli.top.section.observe = Observasi

journal.cli.top.section.think = Pemikiran

journal.cli.top.section.thinking.health = Status Pemikiran

journal.cli.top.task.status.failed = gagal

journal.cli.top.task.status.gone = hilang

journal.cli.top.task.status.ok = ok

journal.cli.top.think.agents = { $total_quantity ->
   *[other] { $completed }/{ $total } proses
}

journal.cli.top.think.last.failed = { $failed } gagal

journal.cli.top.think.last.prefix = Terakhir: { $success } ok

journal.cli.top.think.segments = seg { $completed }/{ $total }

journal.cli.top.thinking.checking = (memeriksa)

journal.cli.top.thinking.unavailable = (status tidak tersedia)

journal.cli.top.title = pengelola aktivitas solstone

journal.cli.top.unknown = tidak diketahui

journal.cli.top.waiting.services = (menunggu layanan)

journal.cli.top.waiting.status = (menunggu status)

journal.cli.top.waiting.think = (menunggu Pemikiran)

journal.cli.backup.step.guide = saat pencadangan tidak berfungsi: { $guide_link }

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = pemindahan ke cadangan berhenti: cadangan terenkripsi tidak diaktifkan di portal layanan.

journal.cli.backup.offload.restore.storage.elsewhere = jurnal Anda mencadangkan sebagian rekaman dari { $dates } ke penyimpanan sebelumnya. pertahankan penyimpanan tersebut. jika Anda dapat beralih kembali ke penyimpanan tersebut, Anda dapat mencoba memulihkan rekaman itu di sana.

journal.cli.backup.offload.restore.storage.skipped = sebagian rekaman yang dicadangkan jurnal Anda ke penyimpanan sebelumnya tidak kembali.

journal.cli.backup.offload.restore.storage.unknown = jurnal Anda tidak dapat memastikan cadangan mana yang menyimpan sebagian rekaman dari { $dates }. pertahankan penyimpanan cadangan sebelumnya mana pun sampai Anda mengetahuinya.

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
   *[other] jurnal Anda mencadangkan sebagian rekaman dari { $days } hari berbeda ke penyimpanan sebelumnya. pertahankan penyimpanan tersebut. jika Anda dapat beralih kembali ke penyimpanan tersebut, Anda dapat mencoba memulihkan rekaman itu di sana.
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
   *[other] jurnal Anda tidak dapat memastikan cadangan mana yang menyimpan sebagian rekaman dari { $days } hari berbeda. pertahankan penyimpanan cadangan sebelumnya mana pun sampai Anda mengetahuinya.
}

journal.cli.sol.import.host.guidance.v2 = `{ $auto } { $guidance }` tidak didukung. gunakan `{ $timestamp }` sebagai gantinya.

journal.cli.sol.journal.retention.older = jurnal Anda yang sedang berjalan adalah versi yang lebih lama daripada perintah ini, jadi tidak ada yang diubah. mulai ulang jurnal Anda di komputer tempat jurnal itu berjalan, lalu coba lagi. jika pesan ini muncul lagi, versi di komputer itu juga lebih lama, jadi perbarui { $brand } di sana lalu mulai ulang jurnal Anda sekali lagi.

journal.cli.sol.skills.setup.warning.fix = pindahkan { $paths } ke tempat lain jika Anda ingin menggunakan versi { $brand } di sana, lalu jalankan { $command }

journal.cli.sol.skills.setup.warning.message = konten yang sudah ada di { $paths } tetap dipertahankan

journal.cli.sol.skills.status.conflict = { $agent } { $skill } bentrok

journal.cli.sol.skills.status.outdated = { $agent } { $skill } usang

journal.cli.sol.skills.warning.conflict = peringatan { $agent } { $skill } -> { $path } (tautan yang ada dipertahankan; pindahkan { $path } ke tempat lain jika Anda ingin menggunakan versi { $brand } sebagai gantinya, lalu jalankan { $command })

journal.cli.sol.skills.warning.uninstall.conflict = peringatan { $agent } { $skill } -> { $path } (mengarah ke tempat lain; dipertahankan)

journal.cli.backup.destination.concurrent = pencadangan diaktifkan selama pemeriksaan, sehingga tujuan ini tidak disimpan. { $error }

journal.cli.backup.destination.saved.unchecked = tujuan cadangan Anda disimpan, tetapi jurnal Anda tidak dapat memeriksanya. { $error }

journal.cli.sol.health.backlog.checking = memeriksa segmen mana yang masih perlu diproses…

journal.cli.sol.health.backlog.refresh = pemeriksaan segmen terakhir dimulai { $age }. memeriksa lagi…

journal.cli.sol.health.index.checking = memeriksa pencarian…

journal.cli.sol.health.index.refresh = pemeriksaan pencarian terakhir dimulai { $age }. memeriksa lagi…

journal.cli.sol.speakers.voice.changed = suara ini sudah berubah. jalankan lagi `solstone call speakers presence { $cluster_id }`.

journal.cli.sol.speakers.voice.code = kode suara

journal.cli.sol.speakers.voice.empty = tidak ada sampel yang tersedia untuk suara ini.

journal.cli.sol.speakers.voice.required = jalankan `solstone call speakers presence { $cluster_id }`. lalu coba lagi memberi nama atau mengabaikan suara ini dengan `--lines-digest CODE`.

journal.cli.sol.settings.region.help = gunakan { $flag } dengan kode negara ISO dua huruf seperti { $example }, atau { $kosovo }. gunakan { $reset } untuk kembali mengikuti pengaturan komputer jurnal.

journal.cli.sol.settings.region.unconfirmed = tidak dapat mengonfirmasi negara. periksa dengan { $command }. jika negara tidak berubah, perbarui jurnal Anda dan ulangi hanya perubahan negara.
