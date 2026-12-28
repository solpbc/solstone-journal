journal.setup.doctor.blocked = pemeriksaan penghambat doctor gagal

journal.setup.doctor.failed.status = doctor selesai dengan status { $status }

journal.setup.doctor.incomplete = aliran JSONL doctor berakhir tanpa { $event }

journal.setup.doctor.silent = doctor tidak melaporkan progres selama { $seconds } dtk

journal.setup.doctor.timeout = batas waktu doctor habis setelah { $seconds } dtk

journal.setup.doctor.unreadable = penguraian JSON doctor gagal

journal.setup.mark.error = tanda jurnal Anda tidak dapat dimuat. coba lagi.

journal.setup.mark.help = tanda unik untuk jurnal Anda. ponsel atau komputer lain yang Anda pasangkan juga menampilkannya, agar Anda dapat memeriksanya.

journal.setup.mark.permanence = melanjutkan akan menjadikan ini tanda jurnal Anda untuk selamanya.

journal.setup.mark.title = tanda jurnal Anda

journal.setup.mark.try.another = coba yang lain

journal.window.calendar.note.added = Acara kalender ditambahkan

journal.window.calendar.note.added.titled = Acara kalender ditambahkan: { $title }

journal.window.calendar.note.attendee.owner = { $name }, Anda

journal.window.calendar.note.attendee.pair = { $attendees }; { $attendee }

journal.window.calendar.note.attendee.status = { $name } ({ $status })

journal.window.calendar.note.calendar = Kalender: { $calendar }

journal.window.calendar.note.calendar.account = Kalender: { $calendar } ({ $account })

journal.window.calendar.note.changed = Acara kalender diubah

journal.window.calendar.note.changed.titled = Acara kalender diubah: { $title }

journal.window.calendar.note.date = { $weekday }, { $day } { $month } { $year }

journal.window.calendar.note.invited = Diundang: { $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
   *[other] Diundang: { $attendees }; dan { $remaining } lainnya
}

journal.window.calendar.note.notes = Catatan: { $notes }

journal.window.calendar.note.recorded = Tercatat: { $date }, { $time } ({ $offset })

journal.window.calendar.note.removed = Acara dihapus dari kalender

journal.window.calendar.note.removed.titled = Acara dihapus dari kalender: { $title }

journal.window.calendar.note.repeats = Berulang: { $repeats }

journal.window.calendar.note.when.across.days = Kapan: { $start_date }, { $start_time } sampai { $end_date }, { $end_time }

journal.window.calendar.note.when.across.days.zoned = Kapan: { $start_date }, { $start_time } sampai { $end_date }, { $end_time } ({ $zone })

journal.window.calendar.note.when.all.day = Kapan: { $date }, sepanjang hari

journal.window.calendar.note.when.all.days = Kapan: { $start_date } sampai { $end_date }, sepanjang hari

journal.window.calendar.note.when.same.day = Kapan: { $date }, { $start_time } sampai { $end_time }

journal.window.calendar.note.when.same.day.zoned = Kapan: { $date }, { $start_time } sampai { $end_time } ({ $zone })

journal.window.calendar.note.when.time = Kapan: { $date }, { $time }

journal.window.calendar.note.when.time.zoned = Kapan: { $date }, { $time } ({ $zone })

journal.window.calendar.note.where = Lokasi: { $location }

journal.window.export.action.prepare.full = siapkan salinan lengkap

journal.window.export.action.prepare.light = siapkan salinan tanpa media yang sudah diproses

journal.window.export.breakdown.always.excluded = log pemrosesan, indeks pencarian yang dapat dibangun ulang, cache, file lock, dan file sementara tidak disertakan.

journal.window.export.breakdown.col.category = kategori

journal.window.export.breakdown.col.size = ukuran

journal.window.export.breakdown.col.status = dalam salinan ini

journal.window.export.breakdown.counting = menghitung…

journal.window.export.breakdown.external.note = sumber yang file aslinya Anda pilih untuk tidak disimpan berisi apa yang diekstrak jurnal Anda beserta referensinya.

journal.window.export.breakdown.intro = rekaman dapat tidak disertakan hanya setelah jurnal Anda memiliki transkrip atau deskripsinya, atau sudah mengonfirmasi bahwa rekaman itu kosong.

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = tidak disimpan di jurnal ini; catatan pemindahan dan pengaturan cadangan tetap ada di dalam ZIP

journal.window.export.breakdown.offloaded.title = sudah hanya ada di cadangan

journal.window.export.breakdown.processed.note = { $files }, termasuk audio impor · transkrip dan deskripsi tetap ada

journal.window.export.breakdown.processed.title = audio dan video yang sudah diproses

journal.window.export.breakdown.rest.note = { $files } · transkrip, ringkasan, foto, file asli impor yang Anda simpan, pengaturan, dan kredensial

journal.window.export.breakdown.rest.title = semua yang lain

journal.window.export.breakdown.status.backup = hanya di cadangan

journal.window.export.breakdown.status.included = disertakan

journal.window.export.breakdown.status.none = tidak ada

journal.window.export.breakdown.status.omitted = tidak disertakan

journal.window.export.breakdown.status.unreadable = catatan tidak dapat dibaca

journal.window.export.breakdown.summary = yang disertakan dan tidak disertakan

journal.window.export.breakdown.unknown = tidak diketahui

journal.window.export.breakdown.unprocessed.note = { $files } · belum diproses, gagal, atau dipertahankan oleh pemeriksaan jurnal Anda

journal.window.export.breakdown.unprocessed.title = audio dan video lain

journal.window.export.browser.hint = Anda perlu sekitar { $size } ruang kosong di mana pun Anda menyimpan salinan ini.

journal.window.export.browser.started.body = browser atau aplikasi Anda menangani tempat file disimpan dan kapan selesainya. jika berhenti, lanjutkan di sana atau pilih unduh salinan lagi selama salinan ini masih siap.

journal.window.export.browser.started.title = unduhan dimulai

journal.window.export.busy.other = perangkat lain sedang menyiapkan atau mengunduh salinan jurnal Anda. coba lagi setelah proses itu selesai.

journal.window.export.cancelled.body = salinan yang tidak lengkap dihapus dan ruang di { $drive } dikosongkan.

journal.window.export.cancelled.title = penyiapan dibatalkan

journal.window.export.check.again = periksa lagi

journal.window.export.days.count = { $count ->
   *[other] { $count } hari
}

journal.window.export.days.formatted = { $quantity ->
   *[other] { $count } hari
}

journal.window.export.disambig.backup = cadangan: salinan terenkripsi berkelanjutan sesuai jadwal. siapkan atau pulihkan di halaman cadangan.

journal.window.export.disambig.export = ekspor: ZIP portabel jurnal ini yang dibuat satu kali, termasuk pengaturan dan kredensial Anda.

journal.window.export.disambig.merge = penggabungan: satukan hari, entitas, faset, dan impor dari jurnal lain ke jurnal ini tanpa mengubah pengaturan dan koneksi jurnal ini. mulai dari tampilan impor.

journal.window.export.disambig.summary = ekspor, cadangan, atau penggabungan?

journal.window.export.drive.journal = drive jurnal Anda

journal.window.export.drive.label.journal = drive jurnal

journal.window.export.drive.label.temp = drive sementara jurnal

journal.window.export.drive.temp = drive sementara jurnal Anda

journal.window.export.err.busy.body = salinan lain sedang disiapkan atau diunduh. coba lagi setelah selesai.

journal.window.export.err.busy.title = salinan lain sedang diproses

journal.window.export.err.checksum.action = coba simpan lagi

journal.window.export.err.checksum.body = file yang diunduh tidak lolos verifikasi, sehingga file yang sudah ada di lokasi itu dibiarkan utuh. coba simpan lagi.

journal.window.export.err.checksum.title = file yang disimpan tidak cocok dengan jurnal Anda

journal.window.export.err.copy.unconfirmed.action = periksa salinan saat ini

journal.window.export.err.copy.unconfirmed.body = tidak dapat memastikan salinan yang disiapkan ini masih sama, sehingga proses penyimpanan yang belum selesai dibersihkan dan file yang sudah ada di lokasi itu dibiarkan utuh. periksa salinan saat ini sebelum menyimpan lagi.

journal.window.export.err.copy.unconfirmed.title = tidak dapat mengonfirmasi salinan yang disiapkan ini

journal.window.export.err.dest.write.body = drive terputus atau menolak penulisan. progres Anda tidak dapat disimpan di sana. hubungkan kembali drive atau pilih lokasi lain.

journal.window.export.err.dest.write.title = tidak dapat menyelesaikan penulisan ke drive yang dipilih

journal.window.export.err.download.body = ZIP yang disiapkan sudah tidak ada atau tidak dapat dibaca. siapkan salinan baru, dan jika ini terjadi lagi, minta bantuan.

journal.window.export.err.download.title = tidak dapat mengunduh salinan ini

journal.window.export.err.erased.body = item sudah dihapus permanen dari tong sampah, sehingga salinan yang disiapkan sebelumnya dihapus. siapkan salinan baru saat Anda siap.

journal.window.export.err.erased.title = salinan yang disiapkan dihapus setelah penghapusan permanen dari tong sampah

journal.window.export.err.expired.action = siapkan salinan baru

journal.window.export.err.expired.body = salinan ini tidak dipakai selama 24 jam dan dihapus untuk mengosongkan ruang. siapkan salinan baru saat Anda siap.

journal.window.export.err.expired.title = salinan yang disiapkan kedaluwarsa

journal.window.export.err.generic.body = sesuatu mengganggu penyiapan, sehingga tidak ada ZIP tidak lengkap yang disimpan. coba lagi, dan jika berhenti lagi, minta bantuan.

journal.window.export.err.generic.title = tidak dapat menyiapkan salinan ini

journal.window.export.err.no.space.action = pilih tanpa media yang sudah diproses

journal.window.export.err.no.space.macos = salinan yang tidak lengkap dihapus dan ruang dikosongkan. coba salinan tanpa media yang sudah diproses, atau ekspor langsung ke drive eksternal dari terminal admin aplikasi jurnal di mac Anda.

journal.window.export.err.no.space.macos.light = salinan yang tidak lengkap dihapus dan ruang dikosongkan. kosongkan ruang di { $drive }, atau ekspor langsung ke drive eksternal dari terminal admin aplikasi jurnal di mac Anda.

journal.window.export.err.no.space.other = salinan yang tidak lengkap dihapus dan ruang dikosongkan. coba salinan tanpa media yang sudah diproses, atau ekspor langsung ke drive eksternal dari terminal di komputer jurnal Anda.

journal.window.export.err.no.space.other.light = salinan yang tidak lengkap dihapus dan ruang dikosongkan. kosongkan ruang di { $drive }, atau ekspor langsung ke drive eksternal dari terminal di komputer jurnal Anda.

journal.window.export.err.no.space.title = ruang di { $drive } habis

journal.window.export.err.revoked.body = jurnal Anda berhenti menerima perangkat ini, sehingga transfer berhenti dan salinan yang disiapkan dihapus. pasangkan kembali perangkat ini, lalu siapkan salinan baru.

journal.window.export.err.revoked.title = perangkat ini tidak dapat terhubung ke jurnal Anda

journal.window.export.err.source.changed.action = siapkan lagi

journal.window.export.err.source.changed.body = sesuatu di jurnal Anda berubah sebelum pengemasan selesai, sehingga tidak ada ZIP tidak lengkap yang disimpan. coba siapkan lagi.

journal.window.export.err.source.changed.title = jurnal Anda berubah saat pengemasan

journal.window.export.files.count = { $count ->
   *[other] { $count } file
}

journal.window.export.files.formatted = { $quantity ->
   *[other] { $count } file
}

journal.window.export.measuring.initial = menghitung jurnal Anda. jurnal yang besar dapat memakan waktu lama.

journal.window.export.mode.full.label = salinan lengkap

journal.window.export.mode.full.restore = memulihkan salinan ini mengembalikan jurnal Anda seperti sekarang, termasuk pemutaran dan pemrosesan ulang untuk rekaman di jurnal ini.

journal.window.export.mode.full.summary = semua yang saat ini ada di jurnal ini: hari, ringkasan, entitas, faset, transkrip, audio dan video asli, foto, impor, pengaturan, dan kredensial Anda.

journal.window.export.mode.group.label = mode salinan

journal.window.export.mode.light.label = tanpa media yang sudah diproses

journal.window.export.mode.light.restore = Anda tidak dapat memutar atau memproses ulang apa yang tidak disertakan kecuali juga ada di cadangan Anda.

journal.window.export.mode.light.summary = tidak menyertakan audio dan video yang sudah diproses jurnal Anda. semua yang lain tetap ada, termasuk pengaturan dan kredensial Anda.

journal.window.export.mode.needs.space = perlu ruang lebih

journal.window.export.mode.savings = mengecualikan { $size } audio dan video yang sudah diproses

journal.window.export.move.step1 = simpan atau unduh salinan ini dan pastikan sudah selesai (aplikasi solstone yang diperbarui memverifikasinya saat Anda memakai simpan salinan; jika tidak, periksa checksum SHA-256).

journal.window.export.move.step2 = hentikan jurnal lama Anda sebelum memulai yang baru. jangan jalankan keduanya bersamaan.

journal.window.export.move.step3 = ekstrak ZIP di komputer baru Anda, pilih folder itu saat menyiapkan jurnal, dan periksa beberapa hari terakhir beserta status jaringan dan cadangan.

journal.window.export.move.step4 = setelah jurnal baru berjalan lancar, hapus ZIP sementara dan hentikan pemakaian salinan lama.

journal.window.export.move.summary = memindahkan jurnal Anda ke komputer baru?

journal.window.export.offload.degraded.body = beberapa rekaman lama mungkin hanya ada di cadangan Anda dan tidak ada di ZIP ini. pertahankan cadangan Anda, dan minta bantuan sebelum Anda menghentikan pemakaian jurnal ini.

journal.window.export.offload.degraded.title = tidak dapat membaca catatan lengkap tentang media yang dipindahkan ke cadangan

journal.window.export.offload.healthy.body = { $size } rekaman yang sudah dipindahkan tidak ada di jurnal ini dan tidak akan ada di ZIP ini. pengaturan cadangan dan catatan pemindahan Anda disertakan, jadi jurnal yang dipulihkan tetap dapat menarik kembali hari-hari itu jika Anda memiliki cadangan dan kunci pemulihan.

journal.window.export.offload.healthy.link = pulihkan hari dari cadangan terlebih dahulu

journal.window.export.offload.healthy.title = { $days } rekaman lama hanya ada di cadangan Anda

journal.window.export.offload.paused.body = { $size } rekaman yang sudah dipindahkan tidak ada di jurnal ini dan tidak akan ada di ZIP ini. cadangan Anda sedang dijeda, jadi lanjutkan atau periksa cadangan sebelum menghentikan pemakaian jurnal ini.

journal.window.export.offload.paused.title = { $days } rekaman lama hanya ada di cadangan yang dijeda

journal.window.export.offload.unconfirmed.body = { $size } rekaman yang sudah dipindahkan tidak ada di jurnal ini dan tidak akan ada di ZIP ini. jurnal Anda tidak dapat memastikan bahwa cadangan Anda dapat memulihkannya. sebelum menghentikan pemakaian jurnal ini, buka cadangan dan coba pulihkan rekaman tersebut.

journal.window.export.offload.unconfirmed.title = tidak dapat memastikan apakah rekaman lama selama { $days } dapat dipulihkan

journal.window.export.offload.unreachable.body = { $size } rekaman yang sudah dipindahkan tidak ada di jurnal ini dan tidak akan ada di ZIP ini. karena cadangan Anda tidak dapat dijangkau saat ini, periksa cadangan sebelum menghentikan pemakaian jurnal ini.

journal.window.export.offload.unreachable.title = { $days } rekaman lama hanya ada di cadangan yang tidak dapat dijangkau

journal.window.export.open.backup = buka cadangan

journal.window.export.preparing.background = jurnal Anda menyiapkan ini di latar belakang. Anda dapat menutup jendela ini atau meninggalkan halaman ini dan kembali saat sudah siap.

journal.window.export.preparing.cancel = batalkan penyiapan

journal.window.export.preparing.cancelling = membatalkan dan mengosongkan ruang…

journal.window.export.preparing.full = menyiapkan salinan lengkap Anda

journal.window.export.preparing.light = menyiapkan salinan Anda tanpa media yang sudah diproses

journal.window.export.preparing.progress = { $done } dari { $total } dikemas · { $files_done } dari { $files_total }

journal.window.export.preparing.scanning = memeriksa jurnal Anda sebelum mengemas…

journal.window.export.preparing.verifying = memeriksa salinan yang disiapkan…

journal.window.export.ready.changed.body = Anda tetap dapat mengunduh salinan ini, atau membuangnya untuk menyiapkan salinan baru.

journal.window.export.ready.changed.title = jurnal Anda berubah sejak salinan ini disiapkan

journal.window.export.ready.checksum.copied = disalin

journal.window.export.ready.checksum.copy = salin checksum

journal.window.export.ready.contents.full = disertakan: { $days }, { $files }, audio dan video asli di jurnal ini, foto, impor yang disimpan, pengaturan, dan kredensial.

journal.window.export.ready.contents.light = disertakan: { $days }, { $files }, transkrip, ringkasan, foto, impor yang disimpan, media belum diproses, pengaturan, dan kredensial. tidak disertakan: { $omitted_size } audio dan video yang sudah diproses ({ $omitted_files }).

journal.window.export.ready.contents.summary = periksa isi salinan ini

journal.window.export.ready.credentials = salinan ini berisi pengaturan dan kredensial Anda. perlakukan file yang disimpan seperti kunci pribadi, dan buang salinan yang disiapkan setelah Anda menyimpannya. salinan yang tidak digunakan akan dihapus otomatis setelah 24 jam tanpa aktivitas.

journal.window.export.ready.discard = buang salinan

journal.window.export.ready.discard.active = unduhan sedang berlangsung. hentikan transfer terlebih dahulu, atau tunggu sampai selesai sebelum membuangnya.

journal.window.export.ready.discard.keep = pertahankan

journal.window.export.ready.discard.prompt = buang salinan yang disiapkan ini dan kosongkan { $size } di { $drive }?

journal.window.export.ready.discarded.body = { $size } dikosongkan di { $drive }.

journal.window.export.ready.discarded.title = salinan yang disiapkan dibuang

journal.window.export.ready.download = unduh salinan

journal.window.export.ready.meta = { $mode } · { $size } · disiapkan pukul { $when }

journal.window.export.ready.meta.dated = { $mode } · { $size } · disiapkan { $day } pukul { $time }

journal.window.export.ready.save = simpan salinan…

journal.window.export.ready.title = salinan siap

journal.window.export.sized.counting.again = dihitung { $measured_at } · { $days } · { $files }. sedang menghitung lagi sekarang.

journal.window.export.sized.on.date = dihitung { $measured_at } · { $days } · { $files }

journal.window.export.space.both.macos = { $drive } memiliki { $free } ruang kosong. menyiapkan salinan yang lebih kecil pun perlu sekitar { $light }. kosongkan ruang di { $drive }, atau ekspor langsung ke drive eksternal dari terminal admin aplikasi jurnal di mac Anda.

journal.window.export.space.both.other = { $drive } memiliki { $free } ruang kosong. menyiapkan salinan yang lebih kecil pun perlu sekitar { $light }. kosongkan ruang di { $drive }, atau ekspor langsung ke drive eksternal dari terminal di komputer jurnal Anda.

journal.window.export.space.both.title = ruang kosong di { $drive } tidak cukup

journal.window.export.space.choose.another = pilih lokasi lain

journal.window.export.space.cli.macos = di menu journal pada aplikasi jurnal di mac tempat jurnal Anda berjalan, pilih buka terminal admin, dan jalankan (ini menulis langsung ke drive eksternal tanpa menyiapkan salinan kedua di komputer jurnal Anda):

journal.window.export.space.cli.other = dari terminal di komputer tempat jurnal Anda berjalan, jalankan (ini menulis langsung ke drive eksternal tanpa menyiapkan salinan kedua di komputer jurnal Anda):

journal.window.export.space.cli.summary = ekspor langsung ke drive eksternal

journal.window.export.space.device.desktop.body = salinan ini berukuran { $needed }, dan drive itu memiliki { $free } ruang kosong. pilih drive lain, atau siapkan salinan tanpa media yang sudah diproses ({ $light }).

journal.window.export.space.device.desktop.body.light = salinan ini berukuran { $needed }, dan drive itu memiliki { $free } ruang kosong. pilih drive lain dengan ruang kosong lebih besar.

journal.window.export.space.device.desktop.title = ruang kosong di drive yang dipilih tidak cukup

journal.window.export.space.device.mobile.body = salinan ini berukuran { $needed }, dan perangkat ini memiliki { $free } ruang kosong. pilih salinan tanpa media yang sudah diproses ({ $light }), simpan ke drive eksternal, atau unduh dari komputer.

journal.window.export.space.device.mobile.body.light = salinan ini berukuran { $needed }, dan perangkat ini memiliki { $free } ruang kosong. kosongkan ruang, simpan ke drive eksternal, atau unduh dari komputer.

journal.window.export.space.device.mobile.title = ruang kosong di perangkat ini tidak cukup

journal.window.export.space.ok = { $drive }: { $free } ruang kosong · perlu sekitar { $needed } untuk menyiapkan salinan ini

journal.window.export.space.switch.light = beralih ke mode tanpa media yang sudah diproses

journal.window.export.space.tight.macos = menyiapkan salinan lengkap perlu sekitar { $needed } di { $drive }, dan { $free } tersedia. Anda dapat menyiapkan salinan tanpa media yang sudah diproses ({ $light }) di sini, atau menulis salinan lengkap langsung ke drive eksternal dari terminal admin aplikasi jurnal di mac Anda.

journal.window.export.space.tight.other = menyiapkan salinan lengkap perlu sekitar { $needed } di { $drive }, dan { $free } tersedia. Anda dapat menyiapkan salinan tanpa media yang sudah diproses ({ $light }) di sini, atau menulis salinan lengkap langsung ke drive eksternal dari terminal di komputer jurnal Anda.

journal.window.export.space.tight.title = ruang kosong di { $drive } tidak cukup untuk salinan lengkap

journal.window.export.subtitle = siapkan ZIP portabel jurnal Anda untuk disimpan atau dipindahkan ke komputer lain.

journal.window.export.title = ekspor

journal.window.export.transfer.awake = mencegah komputer ini tidur selama menyimpan.

journal.window.export.transfer.cancel = batalkan penyimpanan

journal.window.export.transfer.cleanup.body = salinan yang Anda simpan sudah lolos verifikasi. membuang salinan yang disiapkan mengosongkan ruang disk dan menghapus salinan tambahan kredensial Anda.

journal.window.export.transfer.cleanup.discard = buang salinan yang disiapkan

journal.window.export.transfer.cleanup.keep = pertahankan selama 24 jam

journal.window.export.transfer.cleanup.title = kosongkan { $size } di { $drive } sekarang?

journal.window.export.transfer.destination = tujuan: { $dest }

journal.window.export.transfer.handed.body = periksa aplikasi File untuk memastikan penyimpanan selesai, lalu buang salinan yang disiapkan di sini untuk mengosongkan ruang.

journal.window.export.transfer.handed.provider.body = periksa lokasi itu untuk memastikan penyimpanan selesai, lalu buang salinan yang disiapkan di sini untuk mengosongkan ruang.

journal.window.export.transfer.handed.provider.title = salinan diserahkan ke lokasi yang Anda pilih

journal.window.export.transfer.handed.title = salinan diserahkan ke File

journal.window.export.transfer.mobile.keep.open = biarkan aplikasi solstone tetap terbuka selama transfer besar berjalan, atau jeda dan lanjutkan nanti.

journal.window.export.transfer.pause = jeda

journal.window.export.transfer.paused.body = { $done } dari { $total } sudah disimpan sejauh ini. progres Anda disimpan di perangkat ini dan akan dilanjutkan dari titik terakhir.

journal.window.export.transfer.paused.disconnected = koneksi ke jurnal Anda terputus. setelah terhubung kembali, pilih "lanjutkan transfer".

journal.window.export.transfer.paused.relay = beralih ke relai. transfer besar memakan waktu lebih lama di luar jaringan lokal Anda.

journal.window.export.transfer.paused.title = transfer dijeda

journal.window.export.transfer.progress.lan = { $done } dari { $total } · { $rate } · melalui jaringan lokal

journal.window.export.transfer.progress.plain = { $done } dari { $total }

journal.window.export.transfer.progress.relay = { $done } dari { $total } · { $rate } · melalui relai

journal.window.export.transfer.resume = lanjutkan transfer

journal.window.export.transfer.reveal.explorer = tampilkan di File Explorer

journal.window.export.transfer.reveal.files = tampilkan di Berkas

journal.window.export.transfer.reveal.finder = tampilkan di Finder

journal.window.export.transfer.rolling = salinan ini tetap siap selama transfer Anda aktif.

journal.window.export.transfer.saved.body = { $size } disimpan dan lolos verifikasi checksum jurnal Anda.

journal.window.export.transfer.saved.title = salinan disimpan dan terverifikasi

journal.window.export.transfer.saving.computer = menyimpan ke komputer ini

journal.window.export.transfer.saving.device = menyimpan ke perangkat ini

journal.window.export.transfer.saving.mac = menyimpan ke mac ini

journal.window.export.transfer.verifying = memeriksa file yang disimpan…

journal.window.health.accessible.label.active = aktif

journal.window.health.accessible.label.none = tidak ada

journal.window.health.accessible.label.services.all.running = layanan: semua berjalan

journal.window.health.accessible.label.services.need.attention = layanan: perlu perhatian

journal.window.health.accessible.label.services.status.unavailable = layanan: status tidak tersedia

journal.window.health.accessible.label.services.warning = layanan: peringatan

journal.window.health.accessible.label.stale = usang

journal.window.health.accessible.label.stale.not.responding = usang, tidak merespons

journal.window.health.accessible.name.health.loading = kesehatan sistem: memuat

journal.window.health.accessible.name.health.summary.metrics = metrik ringkasan kesehatan sistem

journal.window.health.accessible.name.queues.loading = antrean: memuat

journal.window.health.accessible.name.schedules.loading = jadwal: memuat

journal.window.health.accessible.name.services.loading = layanan: memuat

journal.window.health.accessible.name.set.aside.work.pages = halaman pekerjaan yang disisihkan

journal.window.health.accessible.name.status.loading = status: memuat

journal.window.health.accessible.name.status.summary.metrics = metrik ringkasan status

journal.window.health.accessible.name.tasks.loading = tugas: memuat

journal.window.health.accessible.name.thinking.loading = pemikiran: memuat

journal.window.health.action.a.required.field.is.missing = ada kolom wajib yang belum diisi.

journal.window.health.action.import.retry.from.stage.stage.will.be.available.in = Percobaan ulang impor dari tahap{ $slot1 }{ $stage }{ $slot2 }akan tersedia di pembaruan mendatang

journal.window.health.action.import.retry.will.be.available.in.a.future.update = Percobaan ulang impor akan tersedia di pembaruan mendatang

journal.window.health.action.missing.day = Tidak ada { $slot1 }

journal.window.health.action.missing.import.id = Tidak ada { $slot1 }

journal.window.health.action.missing.unit = Tidak ada { $slot1 }

journal.window.health.action.no.model.is.chosen.yet.choose.one.in.thinking = belum ada model yang dipilih. pilih satu di halaman pemikiran, lalu coba lagi.

journal.window.health.action.one.of.those.values.couldn.t.be.used = salah satu nilai itu tidak dapat dipakai.

journal.window.health.action.pause.backfill.save.failed = tidak dapat menyimpan pengaturan itu saat ini.

journal.window.health.action.reprocess.failed.cause = pemrosesan ulang gagal:{ $slot1 }{ $cause }

journal.window.health.action.retry.identity.invalid = identitas percobaan ulang tidak valid

journal.window.health.action.retry.record.unrecognized = catatan percobaan ulang tidak dikenali

journal.window.health.action.saved.request.could.not.be.read = permintaan yang disimpan tidak dapat dibaca

journal.window.health.action.that.day.couldn.t.be.used = hari itu tidak dapat dipakai.

journal.window.health.action.that.work.has.changed.since.this.list.was.checked = pekerjaan itu berubah sejak daftar ini diperiksa. menyegarkan statusnya.

journal.window.health.action.that.work.is.no.longer.set.aside = pekerjaan itu tidak lagi disisihkan

journal.window.health.action.the.background.service.could.not.be.reached.the.safety = layanan latar belakang tidak dapat dijangkau. penangguhan demi keamanan masih berlaku.

journal.window.health.action.the.retry.could.not.be.checked = percobaan ulang tidak dapat diperiksa.

journal.window.health.action.the.safety.hold.is.still.in.place.checking.the = penangguhan demi keamanan masih berlaku. memeriksa status jurnal lagi.

journal.window.health.action.the.source.still.cannot.be.read.as.usable.media = sumber masih tidak dapat dibaca sebagai media yang dapat dipakai. ganti sumber itu sebelum mencoba lagi

journal.window.health.action.this.work.is.still.held.after.checking.its.source = pekerjaan ini masih ditahan setelah sumbernya diperiksa

journal.window.health.action.unknown.reprocess.flavor = Jenis pemrosesan ulang tidak dikenal

journal.window.health.action.you.can.only.reprocess.past.days.today.and.future = Anda hanya dapat memproses ulang hari yang sudah lewat. hari ini dan hari mendatang belum siap.

journal.window.health.action.your.request.is.saved.it.will.run.when.your = permintaan Anda disimpan. permintaan ini akan dijalankan saat layanan latar belakang jurnal Anda dimulai.

journal.window.health.action.your.retry.request.is.saved.the.journal.will.check = permintaan percobaan ulang Anda disimpan. jurnal akan memeriksa pekerjaan ini sebelum mencobanya lagi.

journal.window.health.agent.errors.many = kesalahan hari ini

journal.window.health.agent.errors.one = kesalahan hari ini

journal.window.health.backlog.action.process.now = prioritaskan hari

journal.window.health.backlog.action.redo.scratch = buat ulang tulisan

journal.window.health.backlog.bucket.description = sebagian hari dicoba lagi secara otomatis; sebagian lain memerlukan bantuan Anda. setiap hari menampilkan statusnya saat ini.

journal.window.health.backlog.bucket.heading = hari yang perlu bantuan

journal.window.health.backlog.catching.up.day = { $day } masih mengejar ketertinggalan →

journal.window.health.backlog.confirm.redo.scratch = ulangi semua untuk tanggal ini dari awal? ini mengulang bagian yang sudah selesai, jadi akan memakan waktu lebih lama.

journal.window.health.backlog.day.badge = macet

journal.window.health.backlog.media.error = tidak dapat memeriksa media yang menunggu saat ini.

journal.window.health.backlog.media.segments = { $quantity ->
   *[other] { $count } segmen menunggu pemrosesan media
}

journal.window.health.backlog.queued.feedback = permintaan disimpan; pekerjaan hari ini didahulukan

journal.window.health.backlog.scope = hari-hari terakhir

journal.window.health.backlog.search.edges.failed = pembaruan keterkaitan untuk pencarian tidak dapat selesai setelah dicoba berulang kali.

journal.window.health.backlog.search.prune.guarded = { $quantity ->
   *[other] { $gone } dari { $indexed } hari terindeks sedang tidak ada di jurnal Anda saat ini, dan pencarian masih menyimpan entrinya.
}

journal.window.health.backlog.search.prune.guarded.generic = pencarian masih menyimpan entri untuk hari yang sedang tidak ada di jurnal Anda saat ini.

journal.window.health.backlog.search.review.integrity = tinjau di integritas jurnal

journal.window.health.backlog.verdict.scoped = { $scope }: { $verdict }

journal.window.health.backlog.verdict.with.waiting.link = { $verdict } { $waiting_link_start }lihat yang menunggu →{ $waiting_link_end }

journal.window.health.brain.brain.record.unavailable = catatan otak tidak tersedia

journal.window.health.brain.check.again = periksa lagi

journal.window.health.brain.thinking.status.unavailable = status pemikiran tidak tersedia

journal.window.health.brain.unknown = tidak diketahui

journal.window.health.button.label.allow.older.work = izinkan pekerjaan lama

journal.window.health.button.label.back.to.dashboard = ← kembali ke dasbor

journal.window.health.button.label.check.again = periksa lagi

journal.window.health.button.label.clear = bersihkan

journal.window.health.button.label.export = ekspor

journal.window.health.button.label.follow = ikuti

journal.window.health.button.label.next = berikutnya

journal.window.health.button.label.previous = sebelumnya

journal.window.health.button.label.try.again = coba lagi

journal.window.health.capture.audio.quiet = tenang

journal.window.health.capture.audio.sounds = { $quantity ->
   *[other] { $count } suara terdeteksi
}

journal.window.health.capture.audio.sounds.saving = { $quantity ->
   *[other] { $count } suara terdeteksi · menyimpan
}

journal.window.health.capture.screen.displays = { $quantity ->
   *[other] menerima { $count } layar, ~{ $minute_quantity ->
       *[other] { $minutes } mnt
    }
}

journal.window.health.capture.terminal.snapshots = { $quantity ->
   *[other] menambahkan { $count } snapshot, ~{ $minute_quantity ->
       *[other] { $minutes } mnt
    }
}

journal.window.health.device.activity.last.added = tambahan terakhir { $age }

journal.window.health.device.activity.last.reported = laporan terakhir { $age }

journal.window.health.device.activity.paired = dipasangkan { $age }

journal.window.health.device.capture.idle = { $seconds_quantity ->
   *[other] tidak ada aktivitas: { $seconds } dtk
}

journal.window.health.device.capture.offline.adding = { $device } sedang menambahkan data ke jurnal Anda.

journal.window.health.device.capture.offline.last.added = { $device } terakhir menambahkan data ke jurnal Anda { $age }.

journal.window.health.device.delivery.last.known = terakhir diketahui: { $status }

journal.window.health.device.delivery.unavailable = status pengiriman tidak dapat diperiksa.

journal.window.health.device.delivery.unavailable.checked = status pengiriman tidak dapat diperiksa. pemeriksaan berhasil terakhir: { $checked_at }.

journal.window.health.device.delivery.unavailable.checked.rows = status pengiriman tidak dapat diperiksa. pemeriksaan berhasil terakhir: { $checked_at }. baris di bawah menampilkan pemeriksaan terakhir itu.

journal.window.health.device.delivery.unavailable.rows = status pengiriman tidak dapat diperiksa. baris di bawah menampilkan pemeriksaan terakhir itu.

journal.window.health.device.processing.queued = { $queue_quantity ->
   *[other] dalam antrean: { $queued }
}

journal.window.health.device.processing.running.and.queued = { $running_quantity ->
   *[other] berjalan ({ $running }, +{ $queue_quantity ->
       *[other] { $queued } dalam antrean
    })
}

journal.window.health.device.processing.running.count = { $running_quantity ->
   *[other] berjalan ({ $running })
}

journal.window.health.device.processing.running.with.queue = { $queue_quantity ->
   *[other] berjalan (+{ $queued } dalam antrean)
}

journal.window.health.device.source.technical.details = detail teknis: { $source }

journal.window.health.device.upload.count = { $quantity ->
   *[other] { $count } unggahan ditolak
}

journal.window.health.device.upload.count.since = { $quantity ->
   *[other] { $count } unggahan ditolak sejak { $day }
}

journal.window.health.device.upload.count.source = { $quantity ->
   *[other] { $source }: { $count } unggahan ditolak
}

journal.window.health.device.upload.count.source.since = { $quantity ->
   *[other] { $source }: { $count } unggahan ditolak sejak { $day }
}

journal.window.health.device.upload.reason.code = kode alasan: { $code }

journal.window.health.device.upload.unknown = ada unggahan yang ditolak

journal.window.health.device.upload.unknown.since = ada unggahan yang ditolak sejak { $day }

journal.window.health.device.upload.unknown.source = { $source }: ada unggahan yang ditolak

journal.window.health.device.upload.unknown.source.since = { $source }: ada unggahan yang ditolak sejak { $day }

journal.window.health.devices.recently.quiet = baru-baru ini sepi

journal.window.health.disclosure.label.inspection.details = detail pemeriksaan

journal.window.health.disclosure.label.review.items.on.hold = tinjau item yang disisihkan

journal.window.health.errors.advice.import = impor gagal. periksa file sumber dan coba lagi, atau { $log_link_start }lihat log pengimpor file{ $log_link_end }.

journal.window.health.errors.advice.import.stage = impor gagal pada tahap { $stage }. periksa file sumber dan coba lagi, atau { $log_link_start }lihat log pengimpor file{ $log_link_end }.

journal.window.health.errors.advice.service = kesalahan layanan terdeteksi. { $log_link_start }lihat log pengelola sistem{ $log_link_end } untuk detail.

journal.window.health.errors.advice.thinking = kesalahan pemikiran biasanya teratasi pada proses berikutnya. { $log_link_start }lihat log runtime model{ $log_link_end } untuk detail.

journal.window.health.errors.filter.day = menampilkan kesalahan { $day }

journal.window.health.errors.filter.day.talent = menampilkan kesalahan { $day } untuk { $talent }

journal.window.health.errors.filter.today = menampilkan kesalahan hari ini

journal.window.health.errors.filter.today.talent = menampilkan kesalahan hari ini untuk { $talent }

journal.window.health.glance.catching.up = { $quantity ->
   *[other] mengejar ketertinggalan pada { $count } tugas di latar belakang. pembaruan terakhir { $age }.
}

journal.window.health.glance.checkin.stale = proses jurnal di { $run } berhenti melakukan kontak dengan jurnal Anda.

journal.window.health.glance.checkins.stale = { $quantity ->
   *[other] { $count } proses jurnal berhenti melakukan kontak dengan jurnal Anda: { $runs }.
}

journal.window.health.glance.device.failing = jurnal Anda tidak dapat menerima unggahan dari { $device }.

journal.window.health.glance.device.security = aplikasi solstone di { $device } perlu pembaruan keamanan.

journal.window.health.glance.device.silent = { $device } belum menambahkan apa pun ke jurnal Anda selama { $age }.

journal.window.health.glance.device.silent.no.age = { $device } belum menambahkan apa pun ke jurnal Anda baru-baru ini.

journal.window.health.glance.devices.count.many = { $quantity ->
   *[other] { $count } perangkat sedang menambahkan data ke jurnal Anda.
}

journal.window.health.glance.devices.empty.no.devices.are.paired.yet = belum ada perangkat yang dipasangkan.

journal.window.health.glance.devices.failing = { $quantity ->
   *[other] jurnal Anda tidak dapat menerima unggahan dari { $count } perangkat: { $devices }.
}

journal.window.health.glance.devices.inspect = periksa perangkat

journal.window.health.glance.devices.manage.manage.in.network = kelola di jaringan →

journal.window.health.glance.devices.not.adding.recently = perlu perhatian

journal.window.health.glance.devices.pair.pair.a.device = pasangkan perangkat →

journal.window.health.glance.devices.security = { $quantity ->
   *[other] aplikasi solstone di { $count } perangkat perlu pembaruan keamanan: { $devices }.
}

journal.window.health.glance.devices.see.see.your.devices.in.network = lihat perangkat Anda di jaringan →

journal.window.health.glance.devices.silent = { $quantity ->
   *[other] { $count } perangkat belum menambahkan apa pun ke jurnal Anda baru-baru ini: { $devices }.
}

journal.window.health.glance.glance.checking.checking.where.your.journal.stands = memeriksa kondisi jurnal Anda…

journal.window.health.glance.glance.client.one.of.your.devices.hasn.t = salah satu perangkat Anda belum terhubung ke jurnal Anda baru-baru ini.

journal.window.health.glance.glance.devices.delivery.from.some.of.your.devices = pengiriman dari sebagian perangkat Anda tidak diketahui saat ini.

journal.window.health.glance.glance.devices.your.devices.delivery.status.is.unavailable = status pengiriman perangkat Anda tidak tersedia saat ini.

journal.window.health.glance.glance.services.the.journal.s.services.couldn.t = layanan jurnal tidak dapat dijangkau. pastikan jurnal Anda sedang berjalan.

journal.window.health.glance.glance.work.queued.work.status.is.unavailable.right = status pekerjaan dalam antrean tidak tersedia saat ini.

journal.window.health.glance.glance.work.some.queued.work.is.on.hold = sebagian pekerjaan dalam antrean ditahan untuk pemeriksaan keamanan.

journal.window.health.glance.integrity.action = tinjau integritas

journal.window.health.glance.integrity.attention = { $quantity ->
   *[other] { $count } masalah integritas jurnal perlu perhatian.
}

journal.window.health.glance.integrity.incomplete = pemeriksaan integritas jurnal terbaru tidak selesai.

journal.window.health.glance.integrity.unavailable = tidak dapat membaca pemeriksaan integritas jurnal terbaru.

journal.window.health.glance.observe.local.your.journal.s.computer.isn.t = komputer jurnal Anda belum melapor.

journal.window.health.glance.observe.unknown.can.t.identify.your.journal.s = belum dapat mengenali komputer jurnal Anda.

journal.window.health.glance.service.attention = 1 layanan perlu perhatian: { $services }.

journal.window.health.glance.services.attention = { $quantity ->
   *[other] { $count } layanan perlu perhatian: { $services }.
}

journal.window.health.glance.work.retry = { $quantity ->
   *[other] { $count } item yang disisihkan dapat dicoba lagi.
}

journal.window.health.heading.checking.device.activity = memeriksa aktivitas perangkat…

journal.window.health.heading.device.activity.is.unavailable.right.now = aktivitas perangkat tidak tersedia saat ini.

journal.window.health.heading.health.state.couldn.t.be.loaded = status kesehatan sistem tidak dapat dimuat

journal.window.health.heading.no.device.is.reporting.live.activity = tidak ada perangkat yang melaporkan aktivitas langsung saat ini.

journal.window.health.heading.no.devices.are.linked.to.your = belum ada perangkat yang tertaut ke jurnal Anda.

journal.window.health.heading.status.state.couldn.t.be.loaded = status tidak dapat dimuat

journal.window.health.history.caught.up.since = riwayat sudah terkini, mundur hingga { $day }

journal.window.health.history.cost.consent = penyelesaian { $recordings } segmen lama, { $day_outputs } output harian, dan { $activities } aktivitas menggunakan model pilihan Anda dan dapat menambah biaya dari penyedia Anda. pekerjaan hari ini didahulukan.

journal.window.health.history.left.excluded = angka ini tidak menyertakan impor, item yang disisihkan, dan seminggu terakhir.

journal.window.health.history.left.outputs = { $quantity ->
   *[other] { $count } output harian tersisa
}

journal.window.health.history.left.segments = { $quantity ->
   *[other] { $count } segmen tersisa
}

journal.window.health.history.rate.hourly = sekitar { $rate } per jam

journal.window.health.history.summary.current = hari-hari sampai { $through_day }: { $metrics }.

journal.window.health.history.summary.stale = saat terakhir diperiksa, hari-hari sampai { $through_day }: { $metrics }.

journal.window.health.importer.open.import = buka impor

journal.window.health.integrity.action.check.from.start = periksa dari awal

journal.window.health.integrity.action.check.now = periksa sekarang

journal.window.health.integrity.action.checking = memeriksa…

journal.window.health.integrity.action.failed = tidak dapat menyelesaikan tindakan itu saat ini. coba lagi.

journal.window.health.integrity.action.finish.check = selesaikan pemeriksaan

journal.window.health.integrity.action.run.check.now = jalankan pemeriksaan sekarang

journal.window.health.integrity.action.verify.originals = verifikasi file asli

journal.window.health.integrity.action.verifying.originals = memverifikasi file asli…

journal.window.health.integrity.action.working = memproses…

journal.window.health.integrity.badge.incomplete = tidak lengkap

journal.window.health.integrity.badge.maintenance = pemeliharaan

journal.window.health.integrity.badge.needs.attention = perlu perhatian

journal.window.health.integrity.badge.not.checked = belum diperiksa

journal.window.health.integrity.badge.ok = ok

journal.window.health.integrity.badge.unavailable = tidak tersedia

journal.window.health.integrity.check.failed = tidak dapat menjalankan pemeriksaan integritas saat ini. coba lagi.

journal.window.health.integrity.coverage.body = pemeriksaan ini mencakup pengaturan, catatan entitas dan faset yang sudah nonaktif, definisi faset, file transkrip dan log tersimpan baris demi baris, status indeks pencarian, file masuk yang disisihkan, ruang disk, dan apakah file asli yang diharapkan ada dan tidak kosong. jalankan "verifikasi file asli" untuk memeriksa checksum yang tersimpan di disk.

journal.window.health.integrity.coverage.trigger = yang dicakup pemeriksaan ini

journal.window.health.integrity.details.trigger = detail

journal.window.health.integrity.facets.activities = { $quantity ->
   *[other] { $count } aktivitas
}

journal.window.health.integrity.facets.body = menambahkan faset mengembalikannya ke tampilan Anda. memindahkannya ke tong sampah turut memindahkan semua yang tersimpan di dalamnya, dan Anda dapat memulihkannya di sana sampai tanggal penghapusan permanennya.

journal.window.health.integrity.facets.files = { $quantity ->
   *[other] { $count } file
}

journal.window.health.integrity.facets.fold = { $quantity ->
   *[other] { $count } folder faset tersisa
}

journal.window.health.integrity.facets.leftover.body = { $quantity ->
   *[other] jurnal Anda membuat folder ini saat tidak dapat mengelompokkan aktivitas ke dalam salah satu faset Anda. Anda dapat membiarkan folder ini apa adanya. memindahkan folder tersebut ke tong sampah turut memindahkan semua isinya, dan Anda dapat memulihkan folder tersebut di sana sampai tanggal penghapusan permanennya.
}

journal.window.health.integrity.facets.leftover.confirm.body = tindakan ini memindahkan folder "{ $facet }" dan semua isinya ke tong sampah. transkrip harian dan file asli Anda tetap utuh, dan Anda dapat memulihkan folder tersebut sampai tanggal penghapusan permanennya.

journal.window.health.integrity.facets.leftover.move.all = { $quantity ->
   *[other] semua aktivitas ({ $count })
}

journal.window.health.integrity.facets.leftover.move.changed = "{ $facet }" diubah atau dijeda, jadi tidak ada yang dipindahkan. pilih faset lagi.

journal.window.health.integrity.facets.leftover.move.confirm.action = pindahkan ke "{ $facet }"

journal.window.health.integrity.facets.leftover.move.confirm.body = folder dan file lainnya tetap di tempatnya. agen mana pun yang diizinkan membaca "{ $facet }" akan dapat membaca apa yang Anda pindahkan ke sana. agen tidak mendapatkan akses baru ke transkrip Anda. Anda tidak dapat memindahkan aktivitas ini ke faset lain nantinya.

journal.window.health.integrity.facets.leftover.move.confirm.cancel = biarkan seperti semula

journal.window.health.integrity.facets.leftover.move.confirm.title = { $quantity ->
   *[other] pindahkan { $count } aktivitas ke "{ $facet }"?
}

journal.window.health.integrity.facets.leftover.move.conflicts = { $quantity ->
   *[other] { $count } aktivitas tetap berada di folder, biasanya karena "{ $facet }" sudah memiliki aktivitas sejenis dari waktu yang sama. Anda dapat membiarkan aktivitas tersebut di sana.
}

journal.window.health.integrity.facets.leftover.move.done = { $quantity ->
   *[other] { $count } aktivitas dipindahkan ke "{ $facet }". folder dan file lainnya masih ada di sini.
}

journal.window.health.integrity.facets.leftover.move.facet.choose = pilih faset

journal.window.health.integrity.facets.leftover.move.facet.label = pindahkan ke

journal.window.health.integrity.facets.leftover.move.facet.missing = pilih faset terlebih dahulu.

journal.window.health.integrity.facets.leftover.move.facet.none = tidak ada faset Anda yang dapat menerima aktivitas. tambahkan atau aktifkan lagi satu faset di pengaturan.

journal.window.health.integrity.facets.leftover.move.gone = folder ini berubah setelah pemeriksaan terakhir. periksa lagi untuk melihat isinya sekarang.

journal.window.health.integrity.facets.leftover.move.hidden = { $day } · tersembunyi

journal.window.health.integrity.facets.leftover.move.like = pindahkan aktivitas ke "{ $facet }"

journal.window.health.integrity.facets.leftover.move.load.failed = tidak dapat menampilkan daftar aktivitas di folder ini. coba lagi, dan jika terus terjadi, minta bantuan.

journal.window.health.integrity.facets.leftover.move.none.chosen = pilih setidaknya satu aktivitas terlebih dahulu.

journal.window.health.integrity.facets.leftover.move.none.left = tidak ada aktivitas yang tersisa di folder ini.

journal.window.health.integrity.facets.leftover.move.open = pindahkan aktivitas ke faset

journal.window.health.integrity.facets.leftover.move.submit = pindahkan aktivitas

journal.window.health.integrity.facets.leftover.move.unfinished = tidak dapat menyelesaikan pemindahan, dan sebagian aktivitas mungkin berada di kedua tempat. pindahkan yang tersisa ke "{ $facet }" lagi. jika terus terjadi, minta bantuan.

journal.window.health.integrity.facets.leftover.move.unread = { $quantity ->
   *[other] { $count } hari di folder ini memiliki item yang rusak, sehingga aktivitasnya tidak dapat dipindahkan.
}

journal.window.health.integrity.facets.leftover.name = folder "{ $folder }"

journal.window.health.integrity.facets.leftover.title = { $quantity ->
   *[other] { $count } folder yang dibuat jurnal Anda
}

journal.window.health.integrity.facets.like = namanya mirip faset Anda "{ $facet }"

journal.window.health.integrity.facets.like.muted = namanya mirip faset Anda yang dijeda "{ $facet }"

journal.window.health.integrity.facets.newest = terbaru { $day }

journal.window.health.integrity.facets.title = { $quantity ->
   *[other] { $count } faset di jurnal Anda tidak ada di pengaturan Anda
}

journal.window.health.integrity.finding.checksum.mismatch.body.import = file impor yang dipertahankan ini tidak lagi cocok dengan checksum yang disimpan saat tiba. pulihkan salinan dari cadangan atau impor ulang file sumber.

journal.window.health.integrity.finding.checksum.mismatch.body.segment = file asli ini tidak lagi cocok dengan checksum yang disimpan saat tiba. pulihkan salinan dari cadangan jika Anda punya, atau pindahkan file yang berubah ke tong sampah sambil mempertahankan transkrip atau teks yang tersimpan.

journal.window.health.integrity.finding.checksum.mismatch.title = file asli berubah di disk

journal.window.health.integrity.finding.damaged.core.body.config = file pengaturan jurnal utama Anda tidak dapat dibaca dengan benar. pulihkan dari cadangan jika Anda punya.

journal.window.health.integrity.finding.damaged.core.body.entities.retired = catatan entitas yang digabung dan dihapus tidak dapat dibaca dengan benar. pulihkan dari cadangan jika Anda punya.

journal.window.health.integrity.finding.damaged.core.body.facet = file definisi faset tidak dapat dibaca dengan benar. pulihkan dari cadangan atau tinjau faset di pengaturan.

journal.window.health.integrity.finding.damaged.core.body.facets.retired = catatan faset yang digabung dan diganti namanya tidak dapat dibaca dengan benar. pulihkan dari cadangan jika Anda punya.

journal.window.health.integrity.finding.damaged.core.body.other = ada catatan jurnal yang tidak dapat dibaca dengan benar. pulihkan dari cadangan jika Anda punya.

journal.window.health.integrity.finding.damaged.core.title = file catatan jurnal tidak dapat dibaca

journal.window.health.integrity.finding.damaged.transcript.action = { $quantity ->
   *[other] sisihkan baris rusak
}

journal.window.health.integrity.finding.damaged.transcript.body.kept = { $valid_quantity ->
   *[other] { $valid } baris yang dapat dibaca masih utuh.
}

journal.window.health.integrity.finding.damaged.transcript.body.kept.tail = { $valid_quantity ->
   *[other] rusak di akhir file. { $valid } baris yang dapat dibaca masih utuh.
}

journal.window.health.integrity.finding.damaged.transcript.body.none = tidak ditemukan baris yang dapat dibaca di file ini.

journal.window.health.integrity.finding.damaged.transcript.confirm.action = sisihkan

journal.window.health.integrity.finding.damaged.transcript.confirm.body = { $quantity ->
   *[other] jurnal Anda akan memindahkan baris rusak ke file pendamping di folder yang sama dan mempertahankan setiap baris valid. tidak ada yang dihapus.
}

journal.window.health.integrity.finding.damaged.transcript.confirm.title = { $quantity ->
   *[other] sisihkan { $count } baris rusak?
}

journal.window.health.integrity.finding.damaged.transcript.detail = { $path } · { $damaged } rusak · { $valid } valid

journal.window.health.integrity.finding.damaged.transcript.done = { $quantity ->
   *[other] baris rusak dipindahkan ke file pendamping.
}

journal.window.health.integrity.finding.damaged.transcript.title = { $quantity ->
   *[other] { $count } baris rusak dalam file transkrip atau log tersimpan
}

journal.window.health.integrity.finding.heal.recurrence.body = perbaikan berulang dapat berarti drive tempat jurnal Anda berada mulai bermasalah atau program lain sedang menyinkronkan folder yang sama. periksa apakah ada kesalahan pada drive dan pastikan folder jurnal Anda tidak berada di dalam folder sinkronisasi cloud.

journal.window.health.integrity.finding.heal.recurrence.title = jurnal Anda sudah harus memperbaiki dirinya sendiri lebih dari sekali minggu ini

journal.window.health.integrity.finding.low.disk.body = { $free } ruang kosong ({ $used }% terpakai). rekaman baru dan pembaruan pencarian dapat macet jika drive penuh.

journal.window.health.integrity.finding.low.disk.body.short = rekaman baru dan pembaruan pencarian dapat macet jika drive penuh.

journal.window.health.integrity.finding.low.disk.title = ruang mulai menipis di tempat jurnal Anda berada

journal.window.health.integrity.finding.missing.original.action = catat sebagai hilang

journal.window.health.integrity.finding.missing.original.body = file asli ini tidak ada di disk dan tidak ada catatan bahwa file ini dikeluarkan. transkrip atau teks yang tersimpan tetap utuh.

journal.window.health.integrity.finding.missing.original.confirm.action = catat sebagai hilang

journal.window.health.integrity.finding.missing.original.confirm.body = ini membersihkan peringatan untuk entri ini dan mencatat bahwa file asli tidak ada di disk. transkrip atau teks yang tersimpan tetap utuh, dan penyimpanan tetap menghitungnya sebagai hilang tanpa catatan penghapusan.

journal.window.health.integrity.finding.missing.original.confirm.title = catat file asli ini sebagai hilang?

journal.window.health.integrity.finding.missing.original.done = file asli dicatat sebagai hilang.

journal.window.health.integrity.finding.missing.original.title = file asli hilang tanpa catatan penghapusan

journal.window.health.integrity.finding.quarantined.ingest.body = jurnal Anda menyisihkan file masuk ini karena tidak dapat ditempatkan secara otomatis. unduh salinan untuk memeriksanya, atau pindahkan ke tong sampah.

journal.window.health.integrity.finding.quarantined.ingest.confirm.body = ini memindahkan { $file } ke tong sampah, tempat Anda dapat memulihkannya sampai tanggal penghapusan permanennya.

journal.window.health.integrity.finding.quarantined.ingest.confirm.title = pindahkan file yang disisihkan ke tong sampah?

journal.window.health.integrity.finding.quarantined.ingest.done = file yang disisihkan dipindahkan ke tong sampah.

journal.window.health.integrity.finding.quarantined.ingest.download = unduh salinan

journal.window.health.integrity.finding.quarantined.ingest.title = file masuk disisihkan

journal.window.health.integrity.finding.quarantined.ingest.trash = pindahkan ke tong sampah

journal.window.health.integrity.finding.search.action.clear.removed = bersihkan entri pencarian yang dikeluarkan

journal.window.health.integrity.finding.search.action.rebuild = bangun ulang pencarian

journal.window.health.integrity.finding.search.action.update = perbarui pencarian sekarang

journal.window.health.integrity.finding.search.body.check.overdue = jalankan pembaruan pencarian agar perubahan terbaru dan item yang baru dikeluarkan tetap terkini.

journal.window.health.integrity.finding.search.body.edges.failed = pencarian teks lengkap masih berfungsi, tetapi pembaruan keterkaitan gagal berulang kali.

journal.window.health.integrity.finding.search.body.newer.generation = perbarui jurnal Anda agar pencarian dapat terus memperbarui indeks ini.

journal.window.health.integrity.finding.search.body.prune.guarded = banyak hari menghilang sekaligus, sehingga pencarian mempertahankan entrinya kalau-kalau drive belum terhubung. bersihkan entri itu setelah Anda yakin hari-hari itu memang dikeluarkan dengan sengaja.

journal.window.health.integrity.finding.search.body.rebuild = tindakan ini membangun ulang pencarian dari jurnal Anda di latar belakang. pencarian tidak lengkap sampai proses ini selesai, dan tidak ada yang berubah di jurnal Anda.

journal.window.health.integrity.finding.search.body.repeated.rebuild = pembangunan ulang berulang dapat berarti drive tempat jurnal Anda berada mulai bermasalah atau program lain sedang menyinkronkan folder yang sama. periksa apakah ada kesalahan pada drive dan pastikan folder jurnal Anda tidak berada di dalam folder sinkronisasi cloud.

journal.window.health.integrity.finding.search.queued = pembaruan pencarian dalam antrean di latar belakang. Anda dapat meninggalkan tampilan ini.

journal.window.health.integrity.finding.search.running = pembaruan pencarian sudah berjalan.

journal.window.health.integrity.finding.search.title.check.overdue = pemeriksaan pencarian harian belum selesai baru-baru ini

journal.window.health.integrity.finding.search.title.edges.failed = pembaruan keterkaitan untuk pencarian tidak dapat selesai

journal.window.health.integrity.finding.search.title.newer.generation = indeks pencarian ditulis oleh versi jurnal yang lebih baru

journal.window.health.integrity.finding.search.title.prune.guarded = pencarian masih menyimpan entri untuk hari yang dikeluarkan

journal.window.health.integrity.finding.search.title.rebuild = pencarian tidak dapat menyelesaikan pembaruan

journal.window.health.integrity.finding.search.title.repeated.rebuild = pencarian sudah harus membangun ulang dirinya sendiri lebih dari sekali minggu ini

journal.window.health.integrity.finding.trash.original.action = pindahkan file asli ke tong sampah

journal.window.health.integrity.finding.trash.original.confirm.action = pindahkan ke tong sampah

journal.window.health.integrity.finding.trash.original.confirm.body = ini memindahkan { $file } ke tong sampah, tempat Anda dapat memulihkannya sampai tanggal penghapusan permanennya. transkrip atau teks yang tersimpan tetap utuh.

journal.window.health.integrity.finding.trash.original.confirm.title = pindahkan file asli ke tong sampah?

journal.window.health.integrity.finding.trash.original.done = file asli dipindahkan ke tong sampah.

journal.window.health.integrity.finding.trash.original.not.damaged = tidak ada yang dipindahkan. jurnal Anda memeriksa { $file } lagi dan tidak dapat memastikan bahwa file itu rusak.

journal.window.health.integrity.finding.trash.original.not.damaged.unlisted = tidak ada yang dipindahkan. jurnal Anda memeriksa { $file } lagi dan tidak dapat memastikan bahwa file itu rusak, jadi file itu tidak lagi ada di daftar ini.

journal.window.health.integrity.finding.undeclared.facet.action.add = tambahkan ke pengaturan

journal.window.health.integrity.finding.undeclared.facet.action.trash = pindahkan ke tong sampah

journal.window.health.integrity.finding.undeclared.facet.added = "{ $facet }" ditambahkan ke pengaturan.

journal.window.health.integrity.finding.undeclared.facet.confirm.body = ini memindahkan faset "{ $facet }" dan semua yang tersimpan di dalamnya ke tong sampah. transkrip harian dan file asli Anda tetap utuh, dan Anda dapat memulihkannya dari tong sampah sampai tanggal penghapusan permanennya.

journal.window.health.integrity.finding.undeclared.facet.confirm.title = pindahkan "{ $facet }" ke tong sampah?

journal.window.health.integrity.finding.undeclared.facet.trashed = "{ $facet }" dipindahkan ke tong sampah.

journal.window.health.integrity.finding.zero.byte.body = file asli ini berukuran 0 byte di disk, jadi tidak ada isi yang bisa dibuka. pulihkan salinan dari cadangan jika Anda punya, atau pindahkan file ini ke tong sampah. transkrip atau teks yang tersimpan tetap utuh.

journal.window.health.integrity.finding.zero.byte.body.stays = file ini berukuran 0 byte di disk, jadi tidak ada isi yang bisa dibuka. file ini bukan salah satu file asli yang disimpan jurnal Anda untuk segmen ini, jadi tidak bisa dipindahkan ke tong sampah dari sini. pulihkan salinan dari cadangan jika Anda punya.

journal.window.health.integrity.finding.zero.byte.title = file kosong

journal.window.health.integrity.heading = integritas jurnal

journal.window.health.integrity.headline.incomplete = pemeriksaan integritas tidak selesai.

journal.window.health.integrity.headline.maintenance = { $quantity ->
   *[other] { $count } item pemeliharaan untuk ditinjau.
}

journal.window.health.integrity.headline.needs.attention = { $quantity ->
   *[other] { $count } masalah integritas perlu perhatian Anda.
}

journal.window.health.integrity.headline.needs.attention.incomplete = { $quantity ->
   *[other] { $count } masalah integritas ditemukan sejauh ini. { $total_quantity ->
       *[other] pemeriksaan berhenti pada { $checked } dari { $total } hari.
    }
}

journal.window.health.integrity.headline.needs.attention.unreadable = { $quantity ->
   *[other] { $count } masalah integritas ditemukan, dan { $unreadable_quantity ->
       *[other] { $unreadable } hari tidak dapat dibaca.
    }
}

journal.window.health.integrity.headline.not.checked = belum ada pemeriksaan integritas yang dijalankan.

journal.window.health.integrity.headline.ok.checksums.full = catatan jurnal Anda tampak utuh, dan file asli yang terverifikasi cocok.

journal.window.health.integrity.headline.ok.checksums.partial = catatan jurnal Anda tampak utuh, dan file asli yang terverifikasi cocok.

journal.window.health.integrity.headline.ok.routine = catatan jurnal Anda tampak utuh.

journal.window.health.integrity.headline.unavailable = tidak dapat membaca pemeriksaan integritas terbaru.

journal.window.health.integrity.link.open.backup = buka status pencadangan

journal.window.health.integrity.link.open.day = buka { $day }

journal.window.health.integrity.link.open.facets = buka pengaturan faset

journal.window.health.integrity.link.open.import = buka impor

journal.window.health.integrity.link.open.storage = buka pengaturan penyimpanan

journal.window.health.integrity.loading = memeriksa integritas jurnal…

journal.window.health.integrity.maintenance.heading = pemeliharaan

journal.window.health.integrity.maintenance.show.more = { $quantity ->
   *[other] tampilkan { $count } item pemeliharaan lagi
}

journal.window.health.integrity.meta.checked.days = { $quantity ->
   *[other] { $checked } dari { $total } hari diperiksa · { $when }.
}

journal.window.health.integrity.meta.checked.none = belum ada hari untuk diperiksa · { $when }.

journal.window.health.integrity.meta.disk.live = pemeriksaan disk langsung melaporkan ruang hampir habis; hasil pemeriksaan integritas belum tersedia.

journal.window.health.integrity.meta.incomplete.both = { $total_quantity ->
   *[other] { $checked } dari { $total } hari diperiksa sebelum berhenti, dan { $quantity ->
       *[other] { $unreadable } hari tidak dapat dibaca karena kesalahan disk atau izin.
    }
}

journal.window.health.integrity.meta.incomplete.budget = { $total_quantity ->
   *[other] { $checked } dari { $total } hari diperiksa sebelum mencapai batas waktu. { $quantity ->
       *[other] { $remaining } hari belum diperiksa.
    }
}

journal.window.health.integrity.meta.incomplete.unreadable = { $total_quantity ->
   *[other] { $checked } dari { $total } hari diperiksa. { $quantity ->
       *[other] { $unreadable } hari tidak dapat dibaca karena kesalahan disk atau izin.
    }
}

journal.window.health.integrity.older.missing.bulk.action = catat semua sebagai hilang

journal.window.health.integrity.older.missing.bulk.confirm.body = ini mencatat file asli lama yang hilang ini agar tidak lagi muncul di daftar ini. transkrip atau teks yang tersimpan tetap utuh, dan penyimpanan tetap menghitungnya sebagai hilang tanpa catatan penghapusan.

journal.window.health.integrity.older.missing.bulk.confirm.title = { $quantity ->
   *[other] catat semuanya ({ $count }) sebagai hilang?
}

journal.window.health.integrity.older.missing.bulk.done = file asli lama yang hilang dicatat.

journal.window.health.integrity.older.missing.one.confirm.body = ini mencatat file asli lama yang hilang ini agar tidak lagi muncul di daftar ini. transkrip atau teks yang tersimpan tetap utuh, dan penyimpanan tetap menghitungnya sebagai hilang tanpa catatan penghapusan.

journal.window.health.integrity.older.missing.summary = { $quantity ->
   *[other] { $count } entri lama dari masa sebelum catatan penghapusan disimpan kehilangan file aslinya.
}

journal.window.health.integrity.older.missing.trigger = tinjau daftar lama

journal.window.health.integrity.scope.checksums.full = { $quantity ->
   *[other] checksum yang tersimpan pada { $verified } file asli yang dipertahankan telah diverifikasi · { $when }.
}

journal.window.health.integrity.scope.checksums.incomplete = { $total_quantity ->
   *[other] { $verified } dari { $total } file asli tersimpan yang dijangkau sebelum berhenti telah diverifikasi · { $when }. tidak dapat menyelesaikan pemeriksaan semua file asli yang dipertahankan dalam satu putaran.
}

journal.window.health.integrity.scope.checksums.mismatches = { $total_quantity ->
   *[other] { $verified } dari { $total } file asli yang dipertahankan cocok dengan checksum yang tersimpan · { $when }.
}

journal.window.health.integrity.scope.checksums.none = tidak ada file asli yang dipertahankan untuk diverifikasi · { $when }.

journal.window.health.integrity.scope.checksums.partial = { $total_quantity ->
   *[other] { $verified } dari { $total } file asli yang dipertahankan telah diverifikasi · { $when }. { $quantity ->
       *[other] { $older } file lama tidak memiliki checksum tersimpan dan tidak diverifikasi.
    }
}

journal.window.health.integrity.scope.not.checked = jurnal Anda memeriksa catatannya sekali sehari secara otomatis, atau Anda dapat menjalankannya sekarang.

journal.window.health.integrity.scope.routine = pemeriksaan ini membaca struktur catatan, referensi, dan apakah file asli yang diharapkan ada serta tidak kosong. pemeriksaan ini tidak memeriksa ulang isi file asli.

journal.window.health.integrity.scope.unavailable = catatan pemeriksaan yang tersimpan tidak dapat dibuka, sehingga jurnal Anda tidak dapat memastikan apakah catatannya utuh saat ini.

journal.window.health.integrity.scope.unreadable.guidance = periksa izin folder tempat jurnal Anda berada, lalu jalankan pemeriksaan lagi.

journal.window.health.integrity.verify.failed = tidak dapat memverifikasi file asli saat ini. coba lagi.

journal.window.health.label.review.folder.privacy = tinjau privasi folder

journal.window.health.label.view.backup.details = lihat detail cadangan

journal.window.health.label.view.devices = lihat perangkat

journal.window.health.label.view.queued.work = lihat pekerjaan dalam antrean

journal.window.health.label.view.set.aside = lihat item yang disisihkan

journal.window.health.link.label.get.help = minta bantuan →

journal.window.health.link.label.manage.backup = kelola cadangan →

journal.window.health.link.label.view.devices = lihat perangkat →

journal.window.health.local.program.requests = { $quantity ->
   *[other] { $program } · { $count } permintaan · { $last_seen }
}

journal.window.health.logs.a.required.field.is.missing = ada kolom wajib yang belum diisi.

journal.window.health.logs.errors.count = { $quantity ->
   *[other] { $count } kesalahan
}

journal.window.health.logs.failed.to.read.log.file = Gagal membaca file log

journal.window.health.logs.invalid.path = Jalur tidak valid

journal.window.health.logs.labels.logs.level.filter.level = level

journal.window.health.logs.labels.logs.level.option.all.levels = semua level

journal.window.health.logs.labels.logs.level.option.errors.only = hanya kesalahan

journal.window.health.logs.labels.logs.level.option.info.above = info dan di atasnya

journal.window.health.logs.labels.logs.level.option.warnings.errors = peringatan dan kesalahan

journal.window.health.logs.labels.logs.service.filter.service = layanan

journal.window.health.logs.labels.logs.stream.filter.stream = aliran

journal.window.health.logs.lines.count = { $quantity ->
   *[other] { $count } baris
}

journal.window.health.logs.log.file.not.found = File log tidak ditemukan

journal.window.health.logs.missing.path.parameter = Parameter { $slot1 } tidak ada

journal.window.health.logs.service.collapsed = { $line_quantity ->
   *[other] ── { $service } ── ({ $lines } baris, ★ { $error_quantity ->
       *[other] { $errors } kesalahan
    })
}

journal.window.health.logs.that.file.couldn.t.be.read = file itu tidak dapat dibaca.

journal.window.health.logs.that.file.isn.t.available = file itu tidak tersedia.

journal.window.health.logs.that.path.couldn.t.be.used = jalur itu tidak dapat dipakai.

journal.window.health.observe.local.reporting = komputer jurnal Anda belum melapor. menampilkan { $stream }.

journal.window.health.observe.unknown.reporting = belum dapat mengenali komputer jurnal Anda. menampilkan { $stream }.

journal.window.health.ocr.packs.explanation.failed = buka pengaturan profil untuk mencoba lagi.

journal.window.health.ocr.packs.explanation.low.disk = komputer jurnal Anda perlu sekitar { $required } ruang kosong ({ $free } ruang kosong saat ini). kosongkan ruang di sana, lalu coba lagi di pengaturan profil.

journal.window.health.ocr.packs.explanation.low.disk.unknown.free = tidak dapat memeriksa ruang kosong di komputer jurnal Anda; perlu sekitar { $required } ruang kosong. periksa ruang kosong di sana, lalu coba lagi di pengaturan profil.

journal.window.health.ocr.packs.explanation.offline = komputer jurnal Anda tidak dapat menjangkau updates.solstone.app. { $saved } tersimpan sejauh ini; akan dicoba lagi secara otomatis.

journal.window.health.ocr.packs.explanation.offline.manual = { $saved } tersimpan sejauh ini. buka pengaturan profil untuk mencoba lagi setelah komputer jurnal Anda kembali online.

journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = buka pengaturan profil untuk mencoba lagi setelah komputer jurnal Anda kembali online.

journal.window.health.ocr.packs.explanation.offline.zero.saved = komputer jurnal Anda tidak dapat menjangkau updates.solstone.app. akan dicoba lagi secara otomatis.

journal.window.health.ocr.packs.explanation.unknown = status lokal untuk { $language } tidak dapat dibaca saat ini.

journal.window.health.ocr.packs.explanation.waiting.metered = unduhan otomatis dijeda saat komputer jurnal Anda berada di koneksi terukur. hubungkan komputer itu ke jaringan tidak terukur dan mulai unduhan di pengaturan profil, atau pilih tetap unduh di sana.

journal.window.health.ocr.packs.open.settings = buka pengaturan profil

journal.window.health.ocr.packs.row.title = file teks layar dan PDF { $language }

journal.window.health.ocr.packs.state.downloading = mengunduh file teks layar dan PDF { $language }

journal.window.health.ocr.packs.state.downloading.received.only = mengunduh file teks layar dan PDF { $language } ({ $received } diunduh)

journal.window.health.ocr.packs.state.failed = unduhan teks layar dan PDF { $language } tidak dapat selesai

journal.window.health.ocr.packs.state.low.disk = ruang kosong tidak cukup untuk file teks layar dan PDF { $language }

journal.window.health.ocr.packs.state.offline = menunggu untuk mencoba ulang unduhan teks { $language }

journal.window.health.ocr.packs.state.offline.manual = tidak dapat menjangkau updates.solstone.app untuk file teks { $language }

journal.window.health.ocr.packs.state.unknown = tidak dapat memeriksa file teks layar dan PDF { $language }

journal.window.health.ocr.packs.state.verifying = memeriksa file teks layar dan PDF { $language }

journal.window.health.ocr.packs.state.waiting.metered = unduhan teks { $language } dijeda di jaringan terukur

journal.window.health.option.label.all.services = semua layanan

journal.window.health.option.label.all.streams = semua aliran

journal.window.health.option.label.log = log

journal.window.health.option.label.stderr = stderr

journal.window.health.option.label.stdout = stdout

journal.window.health.report.failed = Laporan kesehatan sistem gagal

journal.window.health.report.invalid = Nilai permintaan tidak valid

journal.window.health.report.missing = Kolom wajib belum diisi

journal.window.health.report.unavailable = laporan kesehatan sistem tidak tersedia

journal.window.health.schedule.names.brain.processing.check = pemeriksaan pemrosesan

journal.window.health.schedule.names.cadence.processing.schedule = jadwal pemrosesan

journal.window.health.schedule.names.facet.candidates.facet.suggestions = saran faset

journal.window.health.schedule.names.heartbeat.journal.review = tinjauan jurnal

journal.window.health.schedule.names.maintenance.backup.offload.original.media.cleanup = pembersihan media asli

journal.window.health.schedule.names.maintenance.backup.prune.backup.cleanup = pembersihan cadangan

journal.window.health.schedule.names.maintenance.backup.run.backup = cadangan

journal.window.health.schedule.names.maintenance.backup.verify.backup.check = pemeriksaan acak cadangan

journal.window.health.schedule.names.maintenance.health.mark.raw.original.media.review = tinjauan media asli

journal.window.health.schedule.names.maintenance.health.prune.logs.log.cleanup = pembersihan log

journal.window.health.schedule.names.maintenance.retention.owner.voice.audio.deletion.catch.up = penghapusan audio yang tertinggal

journal.window.health.schedule.names.maintenance.speakers.backfill.labels.speaker.naming.catch.up = penamaan pembicara yang tertinggal

journal.window.health.schedule.names.maintenance.speakers.backfill.pool.voice.list.catch.up = pengisian daftar suara yang tertinggal

journal.window.health.schedule.names.maintenance.speakers.candidate.pair.speaker.suggestions = saran pembicara

journal.window.health.schedule.names.maintenance.speakers.consolidate.pool.speaker.cleanup = pembersihan pembicara

journal.window.health.schedule.names.maintenance.speakers.discover.voices.voice.discovery = penemuan suara

journal.window.health.schedule.names.maintenance.speakers.name.variants.speaker.name.suggestions = saran nama pembicara

journal.window.health.schedule.names.maintenance.trash.erase.trash.erase = menghapus permanen sampah kedaluwarsa

journal.window.health.schedule.next.duration = dalam { $duration }

journal.window.health.schedule.next.named = berikutnya: { $name } { $when }

journal.window.health.schedule.next.unnamed = proses terjadwal berikutnya { $when }

journal.window.health.schedule.summary.due = { $due_quantity ->
   *[other] { $scheduled_quantity ->
       *[other] { $count } terjadwal
    } · { $due } jatuh tempo sekarang
}

journal.window.health.schedule.summary.idle = { $quantity ->
   *[other] { $count } terjadwal
}

journal.window.health.schedule.summary.next = { $quantity ->
   *[other] { $count } terjadwal · berikutnya { $when }
}

journal.window.health.search.checked.elapsed = { $quantity ->
   *[other] terakhir diperiksa { $count } jam yang lalu
}

journal.window.health.search.checked.recent = terakhir diperiksa kurang dari satu jam yang lalu

journal.window.health.search.checked.removed = { $quantity ->
   *[other] { $count } dikeluarkan dari pencarian
}

journal.window.health.search.checked.updated = { $quantity ->
   *[other] { $count } diperbarui di pencarian
}

journal.window.health.search.queued = { $quantity ->
   *[other] { $count } pembaruan dalam antrean
}

journal.window.health.search.removals = { $quantity ->
   *[other] { $count } item masih menunggu dikeluarkan
}

journal.window.health.search.summary.details = { $status } { $details }.

journal.window.health.section.heading.backup = cadangan

journal.window.health.section.heading.checking.device.activity = memeriksa aktivitas perangkat…

journal.window.health.section.heading.journal.status.details = detail status jurnal

journal.window.health.section.heading.processing = pemrosesan

journal.window.health.section.heading.programs.using.the.older.local.connection = program yang memakai koneksi lokal lama

journal.window.health.section.heading.right.now = sekarang

journal.window.health.section.heading.set.aside.work = pekerjaan yang disisihkan

journal.window.health.section.heading.work.in.your.journal = pekerjaan di jurnal Anda

journal.window.health.service.names.convey.web.interface = antarmuka web

journal.window.health.service.names.cortex.model.runtime = runtime model

journal.window.health.service.names.importer.file.importer = pengimpor file

journal.window.health.service.names.mcp = relai solstone.me

journal.window.health.service.names.mcp.local.door = koneksi agen langsung

journal.window.health.service.names.observe.screen.audio = layar dan audio

journal.window.health.service.names.parakeet.transcription = transkripsi

journal.window.health.service.names.schedule.task.scheduler = penjadwal tugas

journal.window.health.service.names.sense.media.processor = pemroses media

journal.window.health.service.names.spl.private.network = jaringan pribadi

journal.window.health.service.names.supervisor.system.manager = pengelola sistem

journal.window.health.service.names.think.background.analysis = analisis di latar belakang

journal.window.health.speech.packs.explanation.failed = buka pengaturan transkripsi untuk mencoba lagi.

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = audio yang menunggu tetap di jurnal Anda dan tidak dikirim ke luar. alihkan transkripsi audio ke komputer jurnal Anda di halaman pemikiran untuk menjalankan uji coba lokal { $language }.

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = audio yang menunggu tetap di jurnal Anda dan tidak dikirim ke luar.

journal.window.health.speech.packs.explanation.low.disk = perlu sekitar { $required } ruang kosong di komputer jurnal Anda ({ $free } ruang kosong saat ini). kosongkan ruang di sana, lalu coba lagi di pengaturan transkripsi.

journal.window.health.speech.packs.explanation.manual = unduhan otomatis paket ucapan dinonaktifkan untuk jurnal ini. instal { $language } di pengaturan transkripsi.

journal.window.health.speech.packs.explanation.metered = unduhan otomatis dijeda di koneksi terukur. komputer jurnal Anda akan mengunduh file ucapan { $language } di jaringan tidak terukur untuk rekaman yang menunggu atau rekaman baru yang disetel ke { $language }, atau Anda dapat memulai unduhan di pengaturan transkripsi.

journal.window.health.speech.packs.explanation.offline = komputer jurnal Anda tidak dapat menjangkau updates.solstone.app. { $saved } tersimpan sejauh ini; akan dicoba lagi secara otomatis.

journal.window.health.speech.packs.explanation.offline.zero.saved = komputer jurnal Anda tidak dapat menjangkau updates.solstone.app. akan dicoba lagi secara otomatis.

journal.window.health.speech.packs.explanation.suppressed = { $language } dikeluarkan atau dibatalkan untuk jurnal ini. instal di pengaturan transkripsi, atau ubah bahasa rekaman yang menunggu di tampilan kenangan.

journal.window.health.speech.packs.explanation.unknown = status lokal untuk { $language } tidak dapat dibaca saat ini.

journal.window.health.speech.packs.explanation.unknown.generic = status file ucapan lokal tidak dapat dibaca saat ini.

journal.window.health.speech.packs.explanation.unsupported.language = transkripsi { $language } tidak tersedia di rilis ini. rekaman yang menunggu tetap di jurnal Anda.

journal.window.health.speech.packs.explanation.update.failed = file ucapan { $language } yang terinstal tetap mentranskripsi seperti biasa. buka pengaturan transkripsi untuk mencoba ulang pembaruan.

journal.window.health.speech.packs.explanation.update.metered = file ucapan { $language } yang terinstal tetap mentranskripsi seperti biasa. buka pengaturan transkripsi untuk mengunduh pembaruan di koneksi terukur, atau tunggu jaringan tidak terukur.

journal.window.health.speech.packs.open.settings = buka pengaturan transkripsi

journal.window.health.speech.packs.open.thinking = buka pemikiran

journal.window.health.speech.packs.open.transcripts = lihat di kenangan

journal.window.health.speech.packs.row.title = file ucapan { $language }

journal.window.health.speech.packs.state.downloading = mengunduh file ucapan { $language }

journal.window.health.speech.packs.state.downloading.received.only = mengunduh file ucapan { $language } ({ $received } diunduh)

journal.window.health.speech.packs.state.failed = penyiapan ucapan { $language } tidak dapat selesai

journal.window.health.speech.packs.state.hosted.unavailable = pemrosesan rahasia tidak mentranskripsikan { $language }

journal.window.health.speech.packs.state.low.disk = ruang disk tidak cukup untuk file ucapan { $language }

journal.window.health.speech.packs.state.manual = file ucapan { $language } tidak terinstal

journal.window.health.speech.packs.state.metered = unduhan { $language } dijeda di jaringan terukur

journal.window.health.speech.packs.state.offline = menunggu untuk mencoba lagi unduhan { $language }

journal.window.health.speech.packs.state.suppressed = file ucapan { $language } dinonaktifkan untuk jurnal ini

journal.window.health.speech.packs.state.target.unsupported = komputer jurnal Anda tidak dapat menjalankan transkripsi lokal { $language }

journal.window.health.speech.packs.state.unknown = tidak dapat memeriksa file ucapan { $language }

journal.window.health.speech.packs.state.unknown.generic = tidak dapat memeriksa file ucapan

journal.window.health.speech.packs.state.unsupported.language = transkripsi { $language } tidak tersedia

journal.window.health.speech.packs.state.update.failed = file ucapan { $language } berfungsi (pembaruan tidak dapat selesai)

journal.window.health.speech.packs.state.update.metered = file ucapan { $language } berfungsi (pembaruan dijeda di jaringan terukur)

journal.window.health.speech.packs.state.verifying = memeriksa file ucapan { $language }

journal.window.health.speech.packs.waiting = { $count ->
   *[other] { $count } rekaman menunggu
}

journal.window.health.speech.setup.copy.explanation.automatic.setup.is.waiting.to.try = penyiapan otomatis menunggu untuk mencoba lagi.

journal.window.health.speech.setup.copy.explanation.local.speech.recognition.isn.t.ready = pengenalan ucapan lokal belum siap.

journal.window.health.speech.setup.copy.explanation.setup.hasn.t.started.yet = penyiapan belum dimulai.

journal.window.health.speech.setup.copy.explanation.setup.was.cancelled = penyiapan dibatalkan.

journal.window.health.speech.setup.copy.explanation.speech.recognition.setup.couldn.t.be = penyiapan pengenalan ucapan tidak dapat diperiksa.

journal.window.health.speech.setup.copy.state.checking.the.download = memeriksa unduhan

journal.window.health.speech.setup.copy.state.downloading = mengunduh

journal.window.health.speech.setup.copy.state.installing = menginstal

journal.window.health.speech.setup.copy.state.setup.couldn.t.finish = penyiapan tidak dapat selesai

journal.window.health.speech.setup.copy.state.setup.needs.attention = penyiapan perlu perhatian

journal.window.health.speech.setup.copy.state.setup.paused = penyiapan dijeda

journal.window.health.speech.setup.copy.state.status.unavailable = status tidak tersedia

journal.window.health.speech.setup.copy.state.waiting.for.setup = menunggu penyiapan

journal.window.health.speech.setup.copy.summary.setup.details = detail penyiapan

journal.window.health.speech.setup.copy.summary.show.recovery.steps = tampilkan langkah pemulihan

journal.window.health.speech.setup.download.bytes = { $received } dari { $total }

journal.window.health.status.active = aktif

journal.window.health.status.activity.processing = pemrosesan aktivitas

journal.window.health.status.adding = menambahkan data

journal.window.health.status.all.queued.work = semua pekerjaan dalam antrean

journal.window.health.status.an.unnamed.device = perangkat tanpa nama

journal.window.health.status.audio.muted = audio dibisukan

journal.window.health.status.checking = memeriksa

journal.window.health.status.crashed = berhenti mendadak

journal.window.health.status.daily.processing = pemrosesan harian

journal.window.health.status.day = hari

journal.window.health.status.default = default

journal.window.health.status.delivery.unknown = pengiriman tidak diketahui

journal.window.health.status.didn.t.finish = tidak selesai

journal.window.health.status.didn.t.finish.importing = tidak selesai diimpor

journal.window.health.status.due.now = jatuh tempo sekarang

journal.window.health.status.facet = faset

journal.window.health.status.finishing.activities = menyelesaikan aktivitas

journal.window.health.status.finishing.older.days = menyelesaikan hari-hari sebelumnya

journal.window.health.status.idle = tidak ada aktivitas

journal.window.health.status.import = impor

journal.window.health.status.imports = impor

journal.window.health.status.just.now = baru saja

journal.window.health.status.loading = memuat

journal.window.health.status.loading.variant2 = memuat…

journal.window.health.status.mode = mode

journal.window.health.status.never.reported = tidak pernah melapor

journal.window.health.status.no.devices = tidak ada perangkat

journal.window.health.status.no.recorded.days = belum ada hari

journal.window.health.status.not.adding = tidak menambahkan data

journal.window.health.status.ok = ok

journal.window.health.status.organizing.segments = menata segmen…

journal.window.health.status.power.saving = hemat daya

journal.window.health.status.processing = memproses…

journal.window.health.status.queued.processing = pemrosesan dalam antrean

journal.window.health.status.quiet = sepi

journal.window.health.status.recent.days = hari-hari terakhir

journal.window.health.status.retrying = mencoba lagi

journal.window.health.status.running.variant2 = berjalan…

journal.window.health.status.screen.locked = layar terkunci

journal.window.health.status.search.updates = pembaruan pencarian

journal.window.health.status.segment = segmen

journal.window.health.status.segment.processing = pemrosesan segmen

journal.window.health.status.setup.details = detail penyiapan

journal.window.health.status.starting = memulai…

journal.window.health.status.today = hari ini

journal.window.health.status.transcribing.audio = mentranskripsi audio…

journal.window.health.status.unavailable = tidak tersedia

journal.window.health.status.under.a.minute = kurang dari satu menit

journal.window.health.status.unknown = tidak diketahui

journal.window.health.status.unnamed = tanpa nama

journal.window.health.status.updating.older.days = memperbarui hari-hari sebelumnya

journal.window.health.status.uploads.rejected = unggahan ditolak

journal.window.health.status.warning.services.retrying = peringatan, layanan mencoba lagi

journal.window.health.status.weekly.reflection = refleksi mingguan

journal.window.health.status.working = memproses…

journal.window.health.storage.privacy.accept = pertahankan di drive ini

journal.window.health.storage.privacy.accepted = Anda memilih menyimpan jurnal Anda di drive ini, tempat akun lain di komputer jurnal Anda mungkin dapat membacanya.

journal.window.health.storage.privacy.changed = penyimpanan jurnal Anda berubah. silakan muat ulang halaman ini sebelum memilih.

journal.window.health.storage.privacy.heading = privasi folder jurnal

journal.window.health.storage.privacy.private = folder jurnal Anda bersifat pribadi bagi akun Anda di komputer jurnal.

journal.window.health.storage.privacy.save.failed = pilihan Anda tidak dapat disimpan. silakan coba lagi.

journal.window.health.storage.privacy.unavailable = privasi folder jurnal Anda tidak dapat diperiksa.

journal.window.health.storage.privacy.warning = akun lain di komputer jurnal Anda mungkin dapat membaca jurnal Anda. foldernya tidak dapat dibuat pribadi di drive ini. Anda dapat menyimpannya di drive ini atau memindahkannya ke drive yang menjaga folder tetap pribadi.

journal.window.health.talent.names.entities.detection.entity.detection = deteksi entitas

journal.window.health.talent.names.entities.entity.observer.entity.facts = fakta entitas

journal.window.health.talent.names.entities.possible.names.possible.names = kemungkinan nama

journal.window.health.talent.names.screen.screen.descriptions = deskripsi layar

journal.window.health.text.checking.backup.status = memeriksa status pencadangan…

journal.window.health.thinking.brain.checked = { $lane }, diperiksa { $age }

journal.window.health.thinking.brain.reason = { $lane }: { $reason }

journal.window.health.thinking.check.progress.runs = proses: { $completed } / { $total }

journal.window.health.thinking.check.progress.segments = segmen: { $completed } / { $total }

journal.window.health.thinking.check.running = berjalan: { $agents }

journal.window.health.thinking.last.run.finished = proses terakhir selesai { $age }

journal.window.health.thinking.recent.errors = { $quantity ->
   *[other] { $count } kesalahan terbaru
}

journal.window.health.thinking.tokens.today = { $quantity ->
   *[other] { $count } token digunakan hari ini
}

journal.window.health.visible.text.active.imports = impor aktif

journal.window.health.visible.text.active.runs = proses aktif

journal.window.health.visible.text.all.services.running = semua layanan berjalan

journal.window.health.visible.text.audio = audio

journal.window.health.visible.text.audio.transcription = transkripsi audio

journal.window.health.visible.text.background.analysis = analisis di latar belakang

journal.window.health.visible.text.check.again = periksa lagi

journal.window.health.visible.text.checking.backup.status = memeriksa status pencadangan…

journal.window.health.visible.text.checking.journal.backlog = memeriksa antrean jurnal…

journal.window.health.visible.text.checking.processing = memeriksa pemrosesan…

journal.window.health.visible.text.checking.this.work = memeriksa pekerjaan ini…

journal.window.health.visible.text.checking.what.is.left = memeriksa apa yang tersisa…

journal.window.health.visible.text.clear = bersihkan

journal.window.health.visible.text.clock.skew = jam tidak akurat

journal.window.health.visible.text.couldn.t.check.thinking.errors.today = tidak dapat memeriksa kesalahan pemikiran hari ini.

journal.window.health.visible.text.default = default

journal.window.health.visible.text.dismiss = tutup

journal.window.health.visible.text.error = kesalahan

journal.window.health.visible.text.error.today = kesalahan hari ini

journal.window.health.visible.text.errors.today = kesalahan hari ini

journal.window.health.visible.text.everything.is.idle = semuanya tanpa aktivitas

journal.window.health.visible.text.finishing.older.recordings.and.day.updates = penyelesaian segmen lama dan pembaruan hari menggunakan model pilihan Anda dan dapat menambah biaya dari penyedia Anda. pekerjaan hari ini didahulukan.

journal.window.health.visible.text.health = kesehatan sistem

journal.window.health.visible.text.hide = ▼ sembunyikan

journal.window.health.visible.text.idle = tidak ada aktivitas

journal.window.health.visible.text.journal.source = sumber jurnal

journal.window.health.visible.text.local.speech.recognition = pengenalan ucapan lokal

journal.window.health.visible.text.log.file = file log

journal.window.health.visible.text.log.updates.may.be.delayed = pembaruan log mungkin tertunda

journal.window.health.visible.text.no.matching.recent.errors.yet = belum ada kesalahan terbaru yang cocok.

journal.window.health.visible.text.no.recent.errors = tidak ada kesalahan terbaru

journal.window.health.visible.text.no.recent.errors.variant2 = tidak ada kesalahan terbaru.

journal.window.health.visible.text.none.since.this.journal.started = tidak ada sejak jurnal ini dimulai.

journal.window.health.visible.text.ok = ok

journal.window.health.visible.text.older.work.is.allowed.to.use = pekerjaan lama diizinkan memakai model pilihan Anda, yang dapat menambah biaya dari penyedia Anda. pekerjaan hari ini didahulukan.

journal.window.health.visible.text.on.the.computer.running.your.journal = di komputer yang menjalankan jurnal Anda:

journal.window.health.visible.text.processing.details = detail pemrosesan

journal.window.health.visible.text.processing.status.unavailable = status pemrosesan tidak tersedia.

journal.window.health.visible.text.programs.that.reach.your.journal.without = program yang terhubung ke jurnal Anda tanpa browser, sejak jurnal Anda dimulai. daftar ini tetap di komputer jurnal Anda.

journal.window.health.visible.text.queued.work.status.is.unavailable = status pekerjaan dalam antrean tidak tersedia.

journal.window.health.visible.text.queues = antrean

journal.window.health.visible.text.recent.errors = Kesalahan terbaru

journal.window.health.visible.text.retry = coba lagi

journal.window.health.visible.text.retry.failed = percobaan ulang gagal

journal.window.health.visible.text.retry.sent = percobaan ulang dikirim

journal.window.health.visible.text.retrying = mencoba lagi…

journal.window.health.visible.text.run.id = id proses

journal.window.health.visible.text.running = berjalan

journal.window.health.visible.text.saving.your.choice = menyimpan pilihan Anda…

journal.window.health.visible.text.scene.analysis = analisis adegan

journal.window.health.visible.text.schedules = jadwal

journal.window.health.visible.text.screen = layar

journal.window.health.visible.text.service.logs = log layanan

journal.window.health.visible.text.service.status.unavailable = status layanan tidak tersedia

journal.window.health.visible.text.services = layanan

journal.window.health.visible.text.services.need.attention = layanan perlu perhatian

journal.window.health.visible.text.services.retrying = layanan mencoba lagi

journal.window.health.visible.text.show = ▶ tampilkan

journal.window.health.visible.text.some.services.slow.to.respond = beberapa layanan lambat merespons

journal.window.health.visible.text.sources.adding.to.your.journal = sumber yang menambahkan data ke jurnal Anda

journal.window.health.visible.text.stale = usang

journal.window.health.visible.text.status = status

journal.window.health.visible.text.system.activity = aktivitas sistem

journal.window.health.visible.text.system.vitals = kondisi sistem

journal.window.health.visible.text.taking.in.your.screen = menerima layar Anda

journal.window.health.visible.text.tasks.variant2 = tugas

journal.window.health.visible.text.technical.details = detail teknis

journal.window.health.visible.text.terminal.sessions = sesi terminal

journal.window.health.visible.text.the.journal.has.not.finished.checking = jurnal belum selesai memeriksa pekerjaannya. biarkan tetap berjalan untuk melihat progres di sini.

journal.window.health.visible.text.the.retry.could.not.be.saved = percobaan ulang tidak dapat disimpan. coba lagi.

journal.window.health.visible.text.thinking = pemikiran

journal.window.health.visible.text.this.list.could.not.be.read = daftar ini tidak dapat dibaca. coba lagi sebentar lagi.

journal.window.health.visible.text.this.work.could.not.be.retried = pekerjaan ini tidak dapat dicoba lagi.

journal.window.health.visible.text.try.again = coba lagi

journal.window.health.visible.text.unavailable = tidak tersedia

journal.window.health.visible.text.unknown = tidak diketahui

journal.window.health.visible.text.unnamed.device = perangkat tanpa nama

journal.window.health.visible.text.updates.are.slow = pembaruan lambat

journal.window.health.visible.text.view.logs = lihat log

journal.window.health.visible.text.waiting = menunggu…

journal.window.health.visible.text.waiting.for.live.updates = menunggu pembaruan langsung

journal.window.health.visible.text.warning = peringatan

journal.window.health.visible.text.what.s.going.into.your.journal = yang masuk ke jurnal Anda

journal.window.health.visible.text.your.choice.could.not.be.saved = pilihan Anda tidak dapat disimpan. coba lagi.

journal.window.health.visible.text.your.choice.could.not.be.saved.variant2 = pilihan Anda tidak dapat disimpan. silakan coba lagi.

journal.window.health.visible.text.your.devices = perangkat Anda

journal.window.health.visible.text.your.request.is.saved = permintaan Anda disimpan.

journal.window.health.vitals.connection.quiet.since = tidak ada pembaruan selama { $duration }

journal.window.health.vitals.connection.updated = diperbarui { $age }

journal.window.health.vitals.health.accessible = kesehatan sistem: { $status }

journal.window.health.vitals.heartbeat.stopped = { $quantity ->
   *[other] { $warning_start }{ $count } proses jurnal berhenti melakukan kontak:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
}

journal.window.health.vitals.heartbeat.warning = { $quantity ->
   *[other] peringatan, { $count } proses jurnal berhenti melakukan kontak
}

journal.window.health.vitals.queues.accessible = antrean: { $status }

journal.window.health.vitals.schedules.accessible = jadwal: { $status }

journal.window.health.vitals.schedules.count = { $quantity ->
   *[other] { $count } terjadwal
}

journal.window.health.vitals.service.active = { $service }: aktif

journal.window.health.vitals.service.crashed = { $service }: berhenti mendadak

journal.window.health.vitals.service.retrying = { $service }: mencoba lagi (mencoba lagi)

journal.window.health.vitals.service.retrying.label = { $service } (mencoba lagi)

journal.window.health.vitals.services.accessible = layanan: { $status }

journal.window.health.vitals.services.active = { $quantity ->
   *[other] { $count } aktif
}

journal.window.health.vitals.services.attention = { $quantity ->
   *[other] { $count } perlu perhatian
}

journal.window.health.vitals.services.retrying = { $quantity ->
   *[other] { $count } mencoba lagi
}

journal.window.health.vitals.status.accessible = status: { $status }

journal.window.health.vitals.tasks.accessible = tugas: { $status }

journal.window.health.vitals.tasks.active = { $quantity ->
   *[other] { $count } aktif
}

journal.window.health.vitals.thinking.accessible = pemikiran: { $status }

journal.window.health.vitals.thinking.running = { $quantity ->
   *[other] { $count } berjalan
}

journal.window.health.window.explanation.analysis.has.failed.repeatedly = analisis gagal berulang kali.

journal.window.health.window.explanation.choose.a.model.in.thinking.before = pilih model di halaman pemikiran sebelum pekerjaan ini dapat dijalankan.

journal.window.health.window.explanation.error.services.need.attention = kesalahan, layanan perlu perhatian

journal.window.health.window.explanation.in.under.a.minute = dalam kurang dari satu menit

journal.window.health.window.explanation.last.added.from.future = tambahan terakhir dari masa depan

journal.window.health.window.explanation.last.seen.from.future = terakhir terlihat dari masa depan

journal.window.health.window.explanation.network.error.loading.log.file = kesalahan jaringan saat memuat file log

journal.window.health.window.explanation.no.older.history.to.check = tidak ada riwayat lama untuk diperiksa

journal.window.health.window.explanation.older.history.is.still.catching.up = riwayat lama masih mengejar ketertinggalan

journal.window.health.window.explanation.ran.into.a.problem = mengalami masalah

journal.window.health.window.explanation.reload.to.try.again = muat ulang untuk mencoba lagi.

journal.window.health.window.explanation.the.model.repeatedly.returned.an.unusable = model berulang kali mengembalikan hasil yang tidak dapat dipakai.

journal.window.health.window.explanation.the.recording.could.not.be.read = rekaman tidak dapat dibaca. ganti sumbernya sebelum mencoba lagi.

journal.window.health.window.explanation.the.recording.has.no.audio.stream = rekaman tidak memiliki aliran audio.

journal.window.health.window.explanation.this.processing.step.has.been.set = langkah pemrosesan ini disisihkan.

journal.window.health.window.explanation.this.recording.exceeds.the.audio.processing = rekaman ini melampaui batas pemrosesan audio di perangkat ini. file asli tetap disimpan. gunakan rekaman yang lebih pendek, kurangi trek audionya, atau proses di komputer.

journal.window.health.window.explanation.this.recording.is.larger.than.the = rekaman ini lebih besar dari batas 16 MiB di perangkat ini. file asli tetap disimpan. gunakan rekaman yang lebih kecil atau proses di komputer.

journal.window.health.window.explanation.waiting.before.another.attempt = menunggu sebelum percobaan lain.

journal.window.health.window.explanation.waiting.for.permission.to.process.older = menunggu izin untuk memproses pekerjaan lama.

journal.window.health.window.explanation.waiting.for.the.recordings.on.this = menunggu segmen untuk tanggal ini.

journal.window.health.window.explanation.your.requests.and.yesterday = permintaan Anda dan kemarin

journal.window.health.work.allow.confirm.body.counted = { $recording_quantity ->
   *[other] tindakan ini memproses { $recordings } segmen lama dan { $output_quantity ->
       *[other] { $day_outputs } tulisan harian menggunakan model pilihan Anda, yang dapat menambah biaya dari penyedia Anda. pekerjaan hari ini didahulukan. Anda tidak akan ditanya lagi.
    }
}

journal.window.health.work.allow.confirm.body.generic = tindakan ini memproses segmen lama dan tulisan harian menggunakan model pilihan Anda, yang dapat menambah biaya dari penyedia Anda. pekerjaan hari ini didahulukan. Anda tidak akan ditanya lagi.

journal.window.health.work.allow.confirm.cancel = tetap menunggu

journal.window.health.work.allow.confirm.title = izinkan model pilihan Anda memproses pekerjaan lama?

journal.window.health.work.backfill.heading = impor dan riwayat lama

journal.window.health.work.backfill.pause = jeda

journal.window.health.work.backfill.paused = { $quantity ->
   *[other] dijeda pada { $done } dari { $total } item. hari-hari terakhir tetap diproses.
}

journal.window.health.work.backfill.paused.empty = dijeda. hari-hari terakhir tetap diproses.

journal.window.health.work.backfill.progress = { $quantity ->
   *[other] { $done } dari { $total } item selesai. hari-hari terakhir didahulukan.
}

journal.window.health.work.backfill.resume = lanjutkan

journal.window.health.work.backfill.wait.battery = komputer yang menjalankan jurnal Anda memakai baterai, jadi pemrosesan dijeda.

journal.window.health.work.backfill.wait.daily = beberapa item menunggu tulisan hari itu.

journal.window.health.work.backfill.wait.email = jurnal Anda memeriksa file dalam percakapan email lama saat email disinkronkan.

journal.window.health.work.backfill.wait.emailaction = buka sumber email untuk melihat yang perlu perhatian Anda.

journal.window.health.work.backfill.wait.model = pilih model di halaman pemikiran untuk melanjutkan pemrosesan.

journal.window.health.work.backfill.wait.offhours = item lama menunggu pemrosesan di luar jam aktif.

journal.window.health.work.backfill.wait.restore = pemrosesan menunggu jurnal Anda selesai dipulihkan.

journal.window.health.work.backfill.wait.retry = jurnal Anda akan mencoba beberapa item lagi setelah menunggu sebentar.

journal.window.health.work.backfill.wait.schedule = pilih kapan jurnal Anda dapat memproses item lama.

journal.window.health.work.backfill.wait.sleep = pemrosesan menunggu komputer yang menjalankan jurnal Anda bangun.

journal.window.health.work.backfill.wait.unreadable = jurnal Anda tidak dapat membaca pengaturan pemrosesannya.

journal.window.health.work.band.activities = { $quantity ->
   *[other] { $count } aktivitas tersisa
}

journal.window.health.work.band.owner.requests = { $quantity ->
   *[other] { $count } permintaan untuk mengulang hari
}

journal.window.health.work.band.paused = dijeda

journal.window.health.work.band.permission = { $quantity ->
   *[other] { $count } menunggu izin
}

journal.window.health.work.band.progress = { $recordings_ready_quantity ->
   *[other] { $band }: { $recordings_ready } segmen siap, { $recordings_left_quantity ->
       *[other] { $recordings_left } tersisa
    }; { $outputs_ready_quantity ->
       *[other] { $outputs_ready } output harian siap
    }, { $outputs_left_quantity ->
       *[other] { $outputs_left } tersisa
    }.
}

journal.window.health.work.band.progress.details = { $recordings_ready_quantity ->
   *[other] { $band }: { $recordings_ready } segmen siap, { $recordings_left_quantity ->
       *[other] { $recordings_left } tersisa
    }; { $outputs_ready_quantity ->
       *[other] { $outputs_ready } output harian siap
    }, { $outputs_left_quantity ->
       *[other] { $outputs_left } tersisa
    }; { $details }.
}

journal.window.health.work.band.recordings = { $quantity ->
   *[other] { $count } menunggu segmen
}

journal.window.health.work.done = jurnal Anda sudah terkini, mundur hingga { $day }.

journal.window.health.work.done.aside = jurnal Anda sudah terkini, mundur hingga { $day }, kecuali item yang disisihkan di bawah.

journal.window.health.work.hold.allow.older.work = izinkan pekerjaan lama →

journal.window.health.work.hold.backfill.consolidation.failed = beberapa pembaruan tidak dapat selesai.

journal.window.health.work.hold.backfill.consolidation.label = entitas riwayat lama

journal.window.health.work.hold.backfill.consolidation.unreadable = status pembaruan tidak dapat dibaca.

journal.window.health.work.hold.day.count = { $quantity ->
   *[other] { $day }: { $count } langkah tidak selesai.
}

journal.window.health.work.hold.day.steps = { $quantity ->
   *[other] { $day }: { $count } langkah tidak selesai ({ $steps }).
}

journal.window.health.work.hold.files.aside = { $quantity ->
   *[other] { $days_quantity ->
       *[other] { $count } file dari { $days } hari tidak dapat diproses, dan mencoba lagi tidak akan membantu.
    }
}

journal.window.health.work.hold.open.transcripts = buka di kenangan

journal.window.health.work.hold.page = halaman { $page } dari { $pages }

journal.window.health.work.hold.reason = { $item }: { $reason }

journal.window.health.work.hold.reason.count = { $quantity ->
   *[other] { $item } · { $count } item: { $reason }
}

journal.window.health.work.hold.retry.all.body = { $quantity ->
   *[other] { $count } item yang disisihkan akan dicoba lagi. item mana pun yang masih tidak dapat dijalankan tetap disisihkan.
}

journal.window.health.work.hold.retry.all.cancel = biarkan tetap disisihkan

journal.window.health.work.hold.retry.all.charge = penyedia Anda mungkin mengenakan biaya untuk setiap item yang dijalankan.

journal.window.health.work.hold.retry.all.confirm = { $quantity ->
   *[other] coba lagi { $count } item
}

journal.window.health.work.hold.retry.all.open = { $quantity ->
   *[other] coba lagi semuanya ({ $count })
}

journal.window.health.work.hold.retry.all.progress = { $quantity ->
   *[other] memeriksa { $done } dari { $total }…
}

journal.window.health.work.hold.retry.all.result = { $total_quantity ->
   *[other] { $saved_quantity ->
       *[other] { $saved } dari { $total } disimpan untuk dicoba lagi.
    }
}

journal.window.health.work.hold.see.what.went.wrong = lihat masalahnya →

journal.window.health.work.hold.silent.files = { $quantity ->
   *[other] { $day }: { $count } file tidak memiliki trek audio, jadi mencoba lagi tidak akan membantu.
}

journal.window.health.work.hold.stale = pekerjaan yang disisihkan terakhir diperiksa { $checked_at }. memeriksa statusnya lagi.

journal.window.health.work.hold.summary.all = { $quantity ->
   *[other] { $total } item ditahan di seluruh jurnal Anda.
}

journal.window.health.work.hold.summary.aside = { $quantity ->
   *[other] { $total } item disisihkan di seluruh jurnal Anda.
}

journal.window.health.work.hold.summary.retryable = { $total_quantity ->
   *[other] { $total } item disisihkan di seluruh jurnal Anda · { $retryable } dapat dicoba lagi.
}

journal.window.health.work.hold.tasks.current = { $quantity ->
   *[other] { $scope }: { $count } tugas ditahan untuk pemeriksaan keamanan.
}

journal.window.health.work.hold.tasks.last.check = { $quantity ->
   *[other] { $scope }: { $count } tugas ditahan saat pemeriksaan terakhir.
}

journal.window.health.work.hold.unavailable = status pekerjaan dalam antrean tidak tersedia. status terakhir diketahui, diperiksa { $checked_at }.

journal.window.health.work.hold.unreadable.files = { $quantity ->
   *[other] { $day }: { $count } file tidak dapat dibaca, dan mencoba lagi tidak akan membantu.
}

journal.window.health.work.inspection.complete = { $quantity ->
   *[other] { $checked_quantity ->
       *[other] { $checked }
    } dari { $total } hari diperiksa ({ $range }). pemeriksaan mencakup seluruh jurnal.
}

journal.window.health.work.inspection.incomplete = { $quantity ->
   *[other] { $checked_quantity ->
       *[other] { $checked }
    } dari { $total } hari diperiksa ({ $range }). pemeriksaan tidak lengkap.
}

journal.window.health.work.inspection.incomplete.days = { $quantity ->
   *[other] { $checked } dari { $total } hari diperiksa ({ $range }).
}

journal.window.health.work.inspection.stale = { $quantity ->
   *[other] { $checked_quantity ->
       *[other] { $checked }
    } dari { $total } hari diperiksa ({ $range }). progres terakhir diketahui, diperiksa { $checked_at }.
}

journal.window.health.work.inspection.unreadable = { $quantity ->
   *[other] { $checked } dari { $total } hari diperiksa ({ $range }). { $unreadable_quantity ->
       *[other] { $unreadable } item tidak dapat dibaca.
    }
}

journal.window.health.work.retry.wait = pemikiran gagal beberapa kali. jurnal Anda menunggu beberapa menit sebelum mencoba lagi.

journal.window.health.work.unchecked.days = tidak dapat memeriksa { $days }.

journal.window.health.work.unchecked.more = { $quantity ->
   *[other] tidak dapat memeriksa { $days } dan { $count } hari lagi.
}

journal.window.home.accessible.name.days.of.the.week = hari dalam seminggu

journal.window.home.accessible.name.originals.pages = halaman file asli

journal.window.home.accessible.name.which.day = hari yang mana

journal.window.home.account.tab.today = hari ini

journal.window.home.account.tab.yesterday = kemarin

journal.window.home.action.all.of.todays.activities = semua aktivitas hari ini →

journal.window.home.action.all.of.yesterdays.activities = semua aktivitas kemarin

journal.window.home.action.check.status = periksa status

journal.window.home.action.copy = salin

journal.window.home.action.how.this.was.written = bagaimana ini ditulis →

journal.window.home.action.open.experiences = buka pengalaman

journal.window.home.action.open.it = buka →

journal.window.home.action.open.your.week = buka minggu Anda →

journal.window.home.action.see.health = lihat kesehatan sistem →

journal.window.home.action.see.status = lihat status →

journal.window.home.action.see.the.run = lihat prosesnya →

journal.window.home.action.undo = urungkan

journal.window.home.action.what.it.fixes = yang diperbaiki ↗

journal.window.home.activity.source.browser = dari browser Anda

journal.window.home.activity.source.browser.named = dari browser Anda ({ $device })

journal.window.home.activity.source.computer = dari komputer Anda

journal.window.home.activity.source.computer.named = dari komputer Anda ({ $device })

journal.window.home.activity.source.ipad = dari ipad Anda

journal.window.home.activity.source.ipad.named = dari ipad Anda ({ $device })

journal.window.home.activity.source.iphone = dari iphone Anda

journal.window.home.activity.source.iphone.named = dari iphone Anda ({ $device })

journal.window.home.activity.source.mac = dari mac Anda

journal.window.home.activity.source.mac.named = dari mac Anda ({ $device })

journal.window.home.activity.source.phone = dari ponsel Anda

journal.window.home.activity.source.phone.named = dari ponsel Anda ({ $device })

journal.window.home.activity.source.phrase = dari{ $slot1 }{ $kind } Anda

journal.window.home.activity.source.phrase.named = dari{ $slot1 }{ $kind } Anda{ $slot2 }({ $device })

journal.window.home.activity.source.tablet = dari tablet Anda

journal.window.home.activity.source.tablet.named = dari tablet Anda ({ $device })

journal.window.home.activity.source.terminal = dari terminal Anda

journal.window.home.activity.source.terminal.named = dari terminal Anda ({ $device })

journal.window.home.activity.source.watch = dari jam tangan Anda

journal.window.home.activity.source.watch.named = dari jam tangan Anda ({ $device })

journal.window.home.activity.title.fallback = aktivitas tanpa judul

journal.window.home.attention.agent.errors.count = { $quantity ->
   *[other] { $count } kesalahan agen hari ini. tanyakan apa yang terjadi
}

journal.window.home.attention.heading = menunggu Anda

journal.window.home.attention.import.complete = impor selesai.

journal.window.home.body.account.mindfulness = kesadaran penuh

journal.window.home.body.account.sleep = tidur

journal.window.home.body.activity.line = { $arrangement ->
   *[untimed-no-distance-no-source-intact] { $activity }.
    [untimed-no-distance-no-source-part-removed] { $activity }, sebagian telah dikeluarkan.
    [untimed-no-distance-logged-intact] { $activity }, yang Anda catat.
    [untimed-no-distance-logged-part-removed] { $activity }, yang Anda catat, sebagian telah dikeluarkan.
    [untimed-no-distance-recorded-intact] { $activity }, dari { $source_names }.
    [untimed-no-distance-recorded-part-removed] { $activity }, dari { $source_names }, sebagian telah dikeluarkan.
    [untimed-distance-no-source-intact] { $activity }, { $distance }.
    [untimed-distance-no-source-part-removed] { $activity }, { $distance }, sebagian telah dikeluarkan.
    [untimed-distance-logged-intact] { $activity }, { $distance }, yang Anda catat.
    [untimed-distance-logged-part-removed] { $activity }, { $distance }, yang Anda catat, sebagian telah dikeluarkan.
    [untimed-distance-recorded-intact] { $activity }, { $distance }, dari { $source_names }.
    [untimed-distance-recorded-part-removed] { $activity }, { $distance }, dari { $source_names }, sebagian telah dikeluarkan.
    [start-no-distance-no-source-intact] { $activity }, mulai { $started_at }.
    [start-no-distance-no-source-part-removed] { $activity }, mulai { $started_at }, sebagian telah dikeluarkan.
    [start-no-distance-logged-intact] { $activity }, mulai { $started_at }, yang Anda catat.
    [start-no-distance-logged-part-removed] { $activity }, mulai { $started_at }, yang Anda catat, sebagian telah dikeluarkan.
    [start-no-distance-recorded-intact] { $activity }, mulai { $started_at }, dari { $source_names }.
    [start-no-distance-recorded-part-removed] { $activity }, mulai { $started_at }, dari { $source_names }, sebagian telah dikeluarkan.
    [start-distance-no-source-intact] { $activity }, mulai { $started_at }, { $distance }.
    [start-distance-no-source-part-removed] { $activity }, mulai { $started_at }, { $distance }, sebagian telah dikeluarkan.
    [start-distance-logged-intact] { $activity }, mulai { $started_at }, { $distance }, yang Anda catat.
    [start-distance-logged-part-removed] { $activity }, mulai { $started_at }, { $distance }, yang Anda catat, sebagian telah dikeluarkan.
    [start-distance-recorded-intact] { $activity }, mulai { $started_at }, { $distance }, dari { $source_names }.
    [start-distance-recorded-part-removed] { $activity }, mulai { $started_at }, { $distance }, dari { $source_names }, sebagian telah dikeluarkan.
    [range-no-distance-no-source-intact] { $activity }, { $started_at } sampai { $ended_at }.
    [range-no-distance-no-source-part-removed] { $activity }, { $started_at } sampai { $ended_at }, sebagian telah dikeluarkan.
    [range-no-distance-logged-intact] { $activity }, { $started_at } sampai { $ended_at }, yang Anda catat.
    [range-no-distance-logged-part-removed] { $activity }, { $started_at } sampai { $ended_at }, yang Anda catat, sebagian telah dikeluarkan.
    [range-no-distance-recorded-intact] { $activity }, { $started_at } sampai { $ended_at }, dari { $source_names }.
    [range-no-distance-recorded-part-removed] { $activity }, { $started_at } sampai { $ended_at }, dari { $source_names }, sebagian telah dikeluarkan.
    [range-distance-no-source-intact] { $activity }, { $started_at } sampai { $ended_at }, { $distance }.
    [range-distance-no-source-part-removed] { $activity }, { $started_at } sampai { $ended_at }, { $distance }, sebagian telah dikeluarkan.
    [range-distance-logged-intact] { $activity }, { $started_at } sampai { $ended_at }, { $distance }, yang Anda catat.
    [range-distance-logged-part-removed] { $activity }, { $started_at } sampai { $ended_at }, { $distance }, yang Anda catat, sebagian telah dikeluarkan.
    [range-distance-recorded-intact] { $activity }, { $started_at } sampai { $ended_at }, { $distance }, dari { $source_names }.
    [range-distance-recorded-part-removed] { $activity }, { $started_at } sampai { $ended_at }, { $distance }, dari { $source_names }, sebagian telah dikeluarkan.
}

journal.window.home.body.time.with.day = { $time }{ $slot1 }pada{ $slot2 }{ $day }

journal.window.home.briefing.expected.time = kemarin biasanya selesai ditulis paling lambat pukul 10.00.

journal.window.home.briefing.late.hour.count = { $quantity ->
   *[other] terlambat { $hours } j.
}

journal.window.home.briefing.written.timestamp = ditulis pukul { $written_at }

journal.window.home.button.label.show.all = tampilkan semua →

journal.window.home.button.label.try.again = Coba lagi

journal.window.home.connections.events.count = { $quantity ->
   *[other] { $count } acara
}

journal.window.home.connections.evidence.transcription = ditranskripsi sebagai "{ $label }"

journal.window.home.connections.horizon.day = keterkaitan dari waktu di tempat yang sama hanya mundur sampai { $day }.

journal.window.home.connections.horizon.earlier.days = { $quantity ->
   *[other] { $earlier_days } hari sebelumnya masih ada di jurnal Anda; keterkaitan tersebut belum dibuat.
}

journal.window.home.connections.mentions.count = { $quantity ->
   *[other] { $count } nama disebutkan di jurnal Anda
}

journal.window.home.connections.moments.count = { $quantity ->
   *[other] { $count } momen
}

journal.window.home.connections.moments.recent.count = { $quantity ->
   *[other] { $count } momen · yang terbaru { $day }
}

journal.window.home.device.last.added.day = { $quantity ->
   *[other] aplikasi solstone di { $name } terakhir menambahkan data ke jurnal Anda { $count } hari yang lalu.
}

journal.window.home.device.last.added.hour = { $quantity ->
   *[other] aplikasi solstone di { $name } terakhir menambahkan data ke jurnal Anda { $count } jam yang lalu.
}

journal.window.home.device.last.added.minute = { $quantity ->
   *[other] aplikasi solstone di { $name } terakhir menambahkan data ke jurnal Anda { $count } menit yang lalu.
}

journal.window.home.device.last.added.month = { $quantity ->
   *[other] aplikasi solstone di { $name } terakhir menambahkan data ke jurnal Anda { $count } bulan yang lalu.
}

journal.window.home.device.last.added.second = { $quantity ->
   *[other] aplikasi solstone di { $name } terakhir menambahkan data ke jurnal Anda { $count } detik yang lalu.
}

journal.window.home.device.last.added.week = { $quantity ->
   *[other] aplikasi solstone di { $name } terakhir menambahkan data ke jurnal Anda { $count } minggu yang lalu.
}

journal.window.home.device.paired = aplikasi solstone di{ $slot1 }{ $name }{ $slot2 }sudah dipasangkan.

journal.window.home.device.paired.awaiting = aplikasi solstone di{ $slot1 }{ $name }{ $slot2 }sudah dipasangkan. apa yang Anda bagikan dengannya masuk ke jurnal Anda sekitar setiap 5 menit.

journal.window.home.disclosure.label.what.this.summary.covers = yang dicakup ringkasan ini

journal.window.home.download.speech.progress = mengunduh model ucapan · { $downloaded_gb } GB dari { $total_gb } GB

journal.window.home.download.thinking.progress = mengunduh model lokal · { $downloaded_gb } GB dari { $total_gb } GB

journal.window.home.first.segment.arrived = segmen pertama Anda, dari{ $slot1 }{ $time }, sudah tiba.

journal.window.home.first.segment.pending = segmen pertama Anda, dari{ $slot1 }{ $time }, sudah tiba. pemikiran belum memprosesnya.

journal.window.home.first.segment.read = segmen pertama Anda, dari{ $slot1 }{ $time }, sudah tiba, dan pemikiran sudah membacanya.

journal.window.home.health.age.just.now = baru saja

journal.window.home.health.attention.count = { $quantity ->
   *[other] { $count } hal perlu perhatian Anda
}

journal.window.home.health.awaiting.first.headline = aplikasi solstone di salah satu perangkat Anda belum menambahkan apa pun ke jurnal Anda.

journal.window.home.health.backlog.day.needs.help = satu hari jurnal perlu bantuan.

journal.window.home.health.device.age = { $device } ({ $age })

journal.window.home.health.device.setup = siapkan satu →

journal.window.home.health.device.sources = { $device } ({ $sources })

journal.window.home.health.devices.view = lihat perangkat →

journal.window.home.health.empty.registry.headline = belum ada perangkat yang menjalankan aplikasi solstone. siapkan satu untuk memulai jurnal Anda.

journal.window.home.health.no.eligible.headline = saat ini tidak ada perangkat Anda dengan aplikasi solstone yang disiapkan untuk menambahkan data ke jurnal Anda.

journal.window.home.health.not.yet.active.headline = aplikasi solstone sedang menambahkan data ke jurnal Anda.

journal.window.home.health.quiet.devices = { $quantity ->
   *[other] { $count } perangkat belum menambahkan apa pun ke jurnal Anda baru-baru ini: { $devices }.
}

journal.window.home.health.quiet.elapsed.day = { $quantity ->
   *[other] { $device } belum menambahkan apa pun ke jurnal Anda selama { $count } hari.
}

journal.window.home.health.quiet.elapsed.hour = { $quantity ->
   *[other] { $device } belum menambahkan apa pun ke jurnal Anda selama { $count } jam.
}

journal.window.home.health.quiet.elapsed.just.now = { $device } terakhir menambahkan data ke jurnal Anda baru saja.

journal.window.home.health.quiet.elapsed.minute = { $quantity ->
   *[other] { $device } belum menambahkan apa pun ke jurnal Anda selama { $count } menit.
}

journal.window.home.health.quiet.elapsed.month = { $quantity ->
   *[other] { $device } belum menambahkan apa pun ke jurnal Anda selama { $count } bulan.
}

journal.window.home.health.quiet.elapsed.second = { $quantity ->
   *[other] { $device } belum menambahkan apa pun ke jurnal Anda selama { $count } detik.
}

journal.window.home.health.quiet.elapsed.week = { $quantity ->
   *[other] { $device } belum menambahkan apa pun ke jurnal Anda selama { $count } minggu.
}

journal.window.home.health.quiet.one.unknown = { $device }{ $slot1 }belum menambahkan apa pun ke jurnal Anda baru-baru ini.

journal.window.home.health.ready = semuanya berfungsi baik

journal.window.home.health.residue.headline = tidak ada yang perlu perhatian Anda saat ini.

journal.window.home.health.unavailable.headline = status perangkat Anda tidak jelas saat ini.

journal.window.home.health.unnamed.idle.issue = aplikasi solstone di salah satu perangkat Anda belum menambahkan apa pun ke jurnal Anda baru-baru ini.

journal.window.home.health.upload.devices = { $quantity ->
   *[other] jurnal Anda tidak dapat menerima unggahan dari { $count } perangkat: { $devices }.
}

journal.window.home.held.activity.safety.check = pemrosesan aktivitas ditahan untuk pemeriksaan keamanan.

journal.window.home.held.all.safety.check = semua pekerjaan dalam antrean ditahan untuk pemeriksaan keamanan.

journal.window.home.held.daily.safety.check = pemrosesan harian ditahan untuk pemeriksaan keamanan.

journal.window.home.held.flush.safety.check = penyelesaian aktivitas ditahan untuk pemeriksaan keamanan.

journal.window.home.held.queued.safety.check = pemrosesan dalam antrean ditahan untuk pemeriksaan keamanan.

journal.window.home.held.search.safety.check = pembaruan pencarian ditahan untuk pemeriksaan keamanan.

journal.window.home.held.segment.safety.check = pemrosesan segmen ditahan untuk pemeriksaan keamanan.

journal.window.home.held.weekly.safety.check = refleksi mingguan ditahan untuk pemeriksaan keamanan.

journal.window.home.integrity.incomplete.days = { $quantity ->
   *[other] pemeriksaan integritas berhenti pada { $checked } dari { $total } hari.
}

journal.window.home.integrity.incomplete.unreadable = { $quantity ->
   *[other] { $count } hari tidak dapat dibaca selama pemeriksaan integritas.
}

journal.window.home.integrity.issue.checksum.mismatch = { $quantity ->
   *[other] { $count } file asli berubah di disk.
}

journal.window.home.integrity.issue.damaged.core = { $quantity ->
   *[other] { $count } file catatan jurnal tidak dapat dibaca.
}

journal.window.home.integrity.issue.damaged.transcript = { $quantity ->
   *[other] { $count } file transkrip atau log tersimpan memiliki baris rusak.
}

journal.window.home.integrity.issue.heal.recurrence = jurnal Anda sudah harus memperbaiki dirinya sendiri lebih dari sekali minggu ini.

journal.window.home.integrity.issue.low.disk = ruang mulai menipis di tempat jurnal Anda berada.

journal.window.home.integrity.issue.missing.original = { $quantity ->
   *[other] { $count } segmen kehilangan file asli tanpa catatan penghapusan.
}

journal.window.home.integrity.issue.quarantined.ingest = { $quantity ->
   *[other] { $count } file masuk disisihkan.
}

journal.window.home.integrity.issue.search = pencarian tidak dapat menyelesaikan pembaruan.

journal.window.home.integrity.issue.search.check.overdue = pemeriksaan pencarian harian belum selesai baru-baru ini.

journal.window.home.integrity.issue.search.edges.failed = pembaruan keterkaitan untuk pencarian tidak dapat selesai.

journal.window.home.integrity.issue.search.newer.generation = pencarian perlu versi jurnal yang lebih baru agar dapat diperbarui.

journal.window.home.integrity.issue.search.prune.guarded = pencarian masih menyimpan entri untuk hari yang dikeluarkan.

journal.window.home.integrity.issue.search.repeated.rebuild = pencarian sudah harus membangun ulang dirinya sendiri lebih dari sekali minggu ini.

journal.window.home.integrity.issue.zero.byte = { $quantity ->
   *[other] { $count } file asli kosong di disk.
}

journal.window.home.integrity.not.checked.yet = belum ada pemeriksaan integritas yang dijalankan.

journal.window.home.integrity.unavailable = tidak dapat membaca pemeriksaan integritas terbaru.

journal.window.home.languages.pilot.hosted.unavailable.action = buka pemikiran

journal.window.home.languages.pilot.hosted.unavailable.body = uji coba lokal { $language } tersedia di komputer jurnal Anda. audio yang disetel ke { $language } menunggu di jurnal Anda dan tidak dikirim ke luar. alihkan transkripsi audio ke komputer jurnal Anda di halaman pemikiran untuk menjalankan uji coba lokal.

journal.window.home.languages.pilot.hosted.unavailable.heading = ucapan { $language } tidak tersedia di pemrosesan rahasia

journal.window.home.languages.pilot.hosted.unavailable.tell = kami ingin mendengar apa yang berjalan baik bagi Anda dan apa yang tidak. beri tahu kami kapan saja dengan "buat laporan" di dukungan.

journal.window.home.languages.pilot.local.action = buka pengaturan transkripsi

journal.window.home.languages.pilot.local.body.model.only = Anda kini dapat mencoba transkripsi ucapan { $language } sebagai uji coba lokal di komputer jurnal Anda. jika belum terinstal dan unduhan otomatis diizinkan, komputer jurnal Anda mengunduh sekitar { $model_size } file model ucapan ditambah helper ucapan lokal untuk rekaman yang menunggu atau rekaman baru yang disetel ke { $language }. pemrosesan rahasia tidak mentranskripsi { $language }.

journal.window.home.languages.pilot.local.body.no.estimate = Anda kini dapat mencoba transkripsi ucapan { $language } sebagai uji coba lokal di komputer jurnal Anda. periksa pengaturan transkripsi untuk melihat apakah komputer jurnal Anda perlu mengunduh file ucapan. pemrosesan rahasia tidak mentranskripsi { $language }.

journal.window.home.languages.pilot.local.body.total = Anda kini dapat mencoba transkripsi ucapan { $language } sebagai uji coba lokal di komputer jurnal Anda. jika belum terinstal dan unduhan otomatis diizinkan, komputer jurnal Anda mengunduh sekitar { $total_size } file ucapan untuk rekaman yang menunggu atau rekaman baru yang disetel ke { $language }. pemrosesan rahasia tidak mentranskripsi { $language }.

journal.window.home.languages.pilot.local.body.zero.extra = Anda kini dapat mencoba transkripsi ucapan { $language } sebagai uji coba lokal di komputer jurnal Anda. { $language } memakai file ucapan yang sudah ada di sana, tanpa unduhan tambahan. pemrosesan rahasia tidak mentranskripsi { $language }.

journal.window.home.languages.pilot.local.heading = ucapan { $language } siap dicoba di komputer jurnal Anda

journal.window.home.languages.pilot.local.tell = kami ingin mendengar apa yang berjalan baik bagi Anda dan apa yang tidak. beri tahu kami kapan saja dengan "buat laporan" di dukungan.

journal.window.home.languages.unsupported.body = kami peduli dengan { $language }, dan kami sedang berupaya mendukungnya secara penuh. tombol dan menu di sini tidak berubah mengikuti pengaturan bahasa jurnal Anda; semuanya mengikuti bahasa komputer Anda saat Anda membuka tampilan ini dari aplikasi jurnal atau, di linux, dengan menjalankan "solstone journal open". mengubah ucapan { $language } menjadi teks belum siap, sehingga transkripnya tidak akan dapat dibaca.

journal.window.home.languages.unsupported.heading = solstone baru hadir dalam { $language }

journal.window.home.languages.unsupported.tell = kami ingin mendengar apa yang berjalan baik bagi Anda dan apa yang tidak. beri tahu kami kapan saja dengan "buat laporan" di dukungan.

journal.window.home.link.label.all.connections = semua keterkaitan →

journal.window.home.link.label.cancel.on.the.thinking.page = batalkan di halaman pemikiran →

journal.window.home.link.label.check.journal.status = periksa status jurnal →

journal.window.home.link.label.check.system.health = periksa kesehatan sistem →

journal.window.home.link.label.health = kesehatan sistem →

journal.window.home.link.label.name.voices.in.speakers = beri nama suara di halaman pembicara →

journal.window.home.link.label.other.agents.and.pairing.codes = agen lain dan kode pemasangan →

journal.window.home.link.label.pair.a.device = pasangkan perangkat →

journal.window.home.link.label.try.again.on.the.thinking.page = coba lagi di halaman pemikiran →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
   *[other] mencakup { $processed_segments } dari { $batch_segments } entri dan { $processed_activities } dari { $batch_activities } { $activity_quantity ->
       *[other] aktivitas
    } dari pembaruan ini.
}

journal.window.home.narrative.coverage.clock = ini adalah saat jurnal Anda memprosesnya, bukan saat kejadiannya.

journal.window.home.narrative.coverage.day = { $activity_quantity ->
   *[other] ditulis dari { $count } aktivitas hari ini.
}

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
   *[other] ditulis dari { $count } aktivitas hari ini dan apa yang diproses jurnal Anda sejak { $start_time }.
}

journal.window.home.narrative.coverage.overlap = entri dapat tumpang tindih; ini bukan ringkasan sehari penuh.

journal.window.home.narrative.coverage.started = mencakup entri yang diproses sejak { $start_time }.

journal.window.home.narrative.updated.timestamp = diperbarui pukul { $updated_at }

journal.window.home.needs.device.one = { $name }{ $slot1 }tidak dapat terhubung ke jurnal Anda.

journal.window.home.needs.devices.named = { $quantity ->
   *[other] { $count } perangkat tidak dapat terhubung ke jurnal Anda: { $names }.
}

journal.window.home.needs.devices.unnamed = { $quantity ->
   *[other] { $count } perangkat tidak dapat terhubung ke jurnal Anda.
}

journal.window.home.needs.devices.unnamed.count = { $quantity ->
   *[other] { $count } perangkat tanpa nama
}

journal.window.home.needs.sources.failing = aplikasi solstone di salah satu perangkat Anda kesulitan menambahkan{ $slot1 }{ $sources }{ $slot2 }ke jurnal Anda.

journal.window.home.needs.voice.candidate.ready = jurnal Anda mungkin sudah menemukan suara Anda. putar beberapa sampel dan beri tahu apakah itu Anda.

journal.window.home.needs.voice.damaged = suara Anda yang tersimpan tidak dapat dibaca. keluarkan suara itu di halaman pembicara, lalu ajarkan lagi.

journal.window.home.needs.voice.declined.template = suara Anda belum disiapkan. jurnal Anda akan mencari lagi setelah{ $slot1 }{ $date }, atau Anda dapat mengajarkannya sekarang.

journal.window.home.needs.voice.needs.more.audio = suara Anda belum disiapkan. jurnal Anda mencarinya setiap hari, atau Anda dapat mengajarkannya sekarang.

journal.window.home.needs.voice.next.look.date = { $weekday }{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.needs.voice.too.short.or.mixed = suara Anda belum disiapkan. sejauh ini ucapan Anda sebagian besar pendek atau tercampur dengan suara lain, jadi mengajarkannya paling membantu.

journal.window.home.needs.voice.unusable = suara Anda tidak dapat disiapkan dari yang ada. ajarkan di halaman pembicara.

journal.window.home.night.briefing.not.written = kemarin tidak ditulis.

journal.window.home.night.gap.additional = { $quantity ->
   *[other] …dan { $count } lainnya tidak selesai.
}

journal.window.home.night.gap.runs.failed = { $quantity ->
   *[other] { $count } proses { $label } tidak selesai.
}

journal.window.home.night.gap.runs.failed.briefing = { $quantity ->
   *[other] { $count } proses ringkasan harian tidak selesai.
}

journal.window.home.night.gap.runs.failed.documents = { $quantity ->
   *[other] { $count } proses dokumen tidak selesai.
}

journal.window.home.night.gap.runs.lost = { $quantity ->
   *[other] { $count } proses { $label } tidak dapat dimulai.
}

journal.window.home.night.gap.runs.lost.briefing = { $quantity ->
   *[other] { $count } proses ringkasan harian tidak dapat dimulai.
}

journal.window.home.night.gap.runs.lost.documents = { $quantity ->
   *[other] { $count } proses dokumen tidak dapat dimulai.
}

journal.window.home.night.notes.not.written = catatan kemarin tidak semuanya ditulis.

journal.window.home.night.processing.did.not.finish = sebagian pemrosesan semalam tidak selesai.

journal.window.home.night.review.did.not.finish = tinjauan semalam tidak selesai.

journal.window.home.night.status.unavailable = status pemrosesan kemarin tidak tersedia.

journal.window.home.night.work.did.not.finish = sebagian pekerjaan semalam tidak selesai.

journal.window.home.originals.back.today = kembali ke hari ini

journal.window.home.originals.bulk.limit = pilih maksimal { $selection_limit } item sekaligus. tidak ada yang dihapus.

journal.window.home.originals.bulk.selection.count = { $quantity ->
   *[other] { $selected_count } dipilih
}

journal.window.home.originals.bulk.selection.over.cap = { $selected_count } dipilih. satu tindakan mencakup maksimal { $selection_limit }.

journal.window.home.originals.card.items.total = { $quantity ->
   *[other] { $total_count } item menunggu
}

journal.window.home.originals.card.page.total = { $quantity ->
   *[other] di halaman ini: { $original_count } file asli · { $size }
}

journal.window.home.originals.confirm.bulk.delete.first = ini menghapus { $original_count } file asli.

journal.window.home.originals.confirm.bulk.delete.third = tidak ada hal lain yang ikut.

journal.window.home.originals.confirm.bulk.trash.third = file tersebut menunggu di tong sampah, lalu tong sampah menghapus permanennya dan ruangnya kembali.

journal.window.home.originals.confirm.bulk.trash.until.erase.first = ini memindahkan { $original_count } file asli ke tong sampah.

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = Anda dapat memulihkannya sampai saat itu.

journal.window.home.originals.confirm.bulk.trash.until.erase.third = { $days_quantity ->
   *[other] tong sampah menghapus permanennya setelah { $retention_days } hari, dan ruangnya kembali saat itu.
}

journal.window.home.originals.confirm.delete.action = { $quantity ->
   *[other] hapus
}

journal.window.home.originals.confirm.delete.default.stream.first = { $quantity ->
   *[other] ini menghapus { $original_count } file asli dari { $date_and_time }.
}

journal.window.home.originals.confirm.delete.heading = { $quantity ->
   *[other] hapus file asli ini?
}

journal.window.home.originals.confirm.delete.named.stream.first = { $quantity ->
   *[other] ini menghapus { $original_count } file asli dari { $date_and_time } · { $stream_name }.
}

journal.window.home.originals.confirm.delete.named.stream.fourth = tindakan ini tidak dapat diurungkan.

journal.window.home.originals.confirm.delete.named.stream.second = cadangan Anda memiliki salinan yang tidak dapat diperiksa dari sini.

journal.window.home.originals.confirm.delete.named.stream.third = { $quantity ->
   *[other] tidak ada hal lain yang ikut.
}

journal.window.home.originals.confirm.mixed.delete.first = { $quantity ->
   *[other] file yang dihapus sudah disalin ke luar perangkat Anda oleh cadangan Anda.
}

journal.window.home.originals.confirm.mixed.delete.third = { $quantity ->
   *[other] penghapusannya tidak dapat diurungkan.
}

journal.window.home.originals.confirm.mixed.summary = ini menghapus { $deleted_count } file asli ini dan memindahkan { $trashed_count } ke tong sampah. tidak ada hal lain yang ikut.

journal.window.home.originals.confirm.mixed.trash.first = { $quantity ->
   *[other] file yang dipindahkan ke tong sampah menunggu di sana, lalu tong sampah menghapus permanennya dan ruangnya kembali.
}

journal.window.home.originals.confirm.mixed.trash.until.erase.first = { $quantity ->
   *[other] file yang dipindahkan ke tong sampah dihapus permanen setelah { $days_quantity ->
       *[other] { $retention_days } hari
    }, dan ruangnya kembali saat itu.
}

journal.window.home.originals.confirm.trash.named.stream.third = { $quantity ->
   *[other] file tersebut menunggu di tong sampah, lalu tong sampah menghapus permanennya dan ruangnya kembali.
}

journal.window.home.originals.confirm.trash.until.erase.default.stream.first = { $quantity ->
   *[other] ini memindahkan { $original_count } file asli dari { $date_and_time } ke tong sampah.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.first = { $quantity ->
   *[other] ini memindahkan { $original_count } file asli dari { $date_and_time } · { $stream_name } ke tong sampah.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth = { $quantity ->
   *[other] Anda dapat memulihkannya sampai saat itu.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.third = { $quantity ->
   *[other] tong sampah menghapus permanennya setelah { $days_quantity ->
       *[other] { $retention_days } hari
    }, dan ruangnya kembali saat itu.
}

journal.window.home.originals.copy.bulk.clear = bersihkan pilihan

journal.window.home.originals.copy.bulk.delete = hapus yang dipilih

journal.window.home.originals.copy.bulk.keep = pertahankan yang dipilih

journal.window.home.originals.copy.bulk.select.all = pilih halaman ini

journal.window.home.originals.copy.card.empty = tidak ada yang menunggu Anda.

journal.window.home.originals.copy.card.loading = memuat file asli…

journal.window.home.originals.copy.card.subhead = audio dan video asli yang ditandai untuk dihapus, ditambah apa pun yang belum selesai dihapus. tidak ada file bertanda di sini yang dihapus sampai Anda menyetujuinya.

journal.window.home.originals.copy.card.support = hubungi dukungan untuk bantuan

journal.window.home.originals.copy.card.too.large = detail penghapusan item ini terlalu besar untuk ditinjau di sini.

journal.window.home.originals.copy.card.unavailable = daftar tidak dapat dimuat.

journal.window.home.originals.copy.confirm.cancel = batal

journal.window.home.originals.copy.confirm.go.trash = pindahkan ke tong sampah

journal.window.home.originals.copy.confirm.recover.body = ini menyelesaikan setiap penghapusan yang berhenti di tengah jalan. file asli mana pun yang belum dihapus dikembalikan ke segmennya. sisanya tetap dihapus, dan yang ditandai pengaturan retensi Anda berada di tong sampah.

journal.window.home.originals.copy.confirm.recover.go = selesaikan

journal.window.home.originals.copy.confirm.recover.heading = selesaikan penghapusan yang berhenti?

journal.window.home.originals.copy.done.clause.halted = berhenti di situ.

journal.window.home.originals.copy.done.clause.nothing.deleted = tidak ada yang dihapus.

journal.window.home.originals.copy.done.declined.failed = tidak dapat dikeluarkan dari daftar, jadi tetap di sana. tidak ada yang dihapus.

journal.window.home.originals.copy.done.declined.gone = yang Anda pilih sudah tidak ada lagi di daftar. mungkin sudah dihapus atau dipertahankan.

journal.window.home.originals.copy.done.declined.gone.some = beberapa yang Anda pilih sudah tidak ada lagi di daftar, jadi tidak ada yang diubah. pilih lagi dari yang tersisa.

journal.window.home.originals.copy.done.declined.unknown = tidak ada yang dihapus. tidak jelas apakah masih ada di daftar.

journal.window.home.originals.copy.done.kept.offload = dipertahankan untuk saat ini. akan muncul lagi setelah cadangan berikutnya.

journal.window.home.originals.copy.done.kept.policy = dipertahankan untuk saat ini. akan muncul lagi saat bagian daftar ini dibangun ulang berikutnya.

journal.window.home.originals.copy.done.open.trash = buka tong sampah

journal.window.home.originals.copy.done.recover.failed = tidak dapat diselesaikan. sisanya masih ada di sana.

journal.window.home.originals.copy.done.recover.unknown = penyelesaian berhenti sebelum yang terjadi dapat dipastikan. tidak jelas apa yang sudah selesai.

journal.window.home.originals.copy.done.recovered = penghapusan yang sempat berhenti kini selesai.

journal.window.home.originals.copy.done.recovered.leftover = sebagian selesai. setidaknya satu penghapusan yang berhenti masih menunggu.

journal.window.home.originals.copy.done.recovered.none = tidak ada yang tersisa untuk diselesaikan.

journal.window.home.originals.copy.done.unknown = penghapusan berhenti sebelum yang terjadi dapat dipastikan. tidak jelas apa yang dihapus dan apa yang tidak.

journal.window.home.originals.copy.failed.badge = tidak selesai

journal.window.home.originals.copy.failed.body = penghapusan yang Anda mulai berhenti di tengah jalan. menyelesaikannya akan mengembalikan file asli mana pun yang belum dihapus, dan sisanya tetap dihapus.

journal.window.home.originals.copy.failed.finish = selesaikan penghapusan

journal.window.home.originals.copy.operation.completed = penghapusan selesai.

journal.window.home.originals.copy.operation.held = penghapusan belum sepenuhnya selesai.

journal.window.home.originals.copy.operation.record.unavailable = catatan penghapusan tidak tersedia.

journal.window.home.originals.copy.operation.refused = penghapusan tidak dimulai.

journal.window.home.originals.copy.operation.running = penghapusan sedang berlangsung.

journal.window.home.originals.copy.operation.stop = hentikan penghapusan

journal.window.home.originals.copy.operation.stop.pending = meminta berhenti.

journal.window.home.originals.copy.operation.stopping = penghentian diminta. menunggu proses selesai.

journal.window.home.originals.copy.operation.submitting = mengirim permintaan penghapusan Anda.

journal.window.home.originals.copy.operation.unavailable = hasil saat ini tidak dapat diperiksa.

journal.window.home.originals.copy.operation.unknown = tidak jelas apa yang dihapus dan apa yang tidak.

journal.window.home.originals.copy.page.selection = pilihan berlaku untuk halaman ini dan dibersihkan saat Anda berpindah halaman.

journal.window.home.originals.copy.row.delete = hapus file asli

journal.window.home.originals.copy.row.keep = pertahankan untuk saat ini

journal.window.home.originals.group.delete.heading = hapus file asli dari { $group_name }?

journal.window.home.originals.group.delete.permanent = { $quantity ->
   *[other] { $original_count } file asli ({ $size }) dihapus sekarang, tanpa masuk ke tong sampah.
}

journal.window.home.originals.group.delete.rest = teks, catatan, dan lainnya tetap ada.

journal.window.home.originals.group.delete.trash = { $quantity ->
   *[other] { $original_count } file asli ({ $size }) dipindahkan ke tong sampah.
}

journal.window.home.originals.group.heading = menurut bulan dan perangkat

journal.window.home.originals.group.keep.backup = file yang disalin cadangan Anda akan muncul lagi di daftar ini setelah cadangan berikutnya.

journal.window.home.originals.group.keep.count = { $quantity ->
   *[other] { $original_count } file asli ({ $size }) tetap di tempatnya.
}

journal.window.home.originals.group.keep.heading = pertahankan file asli dari { $group_name } untuk saat ini?

journal.window.home.originals.group.keep.retention = file yang ditandai pengaturan retensi Anda akan muncul lagi di daftar ini saat daftar dibangun ulang berikutnya, yaitu setiap hari.

journal.window.home.originals.group.left.count = { $quantity ->
   *[other] { $original_count } file asli tersisa.
}

journal.window.home.originals.group.left.none = tidak ada yang tersisa untuk diputuskan di sini.

journal.window.home.originals.group.left.out = { $quantity ->
   *[other] { $recording_count } rekaman tidak termasuk di sini. tinjau satu per satu.
}

journal.window.home.originals.group.nothing.done = tidak ada yang dihapus atau dikeluarkan dari daftar.

journal.window.home.originals.group.one.by.one = satu per satu

journal.window.home.originals.group.open = tampilkan ini saja

journal.window.home.originals.group.progress.delete = { $quantity ->
   *[other] menghapus: { $done_count } dari { $original_count } file asli sejauh ini.
}

journal.window.home.originals.group.progress.keep = { $quantity ->
   *[other] mempertahankan: { $done_count } dari { $original_count } file asli sejauh ini.
}

journal.window.home.originals.group.show.all = tampilkan semua file asli

journal.window.home.originals.group.show.more = tampilkan { $group_count } lagi

journal.window.home.originals.group.stay.open = biarkan halaman ini tetap terbuka sampai proses selesai. proses berhenti jika Anda pergi atau berpindah.

journal.window.home.originals.group.stop = hentikan

journal.window.home.originals.group.stopped.changed = berhenti karena salah satu file berubah sejak Anda menjawab.

journal.window.home.originals.group.stopped.days = berhenti karena jumlah hari file asli menunggu di tong sampah berubah sejak Anda menjawab.

journal.window.home.originals.group.stopped.hidden = berhenti karena halaman ini tidak sedang terlihat.

journal.window.home.originals.group.stopped.left = { $group_name }: berhenti saat Anda meninggalkan halaman ini. file asli yang sudah dikerjakan mungkin sudah selesai. yang tercantum di sini adalah yang tersisa.

journal.window.home.originals.group.stopped.look = tinjau yang ini secara terpisah:

journal.window.home.originals.group.stopped.notkept = berhenti karena sebagian tidak dapat dikeluarkan dari daftar.

journal.window.home.originals.group.stopped.owner = Anda menghentikannya.

journal.window.home.originals.group.stopped.partial = berhenti karena salah satu tidak berjalan sesuai rencana.

journal.window.home.originals.group.stopped.refused = tidak dapat memulai kumpulan file asli berikutnya. sesuatu yang lain mungkin sedang memakai file asli ini, seperti pencadangan atau jurnal Anda yang terbuka di jendela lain.

journal.window.home.originals.group.stopped.unknown = berhenti karena tidak jelas apa yang terjadi pada file terakhir.

journal.window.home.originals.group.stopped.unread = berhenti karena file berikutnya tidak dapat dibaca.

journal.window.home.originals.group.stopping = menghentikan proses. menunggu penyelesaian file yang sedang diproses.

journal.window.home.originals.group.unfinished = { $quantity ->
   *[other] penghapusan { $recording_count } rekaman tidak selesai. Anda dapat menyelesaikannya dari daftar di bawah.
}

journal.window.home.originals.group.unread = file asli ini tidak dapat dibaca. tidak ada yang dihapus.

journal.window.home.originals.group.wait = penghapusan sedang berjalan. Anda dapat menghapus atau mempertahankan lagi setelah selesai.

journal.window.home.originals.heading.count = { $quantity ->
   *[other] file asli · { $count } item
}

journal.window.home.originals.page.item.range = item { $first_item }–{ $last_item } dari { $total_items }

journal.window.home.originals.page.title = file asli untuk ditinjau

journal.window.home.originals.receipt.deleted = { $quantity ->
   *[other] { $original_count } file asli dihapus.
}

journal.window.home.originals.receipt.kept = { $quantity ->
   *[other] { $original_count } dipertahankan untuk saat ini.
}

journal.window.home.originals.receipt.moved.to.trash = { $quantity ->
   *[other] { $original_count } file asli dipindahkan ke tong sampah.
}

journal.window.home.originals.receipt.none.deleted = { $quantity ->
   *[other] tidak dapat dihapus. tidak ada yang dihapus.
}

journal.window.home.originals.receipt.not.kept = { $quantity ->
   *[other] { $remaining_count } lagi tidak dapat dikeluarkan dari daftar, jadi tetap di sana.
}

journal.window.home.originals.receipt.not.removed = { $quantity ->
   *[other] { $remaining_count } lagi tidak dapat dihapus.
}

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
   *[other] { $original_count } file asli dihapus atau dipindahkan ke tong sampah. tong sampah tidak dapat dibaca, sehingga tidak jelas yang mana.
}

journal.window.home.originals.receipt.refused.named = { $original_name }: { $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase = { $quantity ->
   *[other] dihapus permanen { $erase_day }, dan ruangnya kembali saat itu. Anda dapat menghapus permanennya dari tong sampah lebih awal.
}

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
   *[other] ruangnya kembali saat dihapus permanen dari tong sampah.
}

journal.window.home.originals.row.contents.count = { $quantity ->
   *[other] { $original_count } file asli · { $size }
}

journal.window.home.originals.row.copied.by.backup = { $quantity ->
   *[other] { $original_count } file asli sudah disalin ke luar perangkat Anda oleh cadangan Anda.
}

journal.window.home.originals.row.copied.by.backup.detail = { $quantity ->
   *[other] tidak ada cara untuk memeriksa apakah masih ada di sana.
}

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention = { $quantity ->
   *[other] { $original_count } file asli ditandai oleh pengaturan retensi Anda.
}

journal.window.home.originals.row.marked.by.retention.detail = bagian daftar ini dibangun ulang setiap hari.

journal.window.home.originals.row.nothing.else.goes = { $quantity ->
   *[other] tidak ada hal lain yang ikut.
}

journal.window.home.originals.row.says.described = deskripsi: { $words }

journal.window.home.originals.row.says.heard = terdengar: "{ $words }"

journal.window.home.originals.row.says.not.read = belum dibaca, jadi tidak ada kata yang dapat ditampilkan.

journal.window.home.originals.row.says.nothing.heard = tidak ada ucapan terdeteksi.

journal.window.home.originals.row.says.nothing.shown = tidak ada kata ditemukan di layar.

journal.window.home.originals.row.says.private = Anda memilih untuk tidak menyertakannya, jadi tidak ada kata yang dapat ditampilkan.

journal.window.home.originals.row.says.shown = di layar: "{ $words }"

journal.window.home.originals.row.says.unreadable = kata-katanya tidak dapat dibaca.

journal.window.home.originals.selection.label = { $checkbox } pilih item ini

journal.window.home.response.briefing.invalid = Format respons ringkasan tidak valid

journal.window.home.response.pulse.failed = Tidak dapat memuat pulse

journal.window.home.response.pulse.invalid = Format respons pulse tidak valid

journal.window.home.response.yesterday.failed = tidak dapat memuat kemarin.

journal.window.home.section.heading.connections = keterkaitan

journal.window.home.section.heading.getting.started = memulai

journal.window.home.section.heading.next = berikutnya

journal.window.home.section.heading.your.week = minggu Anda

journal.window.home.security.device = aplikasi solstone di{ $slot1 }{ $device }{ $slot2 }belum memiliki perbaikan keamanan. perbarui ke{ $slot3 }{ $version }{ $slot4 }atau yang lebih baru.

journal.window.home.security.journal = jurnal Anda belum memiliki perbaikan keamanan. perbarui ke{ $slot1 }{ $version }{ $slot2 }atau yang lebih baru.

journal.window.home.security.unnamed.device = aplikasi solstone di salah satu perangkat Anda belum memiliki perbaikan keamanan. perbarui ke { $version } atau yang lebih baru.

journal.window.home.setup.action.choose = pilih →

journal.window.home.setup.action.finish = selesaikan →

journal.window.home.setup.agent.choose.connector = di{ $slot1 }{ $agent }, pilih

journal.window.home.setup.agent.description = biarkan{ $slot1 }{ $agent }{ $slot2 }atau agen lain membaca jurnal Anda.

journal.window.home.setup.phone.download = dapatkan solstone di ponsel Anda di{ $slot1 }{ $site }, lalu pasangkan dengan jurnal Anda.

journal.window.home.setup.speech.package.repair = perbaiki atau instal ulang aplikasi jurnal, lalu mulai ulang jurnal Anda.

journal.window.home.shape.duplicates.count = { $quantity ->
   *[other] { $count } kemungkinan duplikat
}

journal.window.home.shape.heading = siap ditata

journal.window.home.shape.originals.count = { $quantity ->
   *[other] { $count } file asli untuk ditinjau
}

journal.window.home.shape.suggestions.count = { $quantity ->
   *[other] { $count } saran untuk ditinjau
}

journal.window.home.shape.voice.candidate = periksa apakah suara ini milik Anda

journal.window.home.shape.voice.teach = ajarkan jurnal mengenali suara Anda

journal.window.home.status.backup.attention = cadangan terenkripsi perlu perhatian.

journal.window.home.status.backup.auth.failed = kunci pencadangan tidak dapat membuka tujuan cadangan Anda. periksa cadangan di status.

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · belum ada yang ditambahkan

journal.window.home.status.device.quiet = { $device } · sepi selama { $age }

journal.window.home.status.device.turned.away = { $device } · unggahan ditolak

journal.window.home.status.devices.awaiting.count = { $quantity ->
       *[other] { $count } perangkat yang belum menambahkan apa pun
    }

journal.window.home.status.devices.none = belum ada perangkat yang dipasangkan.

journal.window.home.status.devices.pair = pasangkan perangkat

journal.window.home.status.headline.quiet = semuanya sepi saat ini

journal.window.home.status.headline.ready.empty = jurnal Anda siap

journal.window.home.status.headline.uncertain = tidak dapat memastikan semuanya saat ini

journal.window.home.status.import.action = tinjau dan konfirmasi

journal.window.home.status.import.more.count = { $quantity ->
   *[other] { $count } lagi
}

journal.window.home.status.import.ready = { $source } · siap ditinjau

journal.window.home.status.import.swept.note = satu jam setelah tiba, jurnal Anda menghapus salinan yang menunggu.

journal.window.home.status.import.waiting.note = siap ditinjau sebelum memulai.

journal.window.home.status.search.attention = pencarian perlu perhatian.

journal.window.home.status.service.restarting = { $service } terus berhenti dan mulai ulang.

journal.window.home.status.service.stopped = { $service } berhenti dan tidak mulai ulang sendiri.

journal.window.home.status.transcripts.today = lihat hari ini di kenangan

journal.window.home.text.backup.status.is.unavailable = status pencadangan tidak tersedia.

journal.window.home.text.no.time.measured = tidak ada waktu terukur

journal.window.home.text.originals.the.list.couldn.t.be = file asli · daftar tidak dapat dimuat.

journal.window.home.text.queued.work.status.is.unavailable = status pekerjaan dalam antrean tidak tersedia.

journal.window.home.text.service.status.is.unavailable = status layanan tidak tersedia.

journal.window.home.text.the.backup.key.couldn.t.open = kunci pencadangan tidak dapat membuka tujuan cadangan Anda. periksa cadangan di kesehatan sistem.

journal.window.home.time.ago.day = { $quantity ->
   *[other] { $count } hari yang lalu
}

journal.window.home.time.ago.hour = { $quantity ->
   *[other] { $count } jam yang lalu
}

journal.window.home.time.ago.minute = { $quantity ->
   *[other] { $count } menit yang lalu
}

journal.window.home.time.ago.month = { $quantity ->
   *[other] { $count } bulan yang lalu
}

journal.window.home.time.ago.second = { $quantity ->
   *[other] { $count } detik yang lalu
}

journal.window.home.time.ago.week = { $quantity ->
   *[other] { $count } minggu yang lalu
}

journal.window.home.today.activity.count = { $quantity ->
   *[other] { $activity_count } aktivitas
}

journal.window.home.today.activity.preview.count = { $quantity ->
   *[other] { $preview_count } dari { $activity_count } aktivitas
}

journal.window.home.today.duration.hour.and.minute.count = { $quantity ->
   *[other] { $hours } j { $minute_quantity ->
       *[other] { $minutes } mnt
    }
}

journal.window.home.today.duration.hour.count = { $quantity ->
   *[other] { $hours } j
}

journal.window.home.today.duration.minute.count = { $quantity ->
   *[other] { $minutes } mnt
}

journal.window.home.today.experiences.note = pengalaman dari hari ini dikelompokkan setelah hari berakhir.

journal.window.home.today.facets.measured.count = { $quantity ->
   *[other] waktu di setiap faset · terukur untuk { $measured_count } dari { $activity_count } aktivitas
}

journal.window.home.today.nothing.written.yet = belum ada yang ditulis dari hari ini. jurnal Anda menambah isi bagian ini seiring berjalannya hari.

journal.window.home.today.summary.not.written.yet = ringkasan hari ini belum ditulis.

journal.window.home.visible.text.add.your.phone = tambahkan ponsel Anda

journal.window.home.visible.text.and.authenticate = dan autentikasi.

journal.window.home.visible.text.choose.another.way.when.you.re = pilih cara lain saat Anda siap. jurnal Anda menyimpan semuanya sampai saat itu.

journal.window.home.visible.text.connect.an.agent = hubungkan agen

journal.window.home.visible.text.connections.are.unavailable.right.now = keterkaitan tidak tersedia saat ini.

journal.window.home.visible.text.connections.found.in.your.journal = keterkaitan yang ditemukan di jurnal Anda

journal.window.home.visible.text.couldn.t.be.written.out = tidak dapat dituliskan.

journal.window.home.visible.text.downloading.the.local.model = mengunduh model lokal

journal.window.home.visible.text.downloading.the.speech.model = mengunduh model ucapan

journal.window.home.visible.text.from = dari

journal.window.home.visible.text.from.your.devices.and.apps = dari perangkat dan aplikasi Anda

journal.window.home.visible.text.hasn.t.been.written.out.yet = belum dituliskan.

journal.window.home.visible.text.it.appears.here.as.text = muncul di sini sebagai teks.

journal.window.home.visible.text.leave.out.of.this.week = jangan sertakan dalam minggu ini

journal.window.home.visible.text.left.out.of.this.week = tidak disertakan dalam minggu ini ·

journal.window.home.visible.text.loading.your.week = memuat minggu Anda…

journal.window.home.visible.text.next = berikutnya

journal.window.home.visible.text.no.direct.connections.yet = belum ada keterkaitan langsung.

journal.window.home.visible.text.no.named.connections.yet = belum ada keterkaitan bernama.

journal.window.home.visible.text.no.speech.was.found.in.the = tidak ada ucapan terdeteksi dalam segmen dari

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = tidak ada apa pun dari kemarin untuk ditulis.

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = tidak ada apa pun dari kemarin yang ditulis.

journal.window.home.visible.text.nothing.with.sound.has.reached.your = belum ada apa pun yang berisi suara masuk ke jurnal Anda. aktifkan mikrofon di aplikasi solstone untuk mencobanya.

journal.window.home.visible.text.often.around.events.only = sering ada, hanya acara

journal.window.home.visible.text.on.your.calendar.only = hanya di kalender Anda

journal.window.home.visible.text.on.your.journal.s.computer.run = di komputer jurnal Anda, jalankan:

journal.window.home.visible.text.only.this.week.changes.the.memory = hanya minggu ini yang berubah. kenangan tetap di jurnal Anda.

journal.window.home.visible.text.opens.where.it.came.from.so = pilihan ini membuka tempat asalnya, agar Anda dapat memeriksanya.

journal.window.home.visible.text.previous = sebelumnya

journal.window.home.visible.text.say.a.sentence.out.loud = ucapkan satu kalimat dengan lantang

journal.window.home.visible.text.say.something.next = . ucapkan sesuatu, dan itu akan muncul di segmen berikutnya.

journal.window.home.visible.text.some.source.material.was.unavailable = sebagian bahan sumber tidak tersedia:

journal.window.home.visible.text.speech.from = ucapan dari

journal.window.home.visible.text.the.local.model.didn.t.finish = model lokal tidak selesai diunduh.

journal.window.home.visible.text.the.segment.from = segmen dari

journal.window.home.visible.text.the.speech.model.didn.t.finish = model ucapan tidak selesai diunduh.

journal.window.home.visible.text.then.type = lalu ketik

journal.window.home.visible.text.this.isn.t.right = ini tidak benar

journal.window.home.visible.text.try.again = coba lagi

journal.window.home.visible.text.waiting.for.the.next.segment.this = menunggu segmen berikutnya. ini dapat memakan waktu beberapa menit.

journal.window.home.visible.text.was.written.out = sudah dituliskan.

journal.window.home.visible.text.what.this.summary.covers.wasn.t = yang dicakup ringkasan ini tidak disimpan bersamanya.

journal.window.home.visible.text.yesterday.is.being.written.up = kemarin sedang ditulis…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = jurnal Anda menyimpan semuanya sampai Anda memilih.

journal.window.home.vitals.last.check.timestamp = pemeriksaan terakhir: { $checked_at }.

journal.window.home.vitals.last.known = terakhir diketahui:{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = terakhir terhubung ke jurnal Anda { $last_reached_at }

journal.window.home.week.card.empty = tidak ada apa pun dari minggu ini yang ditampilkan.

journal.window.home.week.card.first.choose = minggu pertama Anda muncul setelah Anda memilih tempat pemikiran berlangsung.

journal.window.home.week.card.first.due.friday = minggu pertama Anda muncul hari Jumat.

journal.window.home.week.card.first.due.monday = minggu pertama Anda muncul hari Senin.

journal.window.home.week.card.first.due.saturday = minggu pertama Anda muncul hari Sabtu.

journal.window.home.week.card.first.due.sunday = minggu pertama Anda muncul hari Minggu.

journal.window.home.week.card.first.due.thursday = minggu pertama Anda muncul hari Kamis.

journal.window.home.week.card.first.due.tuesday = minggu pertama Anda muncul hari Selasa.

journal.window.home.week.card.first.due.wednesday = minggu pertama Anda muncul hari Rabu.

journal.window.home.week.card.next.choose = minggu berikutnya muncul setelah Anda memilih tempat pemikiran berlangsung.

journal.window.home.week.card.next.due.friday = minggu berikutnya muncul hari Jumat.

journal.window.home.week.card.next.due.monday = minggu berikutnya muncul hari Senin.

journal.window.home.week.card.next.due.saturday = minggu berikutnya muncul hari Sabtu.

journal.window.home.week.card.next.due.sunday = minggu berikutnya muncul hari Minggu.

journal.window.home.week.card.next.due.thursday = minggu berikutnya muncul hari Kamis.

journal.window.home.week.card.next.due.tuesday = minggu berikutnya muncul hari Selasa.

journal.window.home.week.card.next.due.wednesday = minggu berikutnya muncul hari Rabu.

journal.window.home.week.card.unchecked = minggu Anda tidak dapat diperiksa.

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }, di jurnal Anda, tidak ada kenangan di halaman ini

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }, kenangan dari tanggal ini

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }, tidak siap tepat waktu

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }, tidak ada apa pun di jurnal Anda

journal.window.home.week.cell.accessible.unknown = { $weekday } { $day },{ $legacy_space }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }, tidak dapat dibaca

journal.window.home.week.day.activities.summary = { $quantity ->
   *[other] aktivitas pada tanggal ini ({ $count })
}

journal.window.home.week.day.long.friday = Jumat

journal.window.home.week.day.long.monday = Senin

journal.window.home.week.day.long.saturday = Sabtu

journal.window.home.week.day.long.sunday = Minggu

journal.window.home.week.day.long.thursday = Kamis

journal.window.home.week.day.long.tuesday = Selasa

journal.window.home.week.day.long.wednesday = Rabu

journal.window.home.week.day.open.activities = buka di aktivitas

journal.window.home.week.day.short.fri = Jum

journal.window.home.week.day.short.mon = Sen

journal.window.home.week.day.short.sat = Sab

journal.window.home.week.day.short.sun = Min

journal.window.home.week.day.short.thu = Kam

journal.window.home.week.day.short.tue = Sel

journal.window.home.week.day.short.wed = Rab

journal.window.home.week.day.short.with.number = { $weekday }{ $slot1 }{ $day }

journal.window.home.week.days.heading = hari demi hari

journal.window.home.week.days.no.memory = tidak ada kenangan di sini dari { $days }.

journal.window.home.week.days.nothing.shared = tidak ada apa pun di jurnal Anda dari { $days }.

journal.window.home.week.days.unreadable = sesuatu dari{ $slot1 }{ $days }{ $slot2 }tidak dapat dibaca.

journal.window.home.week.days.unready = { $quantity ->
   *[other] { $days } tidak siap tepat waktu.
}

journal.window.home.week.end = itulah minggu ini.

journal.window.home.week.intro.empty = tidak ada apa pun dari minggu ini di halaman ini.

journal.window.home.week.intro.memories = { $quantity ->
   *[other] minggu Anda, kenangan dari { $count } hari.
}

journal.window.home.week.leave.out.apply.failed = tidak dapat mengecualikan ini. tidak ada yang berubah.

journal.window.home.week.leave.out.undo.failed = tidak dapat mengembalikan ini. tidak ada yang berubah.

journal.window.home.week.left.out.unreadable = kenangan yang tidak disertakan tidak dapat diperiksa, sehingga semuanya ditampilkan.

journal.window.home.week.load.failed = tidak dapat memuat minggu ini. muat ulang untuk mencoba lagi.

journal.window.home.week.menu.accessible.name = lainnya untuk{ $slot1 }{ $day }

journal.window.home.week.month.april = April

journal.window.home.week.month.august = Agustus

journal.window.home.week.month.december = Desember

journal.window.home.week.month.february = Februari

journal.window.home.week.month.january = Januari

journal.window.home.week.month.july = Juli

journal.window.home.week.month.june = Juni

journal.window.home.week.month.march = Maret

journal.window.home.week.month.may = Mei

journal.window.home.week.month.november = November

journal.window.home.week.month.october = Oktober

journal.window.home.week.month.september = September

journal.window.home.week.navigation.next = { $week } →

journal.window.home.week.navigation.previous = ← { $week }

journal.window.home.week.navigation.today = hari ini

journal.window.home.week.peek.briefing = dari ringkasan harian untuk{ $slot1 }{ $day }

journal.window.home.week.peek.moment = buka momen itu →

journal.window.home.week.peek.thinking = buka di pemikiran →

journal.window.home.week.said.heading = ucapan Anda

journal.window.home.week.said.leave.out.scope = hanya minggu ini yang berubah. apa yang Anda katakan tetap di jurnal Anda.

journal.window.home.week.said.open = buka tempat Anda mengatakannya →

journal.window.home.week.said.unreadable = daftar "ucapan Anda" tidak dapat dibaca.

journal.window.home.week.source.link = sumber

journal.window.home.week.title.current = minggu mulai{ $slot1 }{ $day }{ $slot2 }{ $month }

journal.window.home.week.title.with.year = minggu mulai{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }{ $year }

journal.window.home.week.unreadable.current = minggu mulai{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }tidak dapat dibaca.

journal.window.home.week.unreadable.with.year = minggu mulai{ $slot1 }{ $day }{ $slot2 }{ $month }{ $slot3 }{ $year }, tidak dapat dibaca.

journal.window.home.welcome.first.week.framing = sebagian besar yang disimpan jurnal Anda menjadi berguna setelah sekitar seminggu, setelah jurnal Anda cukup memuat hari-hari Anda untuk menunjukkan pola. untuk saat ini, inilah yang sudah berjalan:

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = status pencadangan tidak tersedia saat ini.

journal.window.home.window.explanation.choose.where.the.thinking.happens = pilih tempat pemikiran berlangsung

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = tidak dapat mengembalikan ini. tidak ada yang berubah.

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = tidak dapat mengecualikan ini. tidak ada yang berubah.

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = tidak dapat menyegarkan cerita hari itu. menampilkan keadaan terakhir yang diketahui.

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = tidak dapat menyegarkan status layanan. menampilkan keadaan terakhir yang diketahui.

journal.window.home.window.explanation.finish.setting.up.confidential.processing = selesaikan penyiapan pemrosesan rahasia

journal.window.home.window.explanation.finish.setting.up.local.thinking = selesaikan penyiapan pemikiran lokal

journal.window.home.window.explanation.finish.setting.up.your.own.model = selesaikan penyiapan model Anda sendiri

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = status pekerjaan dalam antrean tidak tersedia saat ini.

journal.window.home.window.explanation.reload.to.try.again = muat ulang untuk mencoba lagi.

journal.window.home.window.explanation.service.status.is.unavailable.right.now = status layanan tidak tersedia saat ini.

journal.window.home.window.explanation.this.is.where.your.day.comes = di sinilah hari Anda disatukan: yang terjadi, dituliskan, beserta orang dan hal yang terlibat. bagian akan muncul di sini saat apa yang Anda bagikan dengan aplikasi solstone masuk ke jurnal Anda.

journal.window.home.window.explanation.time.in.each.facet = waktu di setiap faset

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = kemarin ditampilkan di sini setelah pemrosesan rahasia disiapkan.

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = kemarin ditampilkan di sini setelah pemikiran lokal disiapkan.

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = kemarin ditampilkan di sini setelah Anda memilih tempat pemikiran berlangsung.

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = kemarin ditampilkan di sini setelah model Anda sendiri disiapkan.

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = kemarin ditampilkan di sini pada pagi hari setelah sesuatu masuk ke jurnal Anda.

journal.window.home.window.explanation.your.first.day.shows.here.by = hari pertama Anda ditampilkan di sini paling lambat pukul 10.00, setelah malam pertama jurnal Anda.

journal.window.home.window.explanation.your.journal.s.computer.can.t = komputer jurnal Anda tidak dapat menjalankan pemikiran lokal

journal.window.home.yesterday.activities.heading = aktivitas

journal.window.home.yesterday.experiences.heading = pengalaman

journal.window.sol.link.capability.runtime.unavailable = aplikasi jurnal tidak menyediakan runtime lokal ini

journal.window.sol.link.fit.blocked.gpu.absent = komputer ini tidak memiliki GPU yang didukung untuk pemikiran lokal, jadi model Anda sendiri dipilih lebih dulu di sini.

journal.window.sol.link.fit.blocked.gpu.memory = komputer ini memiliki { $gb } GB memori GPU. pemikiran lokal perlu GPU dengan minimal 6 GB, jadi model Anda sendiri dipilih lebih dulu di sini.

journal.window.sol.link.fit.blocked.mac.memory = mac ini memiliki memori { $gb } GB. pemikiran lokal perlu minimal 16 GB, jadi model Anda sendiri dipilih lebih dulu di sini.

journal.window.sol.link.fit.blocked.platform = pemikiran lokal tidak tersedia di komputer ini, jadi model Anda sendiri dipilih lebih dulu di sini.

journal.window.sol.link.fit.tight.cpu.transcription = pemikiran lokal berjalan di sini, meski transkripsi ucapan akan berjalan di CPU Anda bersamaan dengannya. model Anda sendiri dipilih lebih dulu agar komputer ini tetap ringan, atau Anda dapat memilih pemikiran lokal dan, di halaman pemikiran, menjadwalkan pemrosesan di luar jam aktif.

journal.window.sol.link.fit.tight.gpu.vram = komputer ini memiliki { $gb } GB memori GPU. pemikiran lokal berjalan di sini, meski memakai beberapa GB memori selama aktif. model Anda sendiri dipilih lebih dulu agar komputer ini tetap ringan, atau Anda dapat memilih pemikiran lokal dan, di halaman pemikiran, menjadwalkan pemrosesan di luar jam aktif.

journal.window.sol.link.fit.tight.low.ram = komputer ini memiliki memori { $gb } GB. pemikiran lokal memakai beberapa GB memori selama aktif. model Anda sendiri dipilih lebih dulu agar komputer ini tetap ringan, atau Anda dapat memilih pemikiran lokal dan, di halaman pemikiran, menjadwalkan pemrosesan di luar jam aktif.

journal.window.sol.link.fit.tight.mac.available = mac ini memiliki memori kosong { $gb } GB saat ini. pemikiran lokal memakai beberapa GB memori selama aktif. model Anda sendiri dipilih lebih dulu agar komputer ini tetap ringan, atau Anda dapat memilih pemikiran lokal dan, di halaman pemikiran, menjadwalkan pemrosesan di luar jam aktif.

journal.window.sol.link.fit.tight.mac.gb = mac ini memiliki memori { $gb } GB. pemikiran lokal berjalan di sini, meski memakai beberapa GB memori selama aktif. model Anda sendiri dipilih lebih dulu agar komputer ini tetap ringan, atau Anda dapat memilih pemikiran lokal dan, di halaman pemikiran, menjadwalkan pemrosesan di luar jam aktif.

journal.window.support.report.automatic.disclosure = jurnal tidak mengirim laporan atau mendaftarkan Anda ke dukungan dengan sendirinya.

journal.window.support.report.open = buat laporan

journal.window.support.report.open.failed = tidak dapat membuka laporan. coba lagi.

journal.window.support.report.review.disclosure = buat laporan di sini. Anda akan meninjau semuanya sebelum jurnal membuka situs web dukungan.

journal.window.support.requests.link = lihat status permintaan

journal.window.view.activities.date.count = { $quantity ->
   *[other] { $count } aktivitas
}

journal.window.view.activities.date.none = tidak ada aktivitas

journal.window.view.activities.date.one = aktivitas

journal.window.view.activities.date.other = aktivitas

journal.window.view.activities.description = apa yang Anda lakukan setiap hari, secara berurutan

journal.window.view.activities.keywords = hari, kalender, faset, dilakukan, rapat

journal.window.view.activities.label = aktivitas

journal.window.view.activities.source = ditulis oleh jurnal Anda dari apa yang Anda bagikan

journal.window.view.agents.description = hubungkan agen untuk membaca dan mencari di jurnal Anda, dalam batas yang Anda pilih

journal.window.view.agents.keywords = claude, chatgpt, mcp, hubungkan, solstone.me, ai, asisten, akses, privasi

journal.window.view.agents.label = agen

journal.window.view.agents.source = agen yang Anda hubungkan

journal.window.view.atmosphere.description = jadikan jurnal Anda server data pribadi Atmosphere Anda, atau hubungkan akun yang sudah ada.

journal.window.view.atmosphere.keywords = Bluesky, PDS, AT Protocol, nama pengguna, handle, solstone.me, Spaces, ruang

journal.window.view.atmosphere.label = Atmosphere

journal.window.view.atmosphere.source = jurnal Anda dan direktori Atmosphere publik

journal.window.view.backup.description = salinan terenkripsi jurnal Anda yang hanya dapat Anda baca

journal.window.view.backup.keywords = pulihkan, kunci, terenkripsi, salinan, pemulihan, cloud, cadangan

journal.window.view.backup.label = cadangan

journal.window.view.backup.source = penyimpanan Anda sendiri, atau penyimpanan yang dioperasikan { $slot1 }

journal.window.view.body.date.count = { $quantity ->
   *[other] { $count } pengukuran
}

journal.window.view.body.date.none = tidak ada pengukuran

journal.window.view.body.date.one = pengukuran

journal.window.view.body.date.other = pengukuran

journal.window.view.body.description = tidur, olahraga, dan pengukuran jantung

journal.window.view.body.keywords = kesehatan, data tubuh, tidur, olahraga, strava, oura, apple, detak jantung, langkah, berat badan, kebugaran

journal.window.view.body.label = data tubuh

journal.window.view.body.source = dari sumber terhubung dan impor Anda

journal.window.view.curation.description = perubahan yang disarankan jurnal Anda, untuk Anda terima atau lewati

journal.window.view.curation.keywords = kurasi, tinjau, saran, duplikat, gabungkan

journal.window.view.curation.label = saran

journal.window.view.curation.source = disarankan oleh jurnal Anda saat bekerja

journal.window.view.entities.description = orang, organisasi, proyek, alat, dan tempat yang disimpan jurnal Anda, untuk diedit, digabung, atau disembunyikan

journal.window.view.entities.keywords = orang, nama, organisasi, perusahaan, proyek, alat, kontak, tempat

journal.window.view.entities.label = entitas

journal.window.view.entities.source = nama yang ditemukan jurnal Anda dalam hal yang disimpannya

journal.window.view.experiences.date.count = { $quantity ->
   *[other] { $count } pengalaman
}

journal.window.view.experiences.description = episode dan momen berkesan yang dikelompokkan dari aktivitas Anda

journal.window.view.experiences.keywords = momen berkesan, cerita, sorotan, momen, hari, aktivitas, pengalaman

journal.window.view.experiences.label = pengalaman

journal.window.view.experiences.source = dikelompokkan oleh jurnal Anda dari aktivitas Anda, atau dimulai oleh Anda

journal.window.view.export.description = siapkan ZIP portabel jurnal Anda untuk disimpan atau dipindahkan ke komputer lain

journal.window.view.export.keywords = ekspor, zip, unduh, pindah, portabel, salinan

journal.window.view.export.label = ekspor

journal.window.view.export.source = semua yang saat ini ada di jurnal ini

journal.window.view.health.description = apakah jurnal Anda tetap terkini: pemrosesan, perangkat, kesalahan

journal.window.view.health.keywords = status, kesehatan sistem, kesalahan, pemrosesan, berjalan, masalah, rusak, lambat, pembaruan, versi

journal.window.view.health.label = kesehatan sistem

journal.window.view.health.source = pemeriksaan milik jurnal Anda sendiri

journal.window.view.home.description = hari ini dan kemarin, sudah dituliskan, serta apa pun yang jurnal Anda perlukan dari Anda

journal.window.view.home.keywords = hari ini, beranda, kemarin, ringkasan, minggu

journal.window.view.home.label = hari ini

journal.window.view.home.source = ditulis oleh jurnal Anda dari semua yang ada di dalamnya

journal.window.view.import.description = impor obrolan, kalender, catatan, audio, dan olahraga

journal.window.view.import.keywords = unggah, impor, chatgpt, claude, gemini, kalender, catatan, strava, file, tambahkan

journal.window.view.import.label = impor

journal.window.view.import.source = file yang Anda masukkan

journal.window.view.items.description = dokumen, catatan, transkrip, foto, dan tangkapan layar di seluruh jurnal Anda

journal.window.view.items.keywords = dokumen, catatan, pdf, foto, tangkapan layar, transkrip, folder, impor, file, gambar

journal.window.view.items.label = item

journal.window.view.items.source = dari folder, impor, dan perangkat Anda

journal.window.view.map.date.count = { $quantity ->
   *[other] { $count } item
}

journal.window.view.map.date.none = tidak ada lokasi

journal.window.view.map.date.one = item

journal.window.view.map.date.other = item

journal.window.view.map.description = di mana Anda berada, hari demi hari, dan tempat yang Anda beri nama

journal.window.view.map.keywords = lokasi, tempat, di mana, gps, perjalanan, peta

journal.window.view.map.label = peta

journal.window.view.map.source = dari aplikasi solstone di ponsel Anda, setelah lokasi aktif di sana

journal.window.view.memories.date.holds = memiliki entri

journal.window.view.memories.description = foto, percakapan, dan tempat dari satu hari di jurnal Anda

journal.window.view.memories.keywords = transkrip, kenangan, hari, lini masa, foto, percakapan, tempat, audio, layar, rekaman, ucapan, dengar

journal.window.view.memories.label = kenangan

journal.window.view.memories.source = dari perangkat dan impor Anda

journal.window.view.more.label = lainnya

journal.window.view.network.description = pasangkan ponsel atau komputer, serta cara perangkat Anda terhubung ke jurnal Anda

journal.window.view.network.keywords = perangkat, pasangkan, ponsel, komputer, pribadi, tautan, qr, wifi, wi-fi, internet, koneksi, tablet, jaringan

journal.window.view.network.label = jaringan

journal.window.view.network.source = perangkat Anda

journal.window.view.notifications.description = baca refleksi mingguan, pemberitahuan akses, dan peringatan yang disimpan di jurnal Anda.

journal.window.view.notifications.keywords = pemberitahuan, peringatan, riwayat, notifikasi

journal.window.view.notifications.label = notifikasi

journal.window.view.notifications.source = dari jurnal Anda, termasuk saat peringatan nonaktif

journal.window.view.search.description = temukan kata dan frasa di mana saja di jurnal Anda

journal.window.view.search.keywords = cari, temukan, lihat

journal.window.view.search.label = pencarian

journal.window.view.search.source = semua yang disimpan jurnal Anda

journal.window.view.settings.description = profil, kunci, transkripsi, penyimpanan, dan faset Anda

journal.window.view.settings.keywords = profil, faset, kunci, penyimpanan, retensi, transkripsi, kata sandi, masuk, bahasa, zona waktu, privasi, hapus, tong sampah, log, pengaturan

journal.window.view.settings.label = pengaturan

journal.window.view.sources.description = kapan perangkat Anda terakhir menambahkan sesuatu ke jurnal Anda.

journal.window.view.sources.keywords = sumber, perangkat, audio, layar, ditambahkan, mikrofon, kamera, email, browser, ponsel, privasi

journal.window.view.sources.label = sumber

journal.window.view.sources.source = perangkat yang Anda pasangkan

journal.window.view.speakers.date.count = { $quantity ->
   *[other] { $count } segmen
}

journal.window.view.speakers.date.none = tidak ada segmen

journal.window.view.speakers.date.one = segmen

journal.window.view.speakers.date.other = segmen

journal.window.view.speakers.description = suara dalam audio Anda: ajarkan milik Anda, beri nama yang lain, perbaiki siapa mengatakan apa

journal.window.view.speakers.keywords = suara, siapa, ucapan, pembicara

journal.window.view.speakers.label = pembicara

journal.window.view.speakers.source = suara dalam audio yang Anda bagikan

journal.window.view.stats.description = berapa banyak yang disimpan jurnal Anda, dan berapa banyak pemrosesan yang sudah dilakukan

journal.window.view.stats.keywords = penggunaan, token, disk, jam, angka, penyimpanan, statistik

journal.window.view.stats.label = statistik

journal.window.view.stats.source = hitungan milik jurnal Anda sendiri

journal.window.view.status.label = status

journal.window.view.support.description = buat laporan, atau lihat status laporan yang sudah Anda buat

journal.window.view.support.keywords = bantuan, laporkan, bug, masalah, kontak, pertanyaan, dukungan

journal.window.view.support.label = dukungan

journal.window.view.thinking.description = tempat pemikiran berlangsung, dan setiap proses

journal.window.view.thinking.keywords = model, ai, pemrosesan, lokal, claude, gemini, gpt, proses, chatgpt, kunci api, privasi, pemikiran

journal.window.view.thinking.label = pemikiran

journal.window.view.thinking.source = di komputer jurnal Anda, pada pemrosesan rahasia yang dioperasikan { $slot1 }, atau dengan model Anda sendiri

journal.window.view.tiles.description = lihat, tambahkan, dan kelola petak di jurnal Anda

journal.window.view.tiles.keywords = petak, petak web, tampilan, aplikasi, dasl

journal.window.view.tiles.label = petak

journal.window.view.tiles.source = dibuat di atas Web Tiles, standar terbuka

journal.window.view.transcripts.date.count = { $quantity ->
   *[other] { $count } segmen
}

journal.window.view.transcripts.date.none = tidak ada segmen

journal.window.view.transcripts.date.one = segmen

journal.window.view.transcripts.date.other = segmen

journal.window.view.transcripts.description = apa yang dikatakan dan ada di layar, momen demi momen, beserta audionya

journal.window.view.transcripts.label = transkrip

journal.window.view.transcripts.source = dari mikrofon dan layar Anda melalui aplikasi solstone, dan dari impor

journal.window.view.year.description = setahun penuh sekaligus: setiap hari, serta setiap tempat dan nama per minggu

journal.window.view.year.keywords = tahun, kalender, tempat, orang, nama, minggu

journal.window.view.year.label = tahun

journal.window.view.year.source = dihitung dari yang disimpan jurnal Anda

journal.window.body.label.night = tidur malam

journal.window.body.label.nap = tidur siang

journal.window.body.label.session = sesi

journal.window.body.label.long.sleep = tidur panjang

journal.window.body.label.late.nap = tidur singkat di penghujung hari

journal.window.body.label.workout = olahraga

journal.window.body.stage.asleep.core = tidur inti

journal.window.body.stage.asleep.deep = tidur lelap

journal.window.body.stage.asleep.light = tidur ringan

journal.window.body.stage.asleep.rem = tidur REM

journal.window.body.stage.asleep.unspecified = tidur tidak ditentukan

journal.window.body.stage.asleep = tertidur

journal.window.body.stage.awake = terjaga

journal.window.body.stage.in.bed = di tempat tidur

journal.window.body.metric.heart.rate = detak jantung

journal.window.body.metric.resting.heart.rate = detak jantung istirahat

journal.window.body.metric.walking.heart.rate.average = rata-rata detak jantung saat berjalan

journal.window.body.metric.hrv.sdnn = variabilitas detak jantung SDNN

journal.window.body.metric.hrv = HRV

journal.window.body.metric.overnight.hrv = HRV semalaman

journal.window.body.metric.blood.glucose = glukosa darah

journal.window.body.metric.oxygen.saturation = saturasi oksigen

journal.window.body.metric.spo2 = SpO2

journal.window.body.metric.daily.spo2 = SpO2 harian

journal.window.body.metric.respiratory.rate = laju pernapasan

journal.window.body.metric.blood.pressure.systolic = tekanan darah sistolik

journal.window.body.metric.blood.pressure.diastolic = tekanan darah diastolik

journal.window.body.metric.body.temperature = suhu tubuh

journal.window.body.metric.basal.body.temperature = suhu tubuh basal

journal.window.body.metric.body.mass = massa tubuh

journal.window.body.metric.weight = berat badan

journal.window.body.metric.body.fat.percentage = persentase lemak tubuh

journal.window.body.metric.vo2.max = VO2 maks

journal.window.body.metric.step.count = jumlah langkah

journal.window.body.metric.distance.walking.running = jarak berjalan dan berlari

journal.window.body.metric.distance.cycling = jarak bersepeda

journal.window.body.metric.distance.swimming = jarak berenang

journal.window.body.metric.flights.climbed = lantai dinaiki

journal.window.body.metric.headache = sakit kepala

journal.window.body.metric.dietary.water = asupan air

journal.window.body.metric.dietary.caffeine = asupan kafein

journal.window.body.metric.dietary.energy.consumed = asupan energi makanan

journal.window.body.metric.daily.readiness = kesiapan harian

journal.window.body.metric.daily.sleep = tidur harian

journal.window.body.metric.daily.movement = gerak harian

journal.window.body.metric.daily.stress = stres harian

journal.window.body.metric.daily.resilience = ketahanan harian

journal.window.body.metric.cardiovascular.age = usia kardiovaskular

journal.window.body.metric.daily.summary = ringkasan harian

journal.window.body.metric.sleep.scores = skor tidur

journal.window.body.metric.hydration = hidrasi

journal.window.body.metric.fitness.age = usia kebugaran

journal.window.body.metric.menstrual.cycle.summary = ringkasan siklus menstruasi

journal.window.body.metric.menstrual.cycle.day = hari siklus menstruasi

journal.window.body.metric.nutrition = nutrisi

journal.window.day.speech.waits =
    { $count ->
   *[other] { $count } entri memiliki rekaman audio yang menunggu transkripsi { $language }. ucapan di dalamnya ditambahkan ke hari tersebut setelah selesai ditranskripsi.
}

journal.window.health.speech.packs.explanation.not.offered.yet = jurnal Anda menyimpan rekaman audio tersebut dan mentranskripsinya secara otomatis setelah transkripsi { $language } siap untuk jurnal Anda.

journal.window.home.languages.waits.body = kami peduli dengan { $language }, dan kami sedang berupaya mendukungnya secara penuh. tombol dan menu di sini tidak berubah mengikuti pengaturan bahasa jurnal Anda; semuanya mengikuti bahasa komputer Anda saat Anda membuka tampilan ini dari aplikasi jurnal atau, di linux, dengan menjalankan "solstone journal open". mengubah ucapan { $language } menjadi teks belum siap, sehingga rekaman audio baru menunggu di jurnal Anda. rekaman tersebut ditranskripsi secara otomatis setelah fitur itu siap untuk jurnal Anda.

journal.window.home.originals.row.preview = lihat momen ini
