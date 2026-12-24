journal.setup.fits.app = berjalan di setiap perangkat yang Anda pilih dan menerima apa yang Anda bagikan dengannya. semuanya masuk ke jurnal Anda.

journal.setup.fits.app.term = aplikasi { $platform_name }

journal.setup.fits.journal.computer = berada di komputer jurnal Anda dan menyimpan semua yang masuk ke dalamnya.

journal.setup.fits.journal.phone = berada di ponsel ini dan menyimpan semua yang masuk ke dalamnya.

journal.setup.fits.thinking = membantu jurnal Anda memahami apa yang disimpannya. pilih di bawah tempat pemikiran berlangsung, atau nanti.

journal.setup.fits.thinking.term = pemikiran

journal.setup.fits.title = cara semuanya tersusun

journal.setup.footer.computer = jurnal Anda disimpan di komputer jurnal Anda. pemikiran menggunakan opsi yang Anda pilih.

journal.setup.footer.phone = jurnal Anda disimpan di ponsel ini. pemikiran menggunakan opsi yang Anda pilih.

journal.window.automatic.update.notice.paused.body = jurnal Anda gagal menginstal pembaruan dua kali berturut-turut, sehingga berhenti mencoba. versi yang Anda miliki tetap berjalan.

journal.window.automatic.update.notice.paused.title = pembaruan otomatis berhenti

journal.window.briefing.coverage.activities = { $count ->
       *[other] { $count } aktivitas
    }

journal.window.briefing.coverage.list = { $items }; { $item }

journal.window.briefing.coverage.location = { $count ->
       *[other] { $count } entri lokasi
    }

journal.window.briefing.coverage.note = Tidak ada di ringkasan ini: { $items }.

journal.window.briefing.coverage.pulse = ringkasan berjalan terbaru

journal.window.briefing.coverage.stories = { $count ->
       *[other] cerita dari { $count } aktivitas
    }

journal.window.briefing.gap.activities = { $count ->
       *[other] aktivitas yang tidak disertakan: { $count }.
    }

journal.window.briefing.gap.facets = faset aktif

journal.window.briefing.gap.file = aktivitas dari { $facet }, yang tidak dapat dibaca

journal.window.briefing.gap.id = aktivitas dari { $facet } mencakup item tanpa ID aktivitas

journal.window.briefing.gap.line = aktivitas dari { $facet } mencakup baris yang tidak dapat dibaca

journal.window.briefing.gap.location = { $count ->
       *[other] entri lokasi yang tidak disertakan: { $count }.
    }

journal.window.briefing.gap.pulse = pulse terbaru

journal.window.briefing.gap.stories = { $count ->
       *[other] cerita aktivitas yang tidak disertakan: { $count }.
    }

journal.window.briefing.section.attention = Perlu Perhatian

journal.window.briefing.section.empty = Tidak ada yang perlu dilaporkan.

journal.window.briefing.section.yesterday = Kemarin

journal.window.chrome.connection.connecting = menghubungkan…

journal.window.chrome.connection.delayed = beberapa fitur mungkin tertunda

journal.window.chrome.connection.reconnecting = koneksi terputus. menghubungkan kembali

journal.window.chrome.console.action.clear = bersihkan

journal.window.chrome.console.action.close = tutup

journal.window.chrome.console.action.send = kirim

journal.window.chrome.console.action.send.all = kirim ke dukungan

journal.window.chrome.console.action.show.details = tampilkan detail

journal.window.chrome.console.detail.location.label = lokasi

journal.window.chrome.console.detail.message.label = pesan

journal.window.chrome.console.detail.stack.label = stack

journal.window.chrome.console.empty = tidak ada pesan sistem pada sesi ini.

journal.window.chrome.console.heading = pesan sistem

journal.window.chrome.console.link.label = pesan sistem

journal.window.chrome.console.reporting.off = pengiriman laporan nonaktif.

journal.window.chrome.console.summary.load.failed = tidak dapat memuat sebagian halaman ini.

journal.window.chrome.console.summary.request.failed = tidak dapat menyelesaikan permintaan itu.

journal.window.chrome.console.summary.unexpected = ada sesuatu di halaman ini yang tidak berfungsi.

journal.window.chrome.console.tab.all = semua

journal.window.chrome.console.tab.errors = kesalahan

journal.window.chrome.console.tab.info = info

journal.window.chrome.console.tab.warnings = peringatan

journal.window.chrome.day.zones.all = waktu tanggal ini menggunakan { $zones }

journal.window.chrome.day.zones.part = sebagian waktu tanggal ini menggunakan { $zones }

journal.window.chrome.log.read.failed = log itu tidak dapat dibaca. muat ulang untuk mencoba lagi.

journal.window.chrome.portal.english.notice = ketentuan dan langkah kontrak di portal layanan tersedia dalam bahasa Inggris. jika ada pertanyaan, tanyakan di support.solstone.app.

journal.window.chrome.reload.hint = muat ulang untuk mencoba lagi.

journal.window.chrome.report.action.cancel = batal

journal.window.chrome.report.action.send = lanjutkan ke dukungan

journal.window.chrome.report.app.label = aplikasi

journal.window.chrome.report.button.label = laporkan ini

journal.window.chrome.report.default.subject = kesalahan dasbor

journal.window.chrome.report.error.code.label = kode kesalahan

journal.window.chrome.report.privacy.note = tidak ada yang keluar dari jurnal ini sampai Anda mengirim formulir di situs web dukungan.

journal.window.chrome.report.recent.label = baris kesalahan terbaru

journal.window.chrome.report.route.label = rute

journal.window.chrome.report.title = tinjau laporan ini

journal.window.chrome.retry = coba lagi

journal.window.chrome.section.error = tidak dapat memuat bagian ini

journal.window.chrome.still.working = masih diproses…

journal.window.chrome.unknown.error = terjadi kesalahan. muat ulang untuk mencoba lagi.

journal.window.chrome.view.status.document.title = { $view ->
        [agents] agen - journal
        [activities] aktivitas - journal
        [backup] cadangan - journal
        [body] data tubuh - journal
        [curation] saran - journal
        [entities] entitas - journal
        [health] status - journal
        [home] hari ini - journal
        [import] impor - journal
        [map] peta - journal
        [more] lainnya - journal
        [network] jaringan - journal
        [search] pencarian - journal
        [settings] pengaturan - journal
        [sources] sumber - journal
        [speakers] pembicara - journal
        [stats] statistik - journal
        [support] dukungan - journal
        [thinking] pemikiran - journal
        [transcripts] transkrip - journal
        [year] tahun - journal
       *[other] { $fallback_label } - journal
    }

journal.window.chrome.zone.time = waktu { $label }

journal.window.entities.accessible.label.dismiss = tutup

journal.window.entities.accessible.name.close = tutup

journal.window.entities.accessible.name.entity.folders = folder entitas

journal.window.entities.accessible.name.search.detected.entities = cari entitas terdeteksi

journal.window.entities.accessible.name.search.entities = cari entitas

journal.window.entities.accessible.name.search.entity.cards = cari kartu entitas

journal.window.entities.accessible.name.sort.entities = urutkan entitas

journal.window.entities.button.detail.reattach = kaitkan kembali

journal.window.entities.button.label.attach.to.facet = kaitkan ke faset

journal.window.entities.button.label.cancel = batal

journal.window.entities.button.label.detach = lepaskan kaitan

journal.window.entities.button.label.hide = sembunyikan

journal.window.entities.button.label.next = berikutnya

journal.window.entities.button.label.previous = sebelumnya

journal.window.entities.button.label.save.changes = simpan perubahan

journal.window.entities.column.heading.description = deskripsi

journal.window.entities.column.heading.name = nama

journal.window.entities.connections.calendar.heading = hanya dari kalender Anda ({ $count })

journal.window.entities.connections.calendar.last.day = { $day }

journal.window.entities.connections.direct.heading = bukti langsung ({ $count })

journal.window.entities.connections.events.disclosure = { $events_quantity ->
       *[other] { $events } hanya dari acara bersama
    }

journal.window.entities.connections.evidence.show.more = { $shown_quantity ->
       *[other] menampilkan { $shown } dari { $total_quantity ->
       *[other] { $total }
    }. tampilkan lebih banyak
    }

journal.window.entities.connections.row.attendance = { $total_quantity ->
       *[other] { $total } acara bersama · { $day }
    }

journal.window.entities.connections.row.direct = { $total_quantity ->
       *[other] { $total } momen · { $day }
    }

journal.window.entities.connections.showing.count = { $shown_quantity ->
       *[other] menampilkan { $shown } dari { $total_quantity ->
       *[other] { $total }
    }
    }

journal.window.entities.connections.summary = { $direct_quantity ->
       *[other] { $direct } dengan bukti langsung · { $shared_quantity ->
       *[other] { $shared }
    } hanya dari acara bersama
    }

journal.window.entities.connections.summary.with.calendar = { $direct_quantity ->
       *[other] { $direct } dengan bukti langsung · { $shared_quantity ->
       *[other] { $shared }
    } hanya dari acara bersama · { $calendar_quantity ->
       *[other] { $calendar }
    } hanya dari kalender Anda
    }

journal.window.entities.connections.you.calendar.latest = hanya di kalender Anda · terbaru { $day }

journal.window.entities.connections.you.latest.attended.with = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: acara ({ $day })
    }

journal.window.entities.connections.you.latest.co.present = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: di sekitar ({ $day })
    }

journal.window.entities.connections.you.latest.created = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: dibuat ({ $day })
    }

journal.window.entities.connections.you.latest.fallback = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: { $evidence_name } ({ $day })
    }

journal.window.entities.connections.you.latest.family.of = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: keluarga ({ $day })
    }

journal.window.entities.connections.you.latest.knows = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: mengenal ({ $day })
    }

journal.window.entities.connections.you.latest.mentioned = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: disebutkan ({ $day })
    }

journal.window.entities.connections.you.latest.messaged.with = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: berkirim pesan ({ $day })
    }

journal.window.entities.connections.you.latest.other = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: terkait ({ $day })
    }

journal.window.entities.connections.you.latest.party.of = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: terlibat dalam ({ $day })
    }

journal.window.entities.connections.you.latest.reports.to = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: melapor kepada ({ $day })
    }

journal.window.entities.connections.you.latest.scheduled.with = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: dijadwalkan ({ $day })
    }

journal.window.entities.connections.you.latest.spoke.with = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: berbicara ({ $day })
    }

journal.window.entities.connections.you.latest.uses = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: menggunakan ({ $day })
    }

journal.window.entities.connections.you.latest.works.at = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: bekerja di ({ $day })
    }

journal.window.entities.connections.you.latest.works.with = { $moments_quantity ->
       *[other] { $moments } momen bersama · terbaru: bekerja dengan ({ $day })
    }

journal.window.entities.copy.cards.empty = belum ada entitas di faset ini. beri bintang pada apa pun di bawah yang ingin Anda pertahankan, atau tambahkan sendiri.

journal.window.entities.copy.conn.ambiguous = ini mungkin cocok dengan lebih dari satu entitas.

journal.window.entities.copy.conn.calendar.only = hanya kalender

journal.window.entities.copy.conn.empty = belum ada keterkaitan yang tercatat. keterkaitan muncul saat entitas ini muncul bersama seseorang atau sesuatu yang lain.

journal.window.entities.copy.conn.events.only = hanya acara

journal.window.entities.copy.conn.evidence.caption = momen di balik ini: bukti, bukan kesimpulan

journal.window.entities.copy.conn.evidence.failed = tidak dapat memuat momen ini. coba lagi.

journal.window.entities.copy.conn.evidence.more = menampilkan { $slot1 } dari { $slot2 }. tampilkan lebih banyak

journal.window.entities.copy.conn.evidence.view.entity = lihat entitas →

journal.window.entities.copy.conn.horizon = keterkaitan dari waktu di tempat yang sama hanya mundur sampai { $slot1 }. { $slot2 } hari sebelumnya masih ada di jurnal Anda; keterkaitan tersebut belum dibuat.

journal.window.entities.copy.conn.horizon.one = keterkaitan dari waktu di tempat yang sama hanya mundur sampai { $slot1 }. satu hari sebelumnya masih ada di jurnal Anda; keterkaitan tersebut belum dibuat.

journal.window.entities.copy.conn.index.action = periksa kesehatan sistem →

journal.window.entities.copy.conn.index.status.action = periksa status jurnal →

journal.window.entities.copy.conn.index.unavailable = keterkaitan tidak tersedia saat ini.

journal.window.entities.copy.conn.kind.chip.words.mentioned = penyebutan

journal.window.entities.copy.conn.kind.words.attended.with = acara

journal.window.entities.copy.conn.kind.words.co.present = hadir bersama

journal.window.entities.copy.conn.kind.words.created = dibuat

journal.window.entities.copy.conn.kind.words.family.of = keluarga

journal.window.entities.copy.conn.kind.words.knows = mengenal

journal.window.entities.copy.conn.kind.words.mentioned = disebutkan

journal.window.entities.copy.conn.kind.words.messaged.with = berkirim pesan

journal.window.entities.copy.conn.kind.words.other = terkait

journal.window.entities.copy.conn.kind.words.party.of = terlibat dalam

journal.window.entities.copy.conn.kind.words.reports.to = melapor kepada

journal.window.entities.copy.conn.kind.words.scheduled.with = dijadwalkan

journal.window.entities.copy.conn.kind.words.spoke.with = berbicara

journal.window.entities.copy.conn.kind.words.uses = menggunakan

journal.window.entities.copy.conn.kind.words.works.at = bekerja di

journal.window.entities.copy.conn.kind.words.works.with = bekerja dengan

journal.window.entities.copy.conn.label.fallbacks.co.present = waktu di tempat yang sama

journal.window.entities.copy.conn.label.fallbacks.mentioned = muncul dalam percakapan

journal.window.entities.copy.conn.label.fallbacks.spoke.with = percakapan

journal.window.entities.copy.conn.load.failed = tidak dapat memuat keterkaitan. coba lagi.

journal.window.entities.copy.conn.row.meta = { $slot1 } momen · { $slot2 }

journal.window.entities.copy.conn.row.meta.attendance = { $slot1 } acara bersama · { $slot2 }

journal.window.entities.copy.conn.row.meta.one = 1 momen · { $slot1 }

journal.window.entities.copy.conn.row.meta.one.attendance = 1 acara bersama · { $slot1 }

journal.window.entities.copy.conn.row.meta.scheduled = { $slot1 }

journal.window.entities.copy.conn.source.word.fallback = yang disimpan jurnal Anda

journal.window.entities.copy.conn.source.words.calendar = acara kalender

journal.window.entities.copy.conn.source.words.co.presence = momen bersama

journal.window.entities.copy.conn.source.words.document = dokumen

journal.window.entities.copy.conn.source.words.event.legacy = acara kalender lama

journal.window.entities.copy.conn.source.words.mention = percakapan

journal.window.entities.copy.conn.source.words.messaging = pesan

journal.window.entities.copy.conn.source.words.observation = yang disimpan jurnal Anda

journal.window.entities.copy.conn.source.words.participation = item aktivitas

journal.window.entities.copy.conn.source.words.relation = yang disimpan jurnal Anda

journal.window.entities.copy.conn.source.words.speaker = percakapan

journal.window.entities.copy.conn.summary = { $slot1 } dengan bukti langsung · { $slot2 } hanya dari acara bersama

journal.window.entities.copy.conn.summary.calendar = { $slot1 } hanya dari kalender Anda

journal.window.entities.copy.conn.with.you.eyebrow = bersama Anda

journal.window.entities.copy.conn.with.you.failed = baru saja tidak dapat memeriksa riwayat Anda sendiri dengan entitas ini.

journal.window.entities.copy.conn.with.you.summary = { $slot1 } momen bersama · terbaru: { $slot2 } ({ $slot3 })

journal.window.entities.copy.conn.with.you.summary.one = 1 momen bersama · terbaru: { $slot1 } ({ $slot2 })

journal.window.entities.copy.conn.with.you.summary.scheduled = hanya di kalender Anda · terbaru { $slot1 }

journal.window.entities.copy.conn.with.you.toggle = momen di balik ini ›

journal.window.entities.copy.detach.confirm = lepaskan kaitan { $slot1 } dari { $slot2 }? tetap ada di jurnal Anda dan dapat dikaitkan kembali kapan saja.

journal.window.entities.copy.detach.done = kaitan dilepaskan dari { $slot1 }. { $slot2 } masih ada di jurnal Anda.

journal.window.entities.copy.detach.find.action = temukan di jurnal Anda →

journal.window.entities.copy.detach.reattach.action = kaitkan kembali →

journal.window.entities.copy.detected.all.hidden = semua yang terdeteksi di sini belakangan ini tersembunyi.

journal.window.entities.copy.detected.empty = belum ada apa-apa di sini. seiring Anda menambahkan data ke jurnal Anda, orang, tempat, dan hal lain akan muncul di sini.

journal.window.entities.copy.detected.hidden.badge = tersembunyi

journal.window.entities.copy.detected.hidden.count = { $slot1 } nama tersembunyi di { $slot2 }

journal.window.entities.copy.detected.hidden.count.one = 1 nama tersembunyi di { $slot1 }

journal.window.entities.copy.detected.hidden.heading = tersembunyi di { $slot1 }

journal.window.entities.copy.detected.hidden.last = terakhir terdeteksi { $slot1 }

journal.window.entities.copy.detected.hidden.lede = nama tersembunyi tetap ada di jurnal Anda dan tetap tersembunyi sesering apa pun terdeteksi lagi. deteksinya di sini tidak disertakan dalam pencarian, agen yang terhubung tidak dapat mengaksesnya, dan jurnal Anda tidak akan menambahkannya ke faset ini.

journal.window.entities.copy.detected.hidden.show = tampilkan yang tersembunyi

journal.window.entities.copy.detected.hidden.stop.show = berhenti menampilkan yang tersembunyi

journal.window.entities.copy.detected.hide.action = sembunyikan { $slot1 } di { $slot2 }

journal.window.entities.copy.detected.hide.done = { $slot1 } disembunyikan di { $slot2 }.

journal.window.entities.copy.detected.hide.done.detail = tetap tersembunyi sesering apa pun terdeteksi lagi.

journal.window.entities.copy.detected.hide.failed = tidak dapat menyembunyikan { $slot1 }. tidak ada yang berubah.

journal.window.entities.copy.detected.hide.no.search = pencarian dan agen yang terhubung mungkin masih menemukan deteksinya di sini.

journal.window.entities.copy.detected.hide.try.again = coba lagi

journal.window.entities.copy.detected.still.hidden = { $slot1 } masih cocok dengan { $slot2 }, entitas tersembunyi.

journal.window.entities.copy.detected.still.hidden.open = buka { $slot1 }

journal.window.entities.copy.detected.unhide = tampilkan lagi

journal.window.entities.copy.detected.unhide.failed = tidak dapat menampilkan lagi { $slot1 }. tidak ada yang berubah.

journal.window.entities.copy.detected.unreadable = deteksi tidak dapat ditampilkan di sini. jurnal Anda tidak dapat membaca nama yang Anda sembunyikan di faset ini.

journal.window.entities.copy.faces.busy = jurnal Anda sedang sibuk memproses data wajah saat ini, sehingga tidak ada yang berubah.

journal.window.entities.copy.faces.change = ubah foto profil

journal.window.entities.copy.faces.changed = ini berubah sejak halaman dimuat, sehingga tidak diurungkan.

journal.window.entities.copy.faces.chosen.alt = foto profil { $slot1 }

journal.window.entities.copy.faces.confirmed.lede = Anda memilih foto profil ini untuk { $slot1 }.

journal.window.entities.copy.faces.disabled = saran foto profil nonaktif, sehingga tidak ada yang berubah.

journal.window.entities.copy.faces.dismissed.lede = Anda memilih untuk tidak memakai foto profil untuk { $slot1 }. jika wajah lain yang mungkin merupakan { $slot2 } muncul, wajah tersebut dapat ditampilkan di sini.

journal.window.entities.copy.faces.done.chosen = foto profil untuk { $slot1 } disimpan.

journal.window.entities.copy.faces.done.dismissed = tidak ada foto profil untuk { $slot1 }.

journal.window.entities.copy.faces.done.rejected = baik, itu bukan { $slot1 }.

journal.window.entities.copy.faces.face.alt = wajah dari rapat ({ $slot1 }) yang mungkin adalah { $slot2 }

journal.window.entities.copy.faces.facet.hint = pilih foto profil untuk { $slot1 }

journal.window.entities.copy.faces.failed = tidak tersimpan.

journal.window.entities.copy.faces.from.day = dari rapat ({ $slot1 })

journal.window.entities.copy.faces.gone = wajah itu sudah tidak tersedia.

journal.window.entities.copy.faces.heading = foto profil

journal.window.entities.copy.faces.load.failed = wajah-wajah ini tidak dapat dimuat.

journal.window.entities.copy.faces.merge.reason = wajah dari rapat Anda menunjukkan bahwa keduanya mungkin orang yang sama.

journal.window.entities.copy.faces.none = bukan salah satunya

journal.window.entities.copy.faces.not.them = bukan { $slot1 }

journal.window.entities.copy.faces.possible.lede = wajah-wajah dari rapat Anda ini mungkin adalah { $slot1 }. tidak ada yang digunakan sampai Anda memilih salah satunya.

journal.window.entities.copy.faces.possible.title = pilih foto profil untuk { $slot1 }

journal.window.entities.copy.faces.refresh = segarkan

journal.window.entities.copy.faces.remove = jangan pakai foto profil

journal.window.entities.copy.faces.retry = coba lagi

journal.window.entities.copy.faces.see.others = pilih yang lain

journal.window.entities.copy.faces.settings.link = aktifkan saran di Pengaturan

journal.window.entities.copy.faces.show.again = urungkan

journal.window.entities.copy.faces.source.anchored = di samping namanya

journal.window.entities.copy.faces.source.box = di petak videonya

journal.window.entities.copy.faces.stale = ini berubah sejak halaman dimuat, sehingga tidak ada yang disimpan.

journal.window.entities.copy.faces.suggested.badge = disarankan

journal.window.entities.copy.faces.suggested.lede = jurnal Anda memilih wajah ini dari rekaman rapat Anda. ini hanya saran sampai Anda menyetujuinya.

journal.window.entities.copy.faces.suggested.lede.photos = jurnal Anda memilih foto profil ini dari rapat Anda. ini hanya saran sampai Anda menyetujuinya.

journal.window.entities.copy.faces.suggested.title = apakah ini { $slot1 }?

journal.window.entities.copy.faces.unconfirmed.alt = wajah dari rapat yang mungkin adalah { $slot1 }, belum dikonfirmasi

journal.window.entities.copy.faces.unconfirmed.badge = belum dikonfirmasi

journal.window.entities.copy.faces.undo = urungkan

journal.window.entities.copy.faces.undone = diurungkan.

journal.window.entities.copy.faces.use = gunakan foto profil ini

journal.window.entities.copy.faces.yes = ya, gunakan foto profil ini

journal.window.entities.copy.grid.clear.range = bersihkan rentang

journal.window.entities.copy.grid.day.one = hari

journal.window.entities.copy.grid.day.other = hari

journal.window.entities.copy.grid.default.day = hari terbaru: { $slot1 }

journal.window.entities.copy.grid.lede = { $slot1 } { $slot2 } dalam { $slot3 } { $slot4 }

journal.window.entities.copy.grid.range = { $slot1 } – { $slot2 }

journal.window.entities.copy.grid.show.all = tampilkan semua { $slot1 } { $slot2 }

journal.window.entities.copy.grid.title = catatan dari waktu ke waktu

journal.window.entities.copy.grid.unit.none = belum ada

journal.window.entities.copy.grid.unit.one = catatan

journal.window.entities.copy.grid.unit.other = catatan

journal.window.entities.copy.hide.pane.help = memindahkannya ke bagian tersembunyi, tempat Anda dapat menampilkannya lagi. catatan dan deteksi entitas itu di fasetnya tidak lagi muncul di pencarian, dan agen yang terhubung tidak dapat mengaksesnya.

journal.window.entities.copy.obs.disclosure = menampilkan { $slot1 } terbaru dari { $slot2 } momen

journal.window.entities.copy.obs.empty = belum ada apa-apa dengan { $slot1 }.

journal.window.entities.copy.obs.heading = catatan

journal.window.entities.copy.obs.load.failed = catatan ini tidak dapat dimuat. coba lagi →

journal.window.entities.copy.obs.source.link.title = lihat tanggal ini

journal.window.entities.copy.scope.empty.action = tampilkan seluruh jurnal Anda

journal.window.entities.copy.scope.empty.body = entitas muncul di sini seiring jurnal Anda menyimpan orang, tempat, dan proyek di faset ini.

journal.window.entities.copy.scope.empty.title = belum ada apa-apa di { $slot1 }.

journal.window.entities.copy.scope.facet.missing = faset itu sudah tidak ada di jurnal Anda, jadi ini adalah seluruh jurnal Anda.

journal.window.entities.copy.scope.showing = menampilkan

journal.window.entities.copy.scope.whole.journal = seluruh jurnal Anda

journal.window.entities.copy.trust.action.failed = perubahan entitas itu tidak selesai.

journal.window.entities.copy.trust.heading = penggabungan dan alias

journal.window.entities.copy.trust.history.change = { $slot1 } → { $slot2 }

journal.window.entities.copy.trust.history.empty = belum ada riwayat identitas yang tersedia.

journal.window.entities.copy.trust.history.heading = riwayat versi

journal.window.entities.copy.trust.history.suggested.by = disarankan oleh { $slot1 }

journal.window.entities.copy.trust.history.summary = { $slot1 } · { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.identity.none = tidak ada identitas sebelumnya

journal.window.entities.copy.trust.identity.summary = { $slot1 } · { $slot2 } · juga dikenal sebagai: { $slot3 }

journal.window.entities.copy.trust.load.failed = tidak dapat memuat detail penggabungan. coba lagi.

journal.window.entities.copy.trust.merge.action = pratinjau penggabungan

journal.window.entities.copy.trust.merge.confirm = gabungkan { $slot1 } ke { $slot2 }? penggabungan tidak dapat diurungkan.

journal.window.entities.copy.trust.merge.confirm.action = konfirmasi penggabungan

journal.window.entities.copy.trust.merge.done = digabungkan.

journal.window.entities.copy.trust.merge.label = gabungkan ke

journal.window.entities.copy.trust.preview.counts = sampel suara ditambahkan: { $slot1 } · sampel setelah penggabungan: { $slot2 } · catatan di bawah nama yang digabungkan: { $slot3 } · label pembicara diubah: { $slot4 } · item aktivitas diubah: { $slot5 }

journal.window.entities.copy.trust.preview.summary = alias ditambahkan: { $slot1 } · email ditambahkan: { $slot2 }

journal.window.entities.copy.trust.restore.action = pulihkan versi ini

journal.window.entities.copy.trust.restore.confirm = pulihkan identitas dari versi ini? identitas saat ini akan tetap ada dalam riwayat.

journal.window.entities.copy.trust.suggestion.summary = { $slot1 } → { $slot2 } · { $slot3 }

journal.window.entities.copy.trust.suggestions.empty = tidak ada saran penggabungan terbuka yang melibatkan entitas ini.

journal.window.entities.copy.trust.suggestions.heading = saran penggabungan terbuka

journal.window.entities.copy.voice.changed = sampel itu sudah berubah. segarkan daftar sebelum menghapusnya.

journal.window.entities.copy.voice.empty = tidak ada sampel suara yang disimpan untuk orang ini.

journal.window.entities.copy.voice.error = sampel suara tersebut tidak dapat dibaca atau diubah. coba lagi.

journal.window.entities.copy.voice.heading = sampel suara

journal.window.entities.copy.voice.loading = memuat sampel suara…

journal.window.entities.copy.voice.more = tampilkan lebih banyak

journal.window.entities.copy.voice.open = buka rekaman

journal.window.entities.copy.voice.owner.notice = suara Anda dikelola di halaman pembicara, terpisah dari sampel suara orang lain.

journal.window.entities.copy.voice.owner.open.speakers = buka halaman pembicara

journal.window.entities.copy.voice.remove = hapus

journal.window.entities.copy.voice.remove.cancel = pertahankan sampel

journal.window.entities.copy.voice.remove.confirm = hapus sampel

journal.window.entities.copy.voice.remove.last.confirm = hapus sampel terakhir

journal.window.entities.copy.voice.remove.title = hapus sampel suara ini?

journal.window.entities.copy.voice.retry = coba lagi

journal.window.entities.copy.voice.sentence = kalimat { $slot1 }

journal.window.entities.curation.browse.bridge.add = tambahkan petunjuk

journal.window.entities.curation.browse.bridge.empty = belum ada nama di { $facet_name }.

journal.window.entities.curation.browse.bridge.listed = { $quantity ->
       *[other] { $count } dari nama-nama ini adalah petunjuk yang membantu menempatkan momen di { $facet_name }.
    }

journal.window.entities.curation.browse.bridge.review = tinjau petunjuk

journal.window.entities.curation.browse.bridge.shared = belum ada nama dari { $facet_name } yang digunakan sebagai petunjuk.

journal.window.entities.curation.browse.bridge.why = lihat alasannya

journal.window.entities.curation.facets.add.back = tambahkan kembali

journal.window.entities.curation.facets.add.back.tip.none = menambahkan kembali { $entity_name } ke { $facet_name }

journal.window.entities.curation.facets.add.back.tip.notes = { $quantity ->
       *[other] memulihkan { $count } catatan tersimpan dari { $facet_name }
    }

journal.window.entities.curation.facets.add.context = tambahkan konteks

journal.window.entities.curation.facets.add.submit = tambahkan

journal.window.entities.curation.facets.add.trigger = + tambahkan ke faset

journal.window.entities.curation.facets.clue.pill = petunjuk untuk { $facet_name }

journal.window.entities.curation.facets.clues.link = daftar petunjuk

journal.window.entities.curation.facets.context.placeholder = catatan opsional tentang kaitan { $entity_name } dengan faset ini

journal.window.entities.curation.facets.edit.context = edit konteks

journal.window.entities.curation.facets.keep.out = kecualikan

journal.window.entities.curation.facets.kept.out.label = dikecualikan dari:

journal.window.entities.curation.facets.move = pindahkan ke…

journal.window.entities.curation.facets.none.active = saat ini tidak ada di faset mana pun.

journal.window.entities.curation.facets.subtitle = tempat { $entity_name } berada di jurnal Anda. jika faset menggunakan { $entity_name } sebagai salah satu dari 20 petunjuk teratasnya, faset tersebut ditandai di bawah.

journal.window.entities.curation.lifecycle.delete.button = hapus

journal.window.entities.curation.lifecycle.delete.desc = memindahkan { $entity_name } dan catatan tersimpannya ke tong sampah, tempat Anda dapat memulihkannya sampai dihapus permanen. jika { $entity_name } muncul pada hari-hari mendatang, jurnal Anda dapat mendeteksinya lagi. gunakan opsi sembunyikan sebagai gantinya untuk menjauhkannya dari jurnal Anda.

journal.window.entities.curation.lifecycle.delete.hide.instead = sembunyikan saja

journal.window.entities.curation.lifecycle.delete.title = hapus ke tong sampah

journal.window.entities.curation.lifecycle.heading = sembunyikan atau hapus

journal.window.entities.curation.lifecycle.hidden.banner = { $entity_name } tersembunyi. catatan dan deteksinya di fasetnya tetap dikecualikan dari pencarian, petunjuk, dan agen yang terhubung sampai Anda menampilkannya lagi.

journal.window.entities.curation.lifecycle.hide.button = sembunyikan

journal.window.entities.curation.lifecycle.hide.desc = mengeluarkan { $entity_name } dari semua faset dan petunjuk. catatan dan deteksinya di fasetnya tidak lagi muncul di pencarian dan tidak lagi tersedia bagi agen yang terhubung, dan jurnal Anda tidak akan mengembalikannya atau menampilkannya di faset tersebut. Anda dapat menampilkannya lagi kapan saja di bagian tersembunyi.

journal.window.entities.curation.lifecycle.hide.title = sembunyikan dari jurnal Anda

journal.window.entities.curation.lifecycle.unhide.button = tampilkan lagi

journal.window.entities.curation.notes.add.facet.label = di

journal.window.entities.curation.notes.add.placeholder = tulis catatan untuk diingat jurnal Anda tentang { $entity_name }

journal.window.entities.curation.notes.add.submit = simpan catatan

journal.window.entities.curation.notes.add.trigger = + tambahkan catatan

journal.window.entities.curation.notes.edit.cancel = batal

journal.window.entities.curation.notes.edit.helper = pembaruan harian tidak akan menimpa catatan yang Anda edit, dan membaca ulang hari-hari sebelumnya tidak akan mengembalikan kalimat lama.

journal.window.entities.curation.notes.edit.helper.multi = memperbarui catatan ini di { $facets }. pembaruan harian tidak akan menimpa catatan yang Anda edit, dan membaca ulang hari-hari sebelumnya tidak akan mengembalikan kalimat lama.

journal.window.entities.curation.notes.edit.save = simpan

journal.window.entities.curation.notes.edited.tag = diedit

journal.window.entities.curation.notes.error.hide = tidak dapat menyembunyikan catatan. coba lagi.

journal.window.entities.curation.notes.error.move = tidak dapat memindahkan catatan. coba lagi.

journal.window.entities.curation.notes.error.restore = tidak dapat memulihkan catatan. coba lagi.

journal.window.entities.curation.notes.error.save = tidak dapat menyimpan catatan. coba lagi.

journal.window.entities.curation.notes.filter.all = semua ({ $count })

journal.window.entities.curation.notes.hidden.restore = pulihkan

journal.window.entities.curation.notes.hidden.summary = { $quantity ->
       *[other] { $count } catatan tersembunyi
    }

journal.window.entities.curation.notes.hide.toast = catatan disembunyikan dari catatan, pencarian, dan petunjuk.

journal.window.entities.curation.notes.hide.toast.multi = catatan disembunyikan dari { $facets }.

journal.window.entities.curation.notes.hide.undo = urungkan

journal.window.entities.curation.notes.keep.effect = mempertahankan catatan ini di { $keep_facet } dan menyembunyikannya dari { $other_facets }.

journal.window.entities.curation.notes.keep.heading = pertahankan catatan ini di satu faset

journal.window.entities.curation.notes.keep.submit = pertahankan di { $keep_facet }

journal.window.entities.curation.notes.keep.toast = dipertahankan di { $keep_facet }; disembunyikan dari { $other_facets }.

journal.window.entities.curation.notes.menu.edit = edit

journal.window.entities.curation.notes.menu.hide = sembunyikan catatan

journal.window.entities.curation.notes.menu.keep = pertahankan di satu faset…

journal.window.entities.curation.notes.menu.label = tindakan catatan

journal.window.entities.curation.notes.menu.move = pindahkan ke…

journal.window.entities.curation.notes.move.effect = memindahkan catatan ini ke { $to_facet }. jika { $entity_name } belum ada di { $to_facet }, akan ditambahkan ke sana juga.

journal.window.entities.curation.notes.move.heading = pindahkan catatan ini ke

journal.window.entities.delete.all.items.gone = { $removed_quantity ->
       *[other] sudah tidak tercantum di sini.
    }

journal.window.entities.delete.couldn.t.erase.that = tidak dapat menghapus permanen entitas itu

journal.window.entities.delete.couldn.t.recover.that = tidak dapat memulihkan entitas itu

journal.window.entities.delete.detail.action.help = { $action_start }hapus{ $action_end } { $description_start }memindahkannya ke tong sampah, tempat Anda dapat memulihkannya sampai dihapus permanen.{ $description_end }

journal.window.entities.delete.erased.from.your.journal = { $total_quantity ->
       *[other] { $total } entitas dihapus permanen dari jurnal Anda
    }

journal.window.entities.delete.erased.of = { $processed_quantity ->
       *[other] { $processed } dari { $total_quantity ->
       *[other] { $total }
    } dihapus permanen
    }

journal.window.entities.delete.erases.when = { $when ->
        [today] dihapus permanen hari ini kecuali Anda memulihkannya.
        [tomorrow] dihapus permanen besok kecuali Anda memulihkannya.
       *[date] dihapus permanen pada { $erase_day } kecuali Anda memulihkannya.
    }

journal.window.entities.delete.facet.many.its.place.and.notes.in = { $facets_quantity ->
       *[other] posisinya dan catatannya di { $facets } faset
    }

journal.window.entities.delete.gone.more.many.more.are.no.longer.listed = { $gone_quantity ->
       *[other] { $gone } lainnya sudah tidak tercantum.
    }

journal.window.entities.delete.items.find.after.failed.erase = { $remaining_quantity ->
       *[other] cari di bawah atau di tong sampah.
    }

journal.window.entities.delete.many.delete.entities = { $total_quantity ->
       *[other] hapus { $total } entitas?
    }

journal.window.entities.delete.many.erase.entities.now = { $total_quantity ->
       *[other] hapus permanen { $total } entitas sekarang?
    }

journal.window.entities.delete.marked.many.couldn.t.be.moved.and = { $remaining_quantity ->
       *[other] { $remaining } tidak dapat dipindahkan dan ditandai di bawah.
    }

journal.window.entities.delete.more.and.more = { $more_quantity ->
       *[other] dan { $more } lainnya
    }

journal.window.entities.delete.moved.of.to.the = { $processed_quantity ->
       *[other] { $processed } dari { $total_quantity ->
       *[other] { $total }
    } dipindahkan ke tong sampah
    }

journal.window.entities.delete.moved.to.the.trash = { $total_quantity ->
       *[other] { $total } entitas dipindahkan ke tong sampah
    }

journal.window.entities.delete.none.still.many.are.still.in.your.journal = { $remaining_quantity ->
       *[other] { $remaining } masih ada di jurnal Anda, ditandai di bawah.
    }

journal.window.entities.delete.noun.erased.from.your.journal = entitas dihapus permanen dari jurnal Anda

journal.window.entities.delete.other.items.gone = { $other_quantity ->
       *[other] yang lainnya sudah tidak tercantum di sini.
    }

journal.window.entities.delete.partial.items.not.erased = { $remaining_quantity ->
       *[other] yang lainnya tidak dihapus permanen. cari di bawah atau di tong sampah.
    }

journal.window.entities.delete.partial.items.not.recovered = { $remaining_quantity ->
       *[other] yang lainnya masih ada di tong sampah. Anda dapat mencoba lagi dari sana.
    }

journal.window.entities.delete.pick.label.select.name = pilih { $entity_name }

journal.window.entities.delete.recovered.count = { $total_quantity ->
       *[other] { $total } entitas dipulihkan
    }

journal.window.entities.delete.recovered.of = { $processed_quantity ->
       *[other] { $processed } dari { $total_quantity ->
       *[other] { $total }
    } dipulihkan
    }

journal.window.entities.delete.recovered.one = entitas dipulihkan

journal.window.entities.delete.selected.selected = { $selected_quantity ->
       *[other] { $selected } dipilih
    }

journal.window.entities.delete.still.many.couldn.t.be.moved.and = { $remaining_quantity ->
       *[other] { $remaining } tidak dapat dipindahkan dan masih ada di jurnal Anda, ditandai di bawah.
    }

journal.window.entities.delete.they.erase.when = { $when ->
        [today] dihapus permanen hari ini kecuali Anda memulihkannya.
        [tomorrow] dihapus permanen besok kecuali Anda memulihkannya.
       *[date] dihapus permanen pada { $erase_day } kecuali Anda memulihkannya.
    }

journal.window.entities.detail.aliases.more = { $more_quantity ->
       *[other] dan { $more } lainnya
    }

journal.window.entities.detail.aliases.other.names = juga dikenal sebagai: { $aliases }

journal.window.entities.detail.aliases.show.fewer = tampilkan lebih sedikit

journal.window.entities.detail.facets.count = { $facets_quantity ->
       *[other] { $facets } faset
    }

journal.window.entities.detail.hero.clue.badge = petunjuk faset

journal.window.entities.detail.hero.clue.title = nama ini membantu mengelompokkan momen ke { $facet }.

journal.window.entities.detail.hero.duplicate.review = tinjau penggabungan

journal.window.entities.detail.hero.duplicate.title = kemungkinan duplikat: { $other_name }

journal.window.entities.detail.hero.hidden.body = catatan dan deteksinya di fasetnya tetap dikecualikan dari pencarian, dan agen yang terhubung tidak dapat mengaksesnya. menampilkannya lagi akan mengembalikannya.

journal.window.entities.detail.hero.hidden.title = { $entity_name } tersembunyi

journal.window.entities.detail.hero.id.body = belum ada catatan. sembunyikan, atau

journal.window.entities.detail.hero.id.title = nama ini tampak seperti ID

journal.window.entities.detail.id.description = nama ini tampak seperti ID.

journal.window.entities.detail.last.mentioned.date = terakhir disebutkan: { $day }

journal.window.entities.detail.last.mentioned.full.day = terakhir disebutkan: { $day }

journal.window.entities.detail.last.message.date = pesan terakhir: { $day }

journal.window.entities.detail.last.spoke.or.met.date = terakhir berbicara atau bertemu: { $day }

journal.window.entities.detail.loading.named = memuat { $entity_name }…

journal.window.entities.detail.moments.hidden.notice = catatan disembunyikan selama { $entity_name } tersembunyi. tampilkan lagi di atas untuk mengembalikannya.

journal.window.entities.detail.tab.manage = kelola

journal.window.entities.detail.tab.voice = suara

journal.window.entities.detail.tabs.label = bagian entitas

journal.window.entities.detected.hidden.heading = tersembunyi di { $facet_name }

journal.window.entities.detected.hidden.in.facet = { $hidden_quantity ->
       *[other] { $hidden } nama tersembunyi di { $facet_name }
    }

journal.window.entities.detected.hidden.last.detected = terakhir terdeteksi { $day }

journal.window.entities.detected.hidden.reappeared = { $entity_name } masih cocok dengan { $matched_name }, entitas tersembunyi.

journal.window.entities.detected.hidden.reappeared.open = buka { $matched_name }

journal.window.entities.detected.hide.action = sembunyikan { $entity_name } di { $facet_name }

journal.window.entities.detected.hide.done = { $entity_name } disembunyikan di { $facet_name }.

journal.window.entities.detected.hide.failed = tidak dapat menyembunyikan { $entity_name }. tidak ada yang berubah.

journal.window.entities.detected.page.range = { $total_quantity ->
       *[other] menampilkan { $first }–{ $last } dari { $total } entitas terdeteksi
    }

journal.window.entities.detected.unhide.failed = tidak dapat menampilkan lagi { $entity_name }. tidak ada yang berubah.

journal.window.entities.edit.type.leave.person.warning = mengganti jenis orang dengan jenis lain menonaktifkan pencocokan pembicara otomatis dan pencocokan wajah untuk foto profil pada entri ini. sampel yang tersimpan tetap ada di jurnal Anda jika Anda beralih kembali.

journal.window.entities.entity.delete.copy.again.if.your.journal.finds.it.again = jika jurnal Anda menemukannya lagi nanti, entitas itu ditambahkan sebagai entitas baru.

journal.window.entities.entity.delete.copy.again.many.any.of.them.your.journal.finds = mana pun di antaranya yang ditemukan lagi oleh jurnal Anda nanti ditambahkan sebagai entitas baru.

journal.window.entities.entity.delete.copy.back.back = kembali

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.it.right = ada proses lain yang sedang mengubahnya saat ini. coba lagi sebentar lagi.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right = ada proses lain yang sedang mengubah ini saat ini, sehingga tidak dipindahkan. coba lagi sebentar lagi.

journal.window.entities.entity.delete.copy.busy.something.else.is.changing.this.right.variant2 = ada proses lain yang sedang mengubah ini saat ini, sehingga tidak dihapus permanen. coba lagi sebentar lagi.

journal.window.entities.entity.delete.copy.button.delete = hapus

journal.window.entities.entity.delete.copy.cancel.cancel = batal

journal.window.entities.entity.delete.copy.delete.delete = hapus

journal.window.entities.entity.delete.copy.details.its.details.and.version.history = detail dan riwayat versinya

journal.window.entities.entity.delete.copy.done.done = selesai

journal.window.entities.entity.delete.copy.erase.now.erase.now = hapus permanen sekarang

journal.window.entities.entity.delete.copy.facet.one.its.place.and.notes.in.facet = posisinya dan catatannya di 1 faset

journal.window.entities.entity.delete.copy.facet.unknown.its.place.and.notes.in.each = posisinya dan catatannya di setiap faset tempat entitas itu berada

journal.window.entities.entity.delete.copy.gone.it.s.no.longer.in.your = sudah tidak ada lagi di jurnal Anda.

journal.window.entities.entity.delete.copy.last.facet.your.journal.needs.at.least.one = jurnal Anda memerlukan setidaknya satu faset yang tidak dijeda.

journal.window.entities.entity.delete.copy.lead.this.erases.the.entity.s.own = ini menghapus permanen hal-hal berikut milik entitas ini:

journal.window.entities.entity.delete.copy.lead.this.moves.the.entity.s.own = ini memindahkan hal-hal berikut milik entitas ini:

journal.window.entities.entity.delete.copy.move.to.trash.move.to.trash = pindahkan ke tong sampah

journal.window.entities.entity.delete.copy.open.trash.open.trash = buka tong sampah

journal.window.entities.entity.delete.copy.other.this.wasn.t.erased.try.again = ini tidak dihapus permanen. coba lagi.

journal.window.entities.entity.delete.copy.other.this.wasn.t.moved.try.again = ini tidak dipindahkan. coba lagi.

journal.window.entities.entity.delete.copy.own.many.this.erases.each.one.s.own = ini menghapus permanen detail, riwayat versi, posisi dan catatan masing-masing di setiap faset, serta apa pun yang disimpan jurnal Anda tentang suaranya, jika ada.

journal.window.entities.entity.delete.copy.own.many.this.moves.each.one.s.own = ini memindahkan detail, riwayat versi, posisi dan catatan masing-masing di setiap faset, serta apa pun yang disimpan jurnal Anda tentang suaranya, jika ada.

journal.window.entities.entity.delete.copy.principal.this.is.you.so.it.can = ini Anda, sehingga tidak dapat dihapus.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and = entitas ini keluar dari jurnal Anda sekarang dan tidak dapat dipulihkan.

journal.window.entities.entity.delete.copy.reach.it.leaves.your.journal.now.and.variant2 = entitas ini keluar dari jurnal Anda sekarang dan menunggu di tong sampah, lalu dihapus permanen. Anda dapat memulihkannya sampai saat itu.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and = entitas-entitas ini keluar dari jurnal Anda sekarang dan tidak dapat dipulihkan.

journal.window.entities.entity.delete.copy.reach.many.they.leave.your.journal.now.and.variant2 = entitas-entitas ini keluar dari jurnal Anda sekarang dan menunggu di tong sampah, lalu dihapus permanen. Anda dapat memulihkan masing-masing sampai saat itu.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its = jurnal Anda tidak dapat memperbarui daftar entitasnya. tidak ada yang dipindahkan.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant2 = jurnal Anda tidak dapat memperbarui daftar entitasnya. tidak ada yang dihapus permanen.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant3 = jurnal Anda tidak dapat memperbarui daftar entitasnya, sehingga ini tidak dipindahkan.

journal.window.entities.entity.delete.copy.record.damaged.your.journal.couldn.t.update.its.variant4 = jurnal Anda tidak dapat memperbarui daftar entitasnya, sehingga ini tidak dihapus permanen.

journal.window.entities.entity.delete.copy.recover.recover = pulihkan

journal.window.entities.entity.delete.copy.select.all.page.select.all.on.this.page = pilih semua di halaman ini

journal.window.entities.entity.delete.copy.select.all.select.all = pilih semua

journal.window.entities.entity.delete.copy.select.select = pilih

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in = transkrip, ringkasan, dan aktivitas di tempat lain di jurnal Anda tidak dihapus permanen dan mungkin masih menyebutnya.

journal.window.entities.entity.delete.copy.stays.many.transcripts.summaries.and.activities.elsewhere.in.variant2 = transkrip, ringkasan, dan aktivitas di tempat lain di jurnal Anda tetap di tempatnya dan mungkin masih menyebutnya.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in = transkrip, ringkasan, dan aktivitas di tempat lain di jurnal Anda tidak dihapus permanen dan mungkin masih menyebutnya.

journal.window.entities.entity.delete.copy.stays.transcripts.summaries.and.activities.elsewhere.in.variant2 = transkrip, ringkasan, dan aktivitas di tempat lain di jurnal Anda tetap di tempatnya dan mungkin masih menyebutnya.

journal.window.entities.entity.delete.copy.voice.unknown.what.your.journal.keeps.about.its = yang disimpan jurnal Anda tentang suaranya, jika ada

journal.window.entities.entity.delete.copy.voice.what.your.journal.keeps.about.its = yang disimpan jurnal Anda tentang suaranya

journal.window.entities.examples.first.and.second = mis. { $first_name } dan { $second_name }

journal.window.entities.examples.names = mis. { $names }

journal.window.entities.faces.chosen.alt = foto profil { $entity_name }

journal.window.entities.faces.confirmed.lede = Anda memilih foto profil ini untuk { $entity_name }.

journal.window.entities.faces.dismissed.lede = Anda memilih untuk tidak memakai foto profil untuk { $entity_name }. jika wajah lain yang mungkin merupakan { $entity_name } muncul, wajah tersebut dapat ditampilkan di sini.

journal.window.entities.faces.done.chosen = foto profil untuk { $entity_name } disimpan.

journal.window.entities.faces.done.dismissed = tidak ada foto profil untuk { $entity_name }.

journal.window.entities.faces.done.rejected = baik, itu bukan { $entity_name }.

journal.window.entities.faces.face.alt = wajah dari rapat ({ $day }) yang mungkin adalah { $entity_name }

journal.window.entities.faces.facet.hint = pilih foto profil untuk { $entity_name }

journal.window.entities.faces.from.day = dari rapat ({ $day })

journal.window.entities.faces.from.photo.day = dari foto ({ $day })

journal.window.entities.faces.meeting.alt.photos = foto profil dari rapat ({ $day }) yang mungkin adalah { $entity_name }

journal.window.entities.faces.not.them = bukan { $entity_name }

journal.window.entities.faces.photo.alt = foto profil dari foto ({ $day }) yang mungkin adalah { $entity_name }

journal.window.entities.faces.possible.lede = wajah-wajah dari rapat Anda ini mungkin adalah { $entity_name }. tidak ada yang digunakan sampai Anda memilih salah satunya.

journal.window.entities.faces.possible.lede.photos = foto-foto profil dari rapat atau foto Anda ini mungkin adalah { $entity_name }. tidak ada yang digunakan sampai Anda memilih salah satunya.

journal.window.entities.faces.possible.title = pilih foto profil untuk { $entity_name }

journal.window.entities.faces.self.chosen.alt = foto profil Anda

journal.window.entities.faces.self.confirmed.lede = Anda memilih ini sebagai foto profil Anda.

journal.window.entities.faces.self.dismissed.lede = Anda memilih untuk tidak memakai foto profil untuk diri Anda sendiri. jika foto profil lain yang mungkin adalah Anda muncul, foto tersebut dapat ditampilkan di sini.

journal.window.entities.faces.self.done.chosen = foto profil Anda disimpan.

journal.window.entities.faces.self.done.dismissed = tidak ada foto profil yang disimpan untuk Anda.

journal.window.entities.faces.self.done.rejected = baik, itu bukan Anda.

journal.window.entities.faces.self.facet.hint = pilih foto profil Anda

journal.window.entities.faces.self.meeting.alt = foto profil dari rapat ({ $day }) yang mungkin adalah Anda

journal.window.entities.faces.self.not.them = bukan saya

journal.window.entities.faces.self.photo.alt = foto profil dari foto ({ $day }) yang mungkin adalah Anda

journal.window.entities.faces.self.possible.lede = foto-foto profil dari rapat Anda ini mungkin adalah Anda. tidak ada yang digunakan sampai Anda memilih salah satunya.

journal.window.entities.faces.self.possible.lede.photos = foto-foto profil dari rapat atau foto Anda ini mungkin adalah Anda. tidak ada yang digunakan sampai Anda memilih salah satunya.

journal.window.entities.faces.self.possible.lede.photos.only = foto-foto profil dari foto Anda ini mungkin adalah Anda. tidak ada yang digunakan sampai Anda memilih salah satunya.

journal.window.entities.faces.self.possible.title = pilih foto profil Anda

journal.window.entities.faces.self.source.anchored = di samping nama Anda

journal.window.entities.faces.self.source.box = di petak video Anda

journal.window.entities.faces.self.suggested.title = apakah ini Anda?

journal.window.entities.faces.suggested.title = apakah ini { $entity_name }?

journal.window.entities.faces.unconfirmed.alt = wajah dari rapat yang mungkin adalah { $entity_name }, belum dikonfirmasi

journal.window.entities.faces.unconfirmed.alt.photos = foto profil dari rapat atau foto yang mungkin adalah { $entity_name }, belum dikonfirmasi

journal.window.entities.facet.detach.confirm = lepaskan kaitan { $entity_name } dari { $facet_name }? entitas ini tetap ada di jurnal Anda dan dapat dikaitkan kembali kapan saja.

journal.window.entities.facet.detach.confirm.many = { $total_quantity ->
       *[other] lepaskan kaitan { $total } entitas dari { $facet_name }? entitas tersebut tetap ada di jurnal Anda dan dapat dikaitkan kembali kapan saja.
    }

journal.window.entities.facet.detach.done = kaitan dilepaskan dari { $facet_name }. { $entity_name } masih ada di jurnal Anda.

journal.window.entities.facet.detach.set.done = { $total_quantity ->
       *[other] kaitan { $total } entitas dilepaskan dari { $facet_name }. entitas tersebut masih ada di jurnal Anda.
    }

journal.window.entities.facet.detach.set.none = tidak dapat melepaskan kaitan apa pun dari { $facet_name }.

journal.window.entities.facet.detach.set.part = { $total_quantity ->
       *[other] kaitan { $done } dari { $total } entitas dilepaskan dari { $facet_name }.
    }

journal.window.entities.facet.detach.set.still = { $remaining_quantity ->
       *[other] { $remaining } tidak dapat dilepaskan kaitannya dan masih terpilih agar Anda dapat mencobanya lagi.
    }

journal.window.entities.facet.empty.heading = belum ada apa-apa di { $facet_name }.

journal.window.entities.facet.membership.list = di { $leading_facets } dan { $final_facet }

journal.window.entities.facet.membership.single = di { $facet_name }

journal.window.entities.field.label.alternative.names.akas = nama alternatif (alias)

journal.window.entities.field.label.description = deskripsi

journal.window.entities.field.label.name = nama

journal.window.entities.field.label.type = jenis

journal.window.entities.field.placeholder.alias1.alias2.alias3 = alias1, alias2, alias3

journal.window.entities.field.placeholder.e.g.lead.engineer.on.the = mis., insinyur utama proyek, kontak utama penjualan…

journal.window.entities.field.placeholder.enter.description = masukkan deskripsi…

journal.window.entities.field.placeholder.search.entities = cari entitas…

journal.window.entities.field.placeholder.type.a.name.to.find.it = ketik nama untuk menemukannya

journal.window.entities.folder.all = semua

journal.window.entities.folder.companies = perusahaan

journal.window.entities.folder.duplicates = kemungkinan duplikat

journal.window.entities.folder.hidden = tersembunyi

journal.window.entities.folder.other = lainnya

journal.window.entities.folder.people = orang

journal.window.entities.folder.projects = proyek

journal.window.entities.folder.tools = alat

journal.window.entities.heading.couldn.t.load.entities = Tidak dapat memuat entitas

journal.window.entities.heading.that.search.couldn.t.be.run = pencarian itu tidak dapat dijalankan

journal.window.entities.heading.this.entity.couldn.t.be.loaded = entitas ini tidak dapat dimuat

journal.window.entities.hide.already.absent.count = { $existing_quantity ->
       *[other] { $existing } sudah tersembunyi atau sudah tidak ada.
    }

journal.window.entities.hide.detail.action.help = { $action_start }sembunyikan{ $action_end } { $description_start }memindahkannya ke bagian tersembunyi, tempat Anda dapat menampilkannya lagi. catatan dan deteksi entitas itu di fasetnya tidak lagi muncul di pencarian, dan agen yang terhubung tidak dapat mengaksesnya.{ $description_end }

journal.window.entities.hide.done.count = { $hidden_quantity ->
       *[other] { $hidden } entitas disembunyikan.
    }

journal.window.entities.hide.partial = { $remaining_quantity ->
       *[other] { $hidden_quantity ->
       *[other] { $hidden }
    } dari { $total_quantity ->
       *[other] { $total }
    } disembunyikan. sisanya tidak disembunyikan.
    }

journal.window.entities.hide.paused.records = { $records_quantity ->
       *[other] penyembunyian dijeda: { $records } item di jurnal Anda tidak dapat dibaca ({ $paths }).
    }

journal.window.entities.hide.progress = { $done_quantity ->
       *[other] menyembunyikan… { $done } dari { $total_quantity ->
       *[other] { $total }
    }
    }

journal.window.entities.hide.record.error = tidak dapat menyembunyikannya: ada item di jurnal Anda yang tidak dapat dibaca ({ $record_detail }).

journal.window.entities.hide.selection.count = { $selected_quantity ->
       *[other] sembunyikan { $selected }
    }

journal.window.entities.hide.selection.progress = { $done_quantity ->
       *[other] menyembunyikan… { $done } dari { $total_quantity ->
       *[other] { $total }
    }
    }

journal.window.entities.hide.undo.done = { $restored_quantity ->
       *[other] { $restored } entitas dikembalikan.
    }

journal.window.entities.hide.undo.help = { $hidden_quantity ->
       *[other] memilih urungkan akan mengembalikannya, termasuk fasetnya. entitas ini juga ada di bagian tersembunyi kapan pun Anda menginginkannya.
    }

journal.window.entities.hide.undo.partial = { $failed_quantity ->
       *[other] { $restored_quantity ->
       *[other] { $restored }
    } dari { $total_quantity ->
       *[other] { $total }
    } dikembalikan. { $failed } tidak dapat dikembalikan; masih ada di bagian tersembunyi.
    }

journal.window.entities.hide.undo.progress = { $restored_quantity ->
       *[other] mengembalikan… { $restored } dari { $total_quantity ->
       *[other] { $total }
    }
    }

journal.window.entities.hide.undo.records.missing.one.entity = { $records_quantity ->
       *[other] entitas ini mungkin sudah kembali tanpa semua fasetnya: { $records } item di jurnal Anda tidak dapat dibaca ({ $paths }).
    }

journal.window.entities.hide.undo.records.missing.several.entities = { $records_quantity ->
       *[other] sebagian mungkin sudah kembali tanpa semua fasetnya: { $records } item di jurnal Anda tidak dapat dibaca ({ $paths }).
    }

journal.window.entities.hide.undo.stopped = { $restored_quantity ->
       *[other] proses urungkan berhenti setelah mengembalikan { $restored } dari { $total_quantity ->
       *[other] { $total }
    }. sisanya masih ada di bagian tersembunyi.
    }

journal.window.entities.link.label.back.to.entities = ← kembali ke entitas

journal.window.entities.link.label.edit = edit

journal.window.entities.link.label.in.all.facets = di semua faset →

journal.window.entities.linkedin.connected = terhubung di LinkedIn pada { $day }

journal.window.entities.linkedin.failed = tidak dapat diubah. coba lagi.

journal.window.entities.linkedin.heading = dari impor LinkedIn Anda

journal.window.entities.linkedin.listed.both = LinkedIn mencantumkan { $title } di { $company } per { $day }

journal.window.entities.linkedin.listed.one = LinkedIn mencantumkan { $value } per { $day }

journal.window.entities.linkedin.not.them = bukan orangnya

journal.window.entities.linkedin.open = buka hari saat Anda terhubung

journal.window.entities.linkedin.removed = Anda menyatakan bahwa koneksi LinkedIn dengan nama ini adalah orang lain.

journal.window.entities.linkedin.undo = urungkan

journal.window.entities.list.heading.facet = entitas di { $facet_name }

journal.window.entities.list.last.mentioned.short.day = terakhir disebutkan { $day }

journal.window.entities.list.page.range = { $first }–{ $last } dari { $total }

journal.window.entities.list.results.count = { $matched_quantity ->
       *[other] { $matched } dari { $total_quantity ->
       *[other] { $total }
    } entitas
    }

journal.window.entities.list.select.all.count = { $total_quantity ->
       *[other] pilih semua { $total }
    }

journal.window.entities.list.select.page.count = { $total_quantity ->
       *[other] pilih { $total } di halaman ini
    }

journal.window.entities.list.selected.count = { $selected_quantity ->
       *[other] { $selected } dari { $total_quantity ->
       *[other] { $total }
    } dipilih
    }

journal.window.entities.list.sort.name = berdasarkan nama

journal.window.entities.list.sort.recent = terbaru

journal.window.entities.list.sort.type = berdasarkan jenis

journal.window.entities.merge.confirm.none = gabungkan

journal.window.entities.merge.confirm.selection = { $selected_quantity ->
       *[other] gabungkan { $selected }
    }

journal.window.entities.merge.evidence.meeting.photos = foto rapat menunjukkan bahwa keduanya mungkin orang yang sama.

journal.window.entities.merge.evidence.name.variant = kedua nama mirip

journal.window.entities.merge.evidence.same.email = keduanya memiliki alamat email yang sama

journal.window.entities.merge.evidence.shared.alias = keduanya dikenal dengan nama yang sama

journal.window.entities.merge.keep.done = { $total_quantity ->
       *[other] { $total } pasangan dibiarkan terpisah.
    }

journal.window.entities.merge.keep.none = biarkan terpisah

journal.window.entities.merge.keep.partial = { $failed_quantity ->
       *[other] { $processed_quantity ->
       *[other] { $processed }
    } dari { $total_quantity ->
       *[other] { $total }
    } pasangan dibiarkan terpisah. { $failed } masih tercantum.
    }

journal.window.entities.merge.keep.progress = { $total_quantity ->
       *[other] membiarkan { $total } pasangan tetap terpisah…
    }

journal.window.entities.merge.keep.selection = { $selected_quantity ->
       *[other] biarkan { $selected } terpisah
    }

journal.window.entities.merge.merge.done = { $total_quantity ->
       *[other] { $total } pasangan digabungkan.
    }

journal.window.entities.merge.merge.partial = { $failed_quantity ->
       *[other] { $processed_quantity ->
       *[other] { $processed }
    } dari { $total_quantity ->
       *[other] { $total }
    } pasangan digabungkan. { $failed } tidak dapat digabungkan.
    }

journal.window.entities.merge.pair.confirm.aria = { $pairs_quantity ->
       *[other] gabungkan { $pairs } pasangan?
    }

journal.window.entities.merge.pair.confirm.heading = { $pairs_quantity ->
       *[other] gabungkan { $pairs } pasangan?
    }

journal.window.entities.merge.preview.direction = { $source_name } digabungkan ke { $target_name }

journal.window.entities.merge.preview.direction.keep.aka = { $source_name } digabungkan ke { $target_name } · mempertahankan "{ $source_name }" sebagai nama lain

journal.window.entities.merge.preview.failed = tidak dapat memuat pratinjau penggabungan. tidak ada yang diubah.

journal.window.entities.merge.progress = { $done_quantity ->
       *[other] menggabungkan… { $done } dari { $total_quantity ->
       *[other] { $total }
    }
    }

journal.window.entities.merge.progress.initial = { $total_quantity ->
       *[other] menggabungkan… 0 dari { $total }
    }

journal.window.entities.merge.suggestion.facets = di { $facets }

journal.window.entities.merge.unmerged.pair.count = { $pairs_quantity ->
       *[other] { $pairs } pasangan lainnya keluar dari daftar tanpa digabungkan: masing-masing mencakup entitas yang sudah digabungkan di atas.
    }

journal.window.entities.message.it.may.already.be.back.in = mungkin sudah kembali di jurnal Anda. muat ulang untuk memeriksa.

journal.window.entities.message.it.may.already.be.erased.reload = mungkin sudah dihapus permanen. muat ulang untuk memeriksa.

journal.window.entities.message.it.may.already.be.in.the = mungkin sudah ada di tong sampah. muat ulang untuk memeriksa.

journal.window.entities.message.it.s.back.in.your.journal = sudah kembali di jurnal Anda.

journal.window.entities.message.it.s.in.the.trash.you = ada di tong sampah. Anda dapat mencoba lagi dari sana.

journal.window.entities.message.it.s.still.in.the.trash = masih ada di tong sampah. Anda dapat mencoba lagi dari sana.

journal.window.entities.message.it.s.still.in.your.journal = masih ada di jurnal Anda.

journal.window.entities.message.they.may.already.be.back.in = mungkin sudah kembali di jurnal Anda. muat ulang untuk memeriksa.

journal.window.entities.message.they.may.already.be.erased.reload = mungkin sudah dihapus permanen. muat ulang untuk memeriksa.

journal.window.entities.message.they.may.already.be.in.the = mungkin sudah ada di tong sampah. muat ulang untuk memeriksa.

journal.window.entities.message.they.re.back.in.your.journal = sudah kembali di jurnal Anda.

journal.window.entities.message.they.re.still.in.the.trash = masih ada di tong sampah. Anda dapat mencoba lagi dari sana.

journal.window.entities.notes.count = { $notes_quantity ->
       *[other] { $notes } catatan
    }

journal.window.entities.notes.none = tidak ada catatan

journal.window.entities.observation.coverage = { $observations_quantity ->
       *[other] { $observations } catatan dalam { $days_quantity ->
       *[other] { $days }
    } hari
    }

journal.window.entities.observation.disclosure = { $visible_quantity ->
       *[other] menampilkan { $visible } terbaru dari { $total_quantity ->
       *[other] { $total }
    } catatan
    }

journal.window.entities.observation.grid.count = { $quantity ->
       *[other] { $count } catatan
    }

journal.window.entities.observation.latest.day = hari terbaru: { $day }

journal.window.entities.observation.none.with.entity = belum ada apa pun yang terkait dengan { $entity_name }.

journal.window.entities.observation.none.with.entity.shared = belum ada catatan tentang { $entity_name } di sini. keterkaitan di atas berasal dari acara bersama.

journal.window.entities.observation.range = { $start_day } – { $end_day }

journal.window.entities.observation.show.all = { $observations_quantity ->
       *[other] tampilkan semua { $observations } catatan
    }

journal.window.entities.response.alias.conflict = Alias '{ $alias }' bentrok dengan entitas '{ $conflicting_name }'.

journal.window.entities.response.alias.conflict.rename = Alias '{ $alias }' bentrok dengan entitas '{ $conflicting_name }'

journal.window.entities.response.ambiguity.dismiss.status = tidak dapat mengabaikan ambiguitas dengan status { $ambiguity_status }

journal.window.entities.response.ambiguity.file.corrupt = file ambiguitas { $file_path } berisi baris yang rusak

journal.window.entities.response.candidate.facet.already.exists = Faset '{ $facet }' sudah ada

journal.window.entities.response.candidate.facet.candidate.accept.failed = penerimaan kandidat gagal

journal.window.entities.response.candidate.facet.candidate.dismiss.failed = pengabaian kandidat gagal

journal.window.entities.response.candidate.facet.candidate.read.failed = pembacaan kandidat gagal

journal.window.entities.response.candidate.facet.facet.creation.failed = pembuatan faset gagal

journal.window.entities.response.candidate.facet.facet.lookup.failed = pencarian faset gagal

journal.window.entities.response.candidate.facet.slug.invalid = Nama faset '{ $facet }' tidak valid: harus huruf kecil, diawali huruf, dan hanya berisi huruf, angka, tanda hubung, atau garis bawah

journal.window.entities.response.candidate.not.found = kandidat tidak ditemukan

journal.window.entities.response.candidate.record.missing = penggabungan kandidat tidak memiliki item aktif yang cocok

journal.window.entities.response.candidate.status.accept = tidak dapat menerima kandidat dengan status{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.dismiss = tidak dapat mengabaikan kandidat dengan status{ $slot1 }{ $status }

journal.window.entities.response.candidate.status.preview = tidak dapat mempratinjau kandidat dengan status{ $slot1 }{ $status }

journal.window.entities.response.delete.refusal.ambiguities.unreadable = item ambiguitas jurnal Anda tidak dapat dibaca

journal.window.entities.response.delete.refusal.bad.request = penghapusan itu tidak dapat dibaca

journal.window.entities.response.delete.refusal.busy = jurnal Anda sedang sibuk; coba lagi sebentar lagi

journal.window.entities.response.delete.refusal.failed = jurnal Anda tidak dapat memindahkannya ke tong sampah

journal.window.entities.response.delete.refusal.gone = entitas itu tidak ada di jurnal Anda

journal.window.entities.response.delete.refusal.link.unreadable = kaitan faset tidak dapat dibaca

journal.window.entities.response.delete.refusal.principal = Anda tidak dapat menghapus diri Anda sendiri

journal.window.entities.response.delete.refusal.record.damaged = daftar entitas terhapus di jurnal Anda tidak dapat diperbarui

journal.window.entities.response.detail.access.denied = akses ditolak

journal.window.entities.response.detail.after.id.and.offset.cannot.be.used.together = { $slot1 } dan offset tidak dapat digunakan bersama

journal.window.entities.response.detail.after.id.must.be.a.non.negative.integer = { $slot1 } harus berupa bilangan bulat nonnegatif

journal.window.entities.response.detail.aka.is.required = aka wajib diisi

journal.window.entities.response.detail.ambiguity.dismiss.failed = pengabaian ambiguitas gagal

journal.window.entities.response.detail.ambiguity.id.is.required = { $slot1 } wajib diisi

journal.window.entities.response.detail.ambiguity.not.found = ambiguitas tidak ditemukan

journal.window.entities.response.detail.ambiguity.read.failed = pembacaan ambiguitas gagal

journal.window.entities.response.detail.ambiguity.resolve.failed = penyelesaian ambiguitas gagal

journal.window.entities.response.detail.batch.block.failed = pemblokiran batch gagal

journal.window.entities.response.detail.batch.unblock.failed = pembukaan blokir batch gagal

journal.window.entities.response.detail.body.is.not.valid.json = isi permintaan bukan { $slot1 } yang valid

journal.window.entities.response.detail.body.must.be.a.json.object = isi permintaan harus berupa objek { $slot1 }

journal.window.entities.response.detail.candidate.read.failed = pembacaan kandidat gagal

journal.window.entities.response.detail.content.is.required = konten wajib diisi

journal.window.entities.response.detail.couldn.t.hide.entity = tidak dapat menyembunyikan entitas

journal.window.entities.response.detail.couldn.t.unhide.entity = tidak dapat menampilkan lagi entitas

journal.window.entities.response.detail.day.is.required = tanggal wajib diisi

journal.window.entities.response.detail.description.is.required = deskripsi wajib diisi

journal.window.entities.response.detail.detected.entity.activity.is.unavailable = aktivitas entitas terdeteksi tidak tersedia

journal.window.entities.response.detail.detected.entity.not.found = entitas terdeteksi tidak ditemukan

journal.window.entities.response.detail.detected.entity.save.failed = penyimpanan entitas terdeteksi gagal

journal.window.entities.response.detail.detected.entity.update.failed = pembaruan entitas terdeteksi gagal

journal.window.entities.response.detail.detected.read.failed = pembacaan entitas terdeteksi gagal

journal.window.entities.response.detail.detections.can.t.be.shown.here.which.names.are = deteksi tidak dapat ditampilkan di sini: daftar nama yang disembunyikan tidak dapat dibaca

journal.window.entities.response.detail.entity.alias.update.failed = pembaruan alias entitas gagal

journal.window.entities.response.detail.entity.already.exists = entitas sudah ada

journal.window.entities.response.detail.entity.already.exists.in.destination.facet.use.merge.to = Entitas sudah ada di faset tujuan. Gunakan { $slot1 } untuk menggabungkan.

journal.window.entities.response.detail.entity.busy = entitas sedang sibuk

journal.window.entities.response.detail.entity.create.failed = pembuatan entitas gagal

journal.window.entities.response.detail.entity.data.directory.not.found.in.source.facet = Direktori data entitas tidak ditemukan di faset sumber.

journal.window.entities.response.detail.entity.description.update.failed = pembaruan deskripsi entitas gagal

journal.window.entities.response.detail.entity.detach.failed = pelepasan kaitan entitas gagal

journal.window.entities.response.detail.entity.hidden = entitas tersembunyi

journal.window.entities.response.detail.entity.id.is.required = { $slot1 } wajib diisi

journal.window.entities.response.detail.entity.is.required = entitas wajib diisi

journal.window.entities.response.detail.entity.move.failed = pemindahan entitas gagal

journal.window.entities.response.detail.entity.name.is.invalid = nama entitas tidak valid

journal.window.entities.response.detail.entity.not.found = entitas tidak ditemukan

journal.window.entities.response.detail.entity.not.found.in.facet = Entitas tidak ditemukan di faset

journal.window.entities.response.detail.entity.not.found.variant2 = Entitas tidak ditemukan

journal.window.entities.response.detail.entity.read.failed = pembacaan entitas gagal

journal.window.entities.response.detail.entity.restore.failed = pemulihan entitas gagal

journal.window.entities.response.detail.entity.search.index.is.busy = indeks pencarian entitas sedang sibuk

journal.window.entities.response.detail.entity.search.index.is.stale = indeks pencarian entitas usang

journal.window.entities.response.detail.entity.search.index.is.unavailable = indeks pencarian entitas tidak tersedia

journal.window.entities.response.detail.entity.update.failed = pembaruan entitas gagal

journal.window.entities.response.detail.entity.with.this.name.already.exists.in.facet = Entitas dengan nama ini sudah ada di faset

journal.window.entities.response.detail.evidence.is.required = bukti wajib diisi

journal.window.entities.response.detail.exclude.name.is.required = { $slot1 } wajib diisi

journal.window.entities.response.detail.facet.is.required = faset wajib diisi

journal.window.entities.response.detail.facet.not.found = faset tidak ditemukan

journal.window.entities.response.detail.facet.read.failed = pembacaan faset gagal

journal.window.entities.response.detail.from.facet.is.required = { $slot1 } wajib diisi

journal.window.entities.response.detail.grid.read.failed = pembacaan kisi gagal

journal.window.entities.response.detail.group.resolve.failed = penyelesaian kelompok gagal

journal.window.entities.response.detail.hidden.must.be.include.exclude.or.only = { $slot1 } harus bernilai { $slot2 }, { $slot3 }, atau { $slot4 }

journal.window.entities.response.detail.history.read.failed = pembacaan riwayat gagal

journal.window.entities.response.detail.history.version.was.not.found = versi riwayat tidak ditemukan

journal.window.entities.response.detail.ids.elements.must.be.strings = elemen ids harus berupa string

journal.window.entities.response.detail.ids.is.required = ids wajib diisi

journal.window.entities.response.detail.ids.must.be.an.array = ids harus berupa array

journal.window.entities.response.detail.index.plate.task.failed = tugas indeks gagal

journal.window.entities.response.detail.invalid.detected.entity = entitas terdeteksi tidak valid

journal.window.entities.response.detail.invalid.target.kind = jenis target tidak valid

journal.window.entities.response.detail.journal.read.failed = pembacaan jurnal gagal

journal.window.entities.response.detail.limit.bounded.two.hundred = batas harus antara 0 dan 200

journal.window.entities.response.detail.limit.is.required = batas wajib diisi

journal.window.entities.response.detail.limit.must.be.an.integer = limit harus berupa bilangan bulat

journal.window.entities.response.detail.member.ids.is.required = { $slot1 } wajib diisi

journal.window.entities.response.detail.member.ids.must.contain.only.strings = { $slot1 } hanya boleh berisi string

journal.window.entities.response.detail.member.ids.must.not.be.empty = { $slot1 } tidak boleh kosong

journal.window.entities.response.detail.merge.candidate.accept.failed = penerimaan kandidat penggabungan gagal

journal.window.entities.response.detail.merge.candidate.dismiss.failed = pengabaian kandidat penggabungan gagal

journal.window.entities.response.detail.merge.candidate.record.failed = pencatatan kandidat penggabungan gagal

journal.window.entities.response.detail.merge.commit.failed = commit penggabungan gagal

journal.window.entities.response.detail.merge.preview.failed = pratinjau penggabungan gagal

journal.window.entities.response.detail.missing.name.key = Tidak ada { $slot1 }

journal.window.entities.response.detail.name.is.required = nama wajib diisi

journal.window.entities.response.detail.no.data.provided = Tidak ada data yang diberikan

journal.window.entities.response.detail.observation.content.cannot.be.empty = konten observasi tidak boleh kosong

journal.window.entities.response.detail.observation.entity.lookup.failed = pencarian entitas observasi gagal

journal.window.entities.response.detail.offset.must.be.a.non.negative.integer = offset harus berupa bilangan bulat nonnegatif

journal.window.entities.response.detail.offset.must.not.be.negative = offset tidak boleh negatif

journal.window.entities.response.detail.old.name.and.new.name.are.required = { $slot1 } dan { $slot2 } wajib diisi

journal.window.entities.response.detail.operation.is.required = operasi wajib diisi

journal.window.entities.response.detail.operation.must.be.a.string = operasi harus berupa string

journal.window.entities.response.detail.recorded.entity.choice.is.absent.from.this.facet = pilihan entitas yang tercatat tidak ada di faset ini

journal.window.entities.response.detail.recorded.entity.choice.is.hidden = pilihan entitas yang tercatat tersembunyi

journal.window.entities.response.detail.request.body.could.not.be.read = isi permintaan tidak dapat dibaca

journal.window.entities.response.detail.resolution.task.failed = tugas resolusi gagal

journal.window.entities.response.detail.restore.is.not.available = pemulihan tidak tersedia

journal.window.entities.response.detail.review.item.not.found = item tinjauan tidak ditemukan

journal.window.entities.response.detail.review.read.failed = pembacaan tinjauan gagal

journal.window.entities.response.detail.review.restore.failed = pemulihan tinjauan gagal

journal.window.entities.response.detail.review.sweep.failed = penyisiran tinjauan gagal

journal.window.entities.response.detail.revision.is.required = revisi wajib diisi

journal.window.entities.response.detail.since.must.be.a.yyyymmdd.day = since harus berupa tanggal { $slot1 }

journal.window.entities.response.detail.sort.must.be.activity.or.name = { $slot1 } harus bernilai { $slot2 } atau { $slot3 }

journal.window.entities.response.detail.source.and.target.resolve.to.the.same.entity = sumber dan target merujuk ke entitas yang sama.

journal.window.entities.response.detail.source.is.required = sumber wajib diisi

journal.window.entities.response.detail.source.slug.is.required = { $slot1 } wajib diisi

journal.window.entities.response.detail.status.must.be.open.or.resolved = { $slot1 } harus bernilai { $slot2 } atau { $slot3 }

journal.window.entities.response.detail.suggestions.are.busy.try.again = saran sedang sibuk; coba lagi

journal.window.entities.response.detail.target.is.required = target wajib diisi

journal.window.entities.response.detail.target.slug.is.required = { $slot1 } wajib diisi

journal.window.entities.response.detail.the.name.couldn.t.be.changed.so.nothing.changed = nama tidak dapat diubah, sehingga tidak ada yang berubah

journal.window.entities.response.detail.the.names.hidden.in.this.facet.can.t.be = nama yang tersembunyi di faset ini tidak dapat dibaca, sehingga tidak ada yang berubah

journal.window.entities.response.detail.this.entity.is.hidden.so.its.names.can.t = entitas ini tersembunyi, sehingga namanya tidak dapat berubah sampai entitas ini ditampilkan lagi

journal.window.entities.response.detail.this.entity.is.hidden.unhide.it.in.the.entities = Entitas ini tersembunyi. Tampilkan lagi di tampilan entitas terlebih dahulu.

journal.window.entities.response.detail.to.facet.is.required = { $slot1 } wajib diisi

journal.window.entities.response.detail.type.and.name.are.required = Jenis dan nama wajib diisi

journal.window.entities.response.detail.type.is.required = jenis wajib diisi

journal.window.entities.response.detail.type.must.be.a.canonical.entity.type.or.other = jenis harus berupa jenis entitas kanonis atau other

journal.window.entities.response.detail.version.id.is.required = { $slot1 } wajib diisi

journal.window.entities.response.entity.exists = Entitas '{ $entity_name }' sudah ada

journal.window.entities.response.entity.merged.permanent = '{ $merged_id }' telah digabungkan ke '{ $survivor_id }'. Penggabungan tidak dapat diurungkan, sehingga nama itu tidak dapat ditambahkan sebagai entitas baru; gunakan '{ $survivor_id }' sebagai gantinya.

journal.window.entities.response.entity.missing = Entitas '{ $entity_id }' tidak ditemukan

journal.window.entities.response.entity.type.invalid = Jenis entitas { $entity_type } tidak valid

journal.window.entities.response.entity.type.invalid.query = Jenis entitas tidak valid: { $entity_type }

journal.window.entities.response.entity.type.invalid.write = Jenis entitas '{ $entity_type }' tidak valid

journal.window.entities.response.facet.entity.missing = '{ $entity_name }' tidak ada di faset ini. tambahkan ke sini terlebih dahulu, lalu tambahkan catatan tentang entitas itu.

journal.window.entities.response.ids.count.invalid = jumlah ID tidak valid: { $id_count }

journal.window.entities.response.merge.refusal.both.principal = tidak dapat menggabungkan keduanya: keduanya ditandai sebagai Anda.

journal.window.entities.response.merge.refusal.person.type = tidak dapat menggabungkan orang ke sesuatu yang bukan orang.

journal.window.entities.response.merge.refusal.principal.type = tidak dapat menggabungkan Anda ke sesuatu yang bukan orang.

journal.window.entities.response.merge.refusal.same.entity = Sumber dan target harus berupa entitas yang berbeda.

journal.window.entities.response.merge.refusal.source.hidden = tidak dapat menggabungkan sesuatu yang tersembunyi. tampilkan lagi terlebih dahulu.

journal.window.entities.response.merge.refusal.source.missing = Entitas sumber tidak ditemukan:{ $slot1 }{ $id }

journal.window.entities.response.merge.refusal.target.hidden = tidak dapat menggabungkan ke sesuatu yang tersembunyi. tampilkan lagi terlebih dahulu.

journal.window.entities.response.merge.refusal.target.missing = Entitas target tidak ditemukan:{ $slot1 }{ $id }

journal.window.entities.response.merge.repair = Hubungi operator untuk memperbaiki penggabungan ini.

journal.window.entities.response.operation.already.undone = operasi { $operation_id } sudah diurungkan

journal.window.entities.response.operation.id.invalid = ID operasi tidak valid: { $operation_id }

journal.window.entities.response.operation.limit.invalid = batas tidak valid: { $limit }

journal.window.entities.response.photo.entity.not.found = orang itu tidak dapat ditemukan.

journal.window.entities.response.photo.face.action.changed = ini berubah sejak halaman dimuat. segarkan halaman.

journal.window.entities.response.photo.face.not.found = foto itu sudah tidak tersedia.

journal.window.entities.response.photo.faces.busy = data wajah sedang sibuk. coba lagi sebentar lagi.

journal.window.entities.response.photo.faces.disabled = aktifkan saran foto profil sebelum mengubah foto profil.

journal.window.entities.response.photo.faces.enabled = nonaktifkan saran foto profil sebelum menghapus permanen data wajah.

journal.window.entities.response.photo.faces.read.failed = foto tersebut tidak dapat dibaca. coba lagi.

journal.window.entities.response.photo.request.invalid = permintaan foto itu tidak dapat dibaca.

journal.window.entities.response.principal.protected = entitas utama dilindungi dari operasi ini: { $entity_id }

journal.window.entities.response.query.integer.bounded = { $parameter_name } harus antara 0 dan { $maximum }

journal.window.entities.response.query.integer.required = { $parameter_name } harus berupa bilangan bulat

journal.window.entities.response.refused = Permintaan entitas ditolak

journal.window.entities.response.summary.limit.bounded = batas harus antara 0 dan { $maximum }

journal.window.entities.scope.showing.facet = menampilkan { $facet_name } ⌄

journal.window.entities.scope.showing.journal = menampilkan seluruh jurnal Anda ⌄

journal.window.entities.search.finding.names = mencari entitas yang cocok dengan "{ $query }"…

journal.window.entities.search.finding.type = mencari entitas { $entity_type }…

journal.window.entities.search.finding.type.and.names = mencari entitas { $entity_type } yang cocok dengan "{ $query }"…

journal.window.entities.search.none.match = tidak ada entitas yang cocok dengan "{ $query }".

journal.window.entities.search.placeholder.entity.count = { $total_quantity ->
       *[other] cari { $total } entitas
    }

journal.window.entities.section.heading.detach = lepaskan kaitan

journal.window.entities.section.heading.no.entities.yet = belum ada entitas

journal.window.entities.state.edit.loading = memuat…

journal.window.entities.state.edit.unavailable = tidak tersedia

journal.window.entities.text.couldn.t.hide.them = tidak dapat menyembunyikannya.

journal.window.entities.text.hiding.stopped.partway.undo.puts.back = penyembunyian berhenti di tengah proses. memilih urungkan akan mengembalikan semua yang disembunyikan.

journal.window.entities.text.loading = memuat…

journal.window.entities.text.loading.entities = memuat entitas…

journal.window.entities.text.undo.stopped.before.putting.any.back = proses urungkan berhenti sebelum mengembalikan apa pun. semuanya masih ada di bagian tersembunyi.

journal.window.entities.tidy.duplicate.count = { $pairs_quantity ->
       *[other] { $pairs } kemungkinan duplikat
    }

journal.window.entities.tidy.group.load.error = tidak dapat memuat kelompok ini.

journal.window.entities.tidy.id.count = { $entities_quantity ->
       *[other] { $entities } tampak seperti ID
    }

journal.window.entities.title.couldn.t.erase.those = tidak dapat menghapus permanen entitas itu

journal.window.entities.title.couldn.t.move.that.to.the = tidak dapat memindahkannya ke tong sampah

journal.window.entities.title.couldn.t.move.those.to.the = tidak dapat memindahkan entitas itu ke tong sampah

journal.window.entities.title.couldn.t.recover.those = tidak dapat memulihkan entitas itu

journal.window.entities.title.delete.this.entity = hapus entitas ini?

journal.window.entities.title.erase.this.entity.now = hapus permanen entitas ini sekarang?

journal.window.entities.title.moved.to.the.trash = dipindahkan ke tong sampah

journal.window.entities.title.your.journal.didn.t.answer = jurnal Anda tidak menjawab

journal.window.entities.tooltip.add.to.facet = Tambahkan ke faset

journal.window.entities.tooltip.cannot.hide.yourself = tidak dapat menyembunyikan diri Anda sendiri

journal.window.entities.tooltip.entity.is.hidden.and.detached.from = entitas tersembunyi dan dilepaskan kaitannya dari faset ini

journal.window.entities.tooltip.entity.type = jenis: { $entity_type }

journal.window.entities.tooltip.facet.name = faset: { $facet_name }

journal.window.entities.tooltip.has.voiceprint = Memiliki sidik suara

journal.window.entities.tooltip.last.mentioned.full.day = terakhir disebutkan: { $day }

journal.window.entities.tooltip.last.mentioned.short.day = terakhir disebutkan { $day }

journal.window.entities.tooltip.mention.days = { $mentions_quantity ->
       *[other] terdeteksi pada { $mentions } hari dalam 30 hari terakhir
    }

journal.window.entities.tooltip.this.entity.is.hidden = entitas ini tersembunyi

journal.window.entities.tooltip.this.is.you = ini Anda

journal.window.entities.tooltip.this.is.your.entity.in.this = Ini entitas Anda di faset ini

journal.window.entities.tooltip.unhide.this.entity = tampilkan lagi entitas ini

journal.window.entities.tooltip.view.in.facet = Klik untuk melihat di { $facet_name }

journal.window.entities.trust.history.change = { $previous_identity } → { $updated_identity }

journal.window.entities.trust.history.event = { $event_kind } · { $event_time } · { $entity_name }

journal.window.entities.trust.history.suggested.by = disarankan oleh { $agent_name }

journal.window.entities.trust.identity.details = { $entity_name } · { $entity_type } · juga dikenal sebagai: { $aliases }

journal.window.entities.trust.merge.action.named = gabungkan ke "{ $target_name }"

journal.window.entities.trust.merge.cancel = biarkan terpisah

journal.window.entities.trust.merge.confirm = gabungkan { $source_name } ke { $target_name }? penggabungan tidak dapat diurungkan.

journal.window.entities.trust.merge.confirm.v2 = gabungkan "{ $source_name }" ke "{ $target_name }"? ini tidak dapat diurungkan, dan "{ $target_name }" tetap menjadi namanya. catatan, kaitan faset, sampel suara, dan foto digabung di bawah "{ $target_name }", dengan "{ $source_name }" dipertahankan sebagai nama lain.

journal.window.entities.trust.merge.preview.also.joins = catatan, kaitan faset, sampel suara, dan foto digabung di bawah "{ $target_name }", dengan "{ $source_name }" dipertahankan sebagai nama lain.

journal.window.entities.trust.merge.preview.counts = { $voice_samples_quantity ->
       *[other] sampel suara ditambahkan: { $voice_samples } · sampel setelah penggabungan: { $voice_total_quantity ->
       *[other] { $voice_total }
    } · catatan di bawah nama yang digabungkan: { $notes_quantity ->
       *[other] { $notes }
    } · label pembicara diubah: { $speaker_labels_quantity ->
       *[other] { $speaker_labels }
    } · item aktivitas diubah: { $activities_quantity ->
       *[other] { $activities }
    }
    }

journal.window.entities.trust.merge.preview.item.activities = { $activities_quantity ->
       *[other] { $activities } aktivitas diperbarui
    }

journal.window.entities.trust.merge.preview.item.aliases = { $aliases_quantity ->
       *[other] { $aliases } alias ditambahkan
    }

journal.window.entities.trust.merge.preview.item.emails = { $emails_quantity ->
       *[other] { $emails } email ditambahkan
    }

journal.window.entities.trust.merge.preview.item.notes = { $notes_quantity ->
       *[other] { $notes } catatan dipindahkan
    }

journal.window.entities.trust.merge.preview.item.speakers = { $speaker_labels_quantity ->
       *[other] { $speaker_labels } label pembicara diperbarui
    }

journal.window.entities.trust.merge.preview.item.voice = { $voice_samples_quantity ->
       *[other] { $voice_samples } sampel suara ditambahkan ({ $voice_total } setelah digabungkan)
    }

journal.window.entities.trust.merge.preview.no.counts = tidak ada catatan, sampel suara, label pembicara, atau aktivitas yang diperbarui.

journal.window.entities.trust.merge.preview.photo.conflict = keduanya memiliki foto profil pilihan, sehingga foto profil pada "{ $target_name }" tetap dipertahankan.

journal.window.entities.trust.merge.preview.summary = { $aliases_quantity ->
       *[other] alias ditambahkan: { $aliases } · email ditambahkan: { $emails_quantity ->
       *[other] { $emails }
    }
    }

journal.window.entities.trust.merge.swap.direction = sebagai gantinya, pertahankan "{ $source_name }" sebagai nama

journal.window.entities.unhide.done = { $entity_name } ditampilkan lagi.

journal.window.entities.visible.text.attach.to = kaitkan ke

journal.window.entities.visible.text.attach.to.facet = kaitkan ke faset

journal.window.entities.visible.text.attaching = mengaitkan…

journal.window.entities.visible.text.cancel = batal

journal.window.entities.visible.text.clear.selection = bersihkan pilihan

journal.window.entities.visible.text.comma.separated.list.of.alternative.names = daftar nama alternatif dipisahkan koma untuk transkripsi audio

journal.window.entities.visible.text.connections = keterkaitan

journal.window.entities.visible.text.couldn.t.load.that.page.of = tidak dapat memuat halaman itu dari daftar entitas.

journal.window.entities.visible.text.description = deskripsi

journal.window.entities.visible.text.detach = lepaskan kaitan

journal.window.entities.visible.text.detached = tidak lagi terkait

journal.window.entities.visible.text.detected.entities = entitas terdeteksi

journal.window.entities.visible.text.dots.are.the.facets.a.name = titik menunjukkan faset tempat nama muncul.

journal.window.entities.visible.text.each.pair.below.becomes.one.entity = setiap pasangan di bawah menjadi satu entitas. penggabungan tidak dapat diurungkan.

journal.window.entities.visible.text.edit.entity = edit entitas

journal.window.entities.visible.text.entities = entitas

journal.window.entities.visible.text.facets = faset

journal.window.entities.visible.text.failed.to.save.changes = gagal menyimpan perubahan

journal.window.entities.visible.text.found.by.ai.in.the.last = ditemukan oleh AI dalam 30 hari terakhir. beri bintang untuk menambahkannya ke jurnal Anda

journal.window.entities.visible.text.has.voiceprint = Memiliki sidik suara

journal.window.entities.visible.text.hidden = tersembunyi

journal.window.entities.visible.text.hide = sembunyikan

journal.window.entities.visible.text.hiding = menyembunyikan…

journal.window.entities.visible.text.how.does.this.entity.relate.to = (bagaimana entitas ini terkait dengan faset ini?)

journal.window.entities.visible.text.loading = memuat…

journal.window.entities.visible.text.loading.entities = memuat entitas…

journal.window.entities.visible.text.loading.this.entity = memuat entitas ini…

journal.window.entities.visible.text.more.about.hidden = selengkapnya tentang bagian tersembunyi

journal.window.entities.visible.text.name.is.required = nama wajib diisi

journal.window.entities.visible.text.names.shaped.like.codes.file.names = nama yang berbentuk seperti kode, nama file, atau nomor permintaan. tidak ada yang memiliki catatan.

journal.window.entities.visible.text.no.description.click.to.add = tidak ada deskripsi. klik untuk menambahkan…

journal.window.entities.visible.text.no.entities.match.your.search = tidak ada entitas yang cocok dengan pencarian Anda.

journal.window.entities.visible.text.no.entity.matches.that.name = tidak ada entitas yang cocok dengan nama itu.

journal.window.entities.visible.text.not.attached = tidak terkait

journal.window.entities.visible.text.not.attached.to.any.facets.yet = belum terkait ke faset mana pun.

journal.window.entities.visible.text.not.now = jangan sekarang

journal.window.entities.visible.text.nothing.here = tidak ada apa-apa di sini.

journal.window.entities.visible.text.only.in.facets.you.muted = hanya di faset yang Anda jeda.

journal.window.entities.visible.text.pairs.that.might.be.the.same = pasangan yang mungkin orang atau hal yang sama. penggabungan tidak dapat diurungkan.

journal.window.entities.visible.text.people.places.and.things.you.re = orang, tempat, dan hal yang Anda rawat

journal.window.entities.visible.text.review = tinjau

journal.window.entities.visible.text.review.the.group = tinjau kelompok

journal.window.entities.visible.text.save = simpan

journal.window.entities.visible.text.save.changes = simpan perubahan

journal.window.entities.visible.text.saved = disimpan!

journal.window.entities.visible.text.saving = menyimpan…

journal.window.entities.visible.text.select.a.facet.to.add.entities = Pilih faset untuk menambahkan entitas ke jurnal Anda.

journal.window.entities.visible.text.still.working = masih diproses…

journal.window.entities.visible.text.they.move.to.hidden.where.you = entitas ini dipindahkan ke bagian tersembunyi, tempat Anda dapat menampilkannya lagi. agen yang terhubung tidak dapat mengaksesnya. entitas Anda sendiri tidak pernah ada di kelompok ini.

journal.window.entities.visible.text.try.again = coba lagi

journal.window.entities.visible.text.undo = urungkan

journal.window.entities.visible.text.unhide = tampilkan lagi

journal.window.entities.visible.text.unhiding = menampilkan lagi…

journal.window.entities.visible.text.unticked.ones.stay.as.they.are = yang tidak dipilih tetap seperti semula.

journal.window.entities.visible.text.worth.a.look = layak dilihat

journal.window.entities.visible.text.you = Anda

journal.window.entities.voice.audio.unavailable = sampel audio tidak tersedia

journal.window.entities.voice.heading.count = { $samples_quantity ->
       *[other] sampel suara ({ $samples })
    }

journal.window.entities.voice.invalid.key = kunci sampel suara tidak valid

journal.window.entities.voice.play = putar sampel

journal.window.entities.voice.playing = memutar sampel…

journal.window.entities.voice.recording.removed = rekaman dihapus dari jurnal Anda

journal.window.entities.voice.remove.body = menghapus sampel ini dari suara tersimpan { $name } untuk selamanya. label pembicara sebelumnya tetap sama; rekaman mendatang tidak akan menggunakannya untuk mencocokkan { $name }.

journal.window.entities.voice.remove.body.unnamed = menghapus sampel ini dari suara tersimpan orang ini untuk selamanya. label pembicara sebelumnya tetap sama; rekaman mendatang tidak akan menggunakannya untuk mencocokkan orang ini.

journal.window.entities.voice.remove.last.body = menghapus sampel suara terakhir { $name } untuk selamanya. pencocokan suara otomatis untuk { $name } berhenti sampai Anda menamai suaranya lagi. label pembicara sebelumnya tetap sama.

journal.window.entities.voice.remove.last.body.unnamed = menghapus sampel suara terakhir orang ini untuk selamanya. pencocokan suara otomatis untuk orang ini berhenti sampai Anda menamai suaranya lagi. label pembicara sebelumnya tetap sama.

journal.window.entities.voice.remove.last.title = hapus sampel suara terakhir { $name }?

journal.window.entities.voice.remove.last.title.unnamed = hapus sampel suara terakhir orang ini?

journal.window.entities.voice.removed.done = sampel suara dihapus.

journal.window.entities.voice.sample.sentence = kalimat { $sentence_id }

journal.window.entities.voice.stop = hentikan sampel

journal.window.entities.voice.subtitle = audio dimuat saat Anda memutar sampel. hapus sampel mana pun yang bukan { $name }.

journal.window.entities.voice.subtitle.unnamed = audio dimuat saat Anda memutar sampel. hapus sampel mana pun yang tidak seharusnya ada di sini.

journal.window.entities.window.explanation.couldn.t.keep.it.separate.it = tidak dapat membiarkannya terpisah. masih tercantum.

journal.window.entities.window.explanation.couldn.t.keep.them.separate.they = tidak dapat membiarkannya terpisah. masih tercantum.

journal.window.entities.window.explanation.couldn.t.merge.it.it.s = tidak dapat menggabungkannya. masih tercantum.

journal.window.entities.window.explanation.couldn.t.merge.them.they.re = tidak dapat menggabungkannya. masih tercantum.

journal.window.entities.window.explanation.couldn.t.search.for.a.merge = tidak dapat mencari target penggabungan.

journal.window.entities.window.explanation.failed.to.load.observations = catatan ini tidak dapat dimuat

journal.window.entities.window.explanation.look.like.an.id = tampak seperti ID

journal.window.entities.window.explanation.this.entity.couldn.t.be.loaded = entitas ini tidak dapat dimuat, sehingga tidak dapat diedit.

journal.window.entities.window.state.text.couldn.t.attach.entity = tidak dapat mengaitkan entitas

journal.window.entities.window.state.text.couldn.t.detach.entity = tidak dapat melepaskan kaitan entitas

journal.window.entities.window.state.text.couldn.t.hide.entity = tidak dapat menyembunyikan entitas

journal.window.entities.window.state.text.couldn.t.re.attach.entity = tidak dapat mengaitkan kembali entitas

journal.window.entities.window.state.text.couldn.t.save.description = tidak dapat menyimpan deskripsi

journal.window.entities.window.state.text.couldn.t.unhide.entity = tidak dapat menampilkan lagi entitas

journal.window.entities.window.state.text.failed.to.attach = Gagal mengaitkan

journal.window.entities.window.state.text.failed.to.attach.variant2 = gagal mengaitkan

journal.window.entities.window.state.text.failed.to.detach = Gagal melepaskan kaitan

journal.window.entities.window.state.text.failed.to.re.attach = Gagal mengaitkan kembali

journal.window.entities.window.state.text.failed.to.save = Gagal menyimpan

journal.window.entities.window.state.text.finding.entities = mencari entitas…

journal.window.entities.window.state.text.loading.this.entity = memuat entitas ini…

journal.window.entities.window.state.text.next.page = halaman berikutnya

journal.window.entities.window.state.text.not.set = tidak diatur

journal.window.entities.window.state.text.previous.page = halaman sebelumnya

journal.window.entities.window.state.text.suggested.match = kecocokan yang disarankan

journal.window.entities.window.state.text.try.again = coba lagi.

journal.window.network.accessible.label.your.journal.not.set.up.yet = jurnal Anda, belum disiapkan

journal.window.network.accessible.label.your.journal.s.mark.unavailable.right = tanda jurnal Anda, tidak tersedia saat ini

journal.window.network.accessible.name.close = tutup

journal.window.network.accessible.name.devices = perangkat

journal.window.network.accessible.name.how.your.devices.reach.your.journal = cara perangkat Anda terhubung ke jurnal Anda

journal.window.network.address.home.address.hostname.unsupported = ini memerlukan alamat IP. untuk terhubung ke jurnal Anda menggunakan nama dari mana saja, aktifkan jaringan pribadi Anda.

journal.window.network.address.home.invalid.port = gunakan alamat tempat jurnal Anda dapat dijangkau, dengan port { $port }: alamat di jaringan Anda sendiri, seperti 192.168.1.44:{ $port }, atau alamat publik yang Anda siapkan.

journal.window.network.app.onoff.label = jaringan

journal.window.network.app.onoff.sub.byo = aktif, dapat dijangkau melalui jaringan Anda sendiri

journal.window.network.app.onoff.sub.byo.closed = aktif, tertutup untuk perangkat di jaringan Anda

journal.window.network.app.onoff.sub.hosted = aktif, dapat dijangkau dari mana saja

journal.window.network.brandlock.line = jurnal Anda selalu pribadi, hanya milik Anda.

journal.window.network.button.label.cancel.edit = batal edit

journal.window.network.button.label.clear.your.name = hapus nama yang Anda buat

journal.window.network.button.label.forget = lupakan

journal.window.network.button.label.forget.this.device = lupakan perangkat ini

journal.window.network.button.label.keep.it = pertahankan

journal.window.network.button.label.save.name = simpan nama

journal.window.network.button.label.unpair = lepaskan pemasangan

journal.window.network.ca.fp.label = sidik jari

journal.window.network.ca.fp.note = perangkat Anda memeriksa ini saat terhubung, agar tidak ada pihak di tengah yang dapat berpura-pura menjadi jurnal Anda.

journal.window.network.check.again.label = periksa lagi

journal.window.network.check.pairing.cta = periksa pemasangan

journal.window.network.client.last.added.at = terakhir menambahkan data { $timestamp }

journal.window.network.computer.linux.note = di linux, Anda juga dapat menyimpan tautan sebagai { $filename } lalu menjalankan:

journal.window.network.computer.step.one = kirim tautan pemasangan di bawah ke komputer itu dan buka di sana

journal.window.network.computer.step.two = pilih "buka di aplikasi solstone", atau tempel tautan ke aplikasi solstone saat diminta

journal.window.network.connection.line.labels.connected.connected.now = terhubung sekarang

journal.window.network.connection.line.labels.disconnected.not.connected.right.now = tidak terhubung saat ini

journal.window.network.connection.line.labels.stale.connection.not.reporting = koneksi tidak melaporkan status

journal.window.network.delivery.adding = sedang menambahkan data

journal.window.network.delivery.checkin.never = belum pernah

journal.window.network.delivery.connection.unavailable = koneksi tidak tersedia

journal.window.network.delivery.earlier = menambahkan data sebelumnya

journal.window.network.delivery.elapsed.day = { $quantity ->
       *[other] menambahkan data { $count } hari yang lalu
    }

journal.window.network.delivery.elapsed.hour = { $quantity ->
       *[other] menambahkan data { $count } jam yang lalu
    }

journal.window.network.delivery.elapsed.minute = { $quantity ->
       *[other] menambahkan data { $count } menit yang lalu
    }

journal.window.network.delivery.elapsed.month = { $quantity ->
       *[other] menambahkan data { $count } bulan yang lalu
    }

journal.window.network.delivery.elapsed.second = { $quantity ->
       *[other] menambahkan data { $count } detik yang lalu
    }

journal.window.network.delivery.elapsed.week = { $quantity ->
       *[other] menambahkan data { $count } minggu yang lalu
    }

journal.window.network.delivery.failing = unggahan ditolak

journal.window.network.delivery.group.labels.adding.adding.to.your.journal.now = sedang menambahkan data ke jurnal Anda

journal.window.network.delivery.group.labels.failing.not.adding.right.now = tidak menambahkan data saat ini

journal.window.network.delivery.group.labels.never.nothing.added.yet = belum ada yang ditambahkan

journal.window.network.delivery.group.labels.quiet.quiet.for.a.while = sudah beberapa waktu senyap

journal.window.network.delivery.group.labels.recent.added.recently = baru saja menambahkan data

journal.window.network.delivery.group.labels.unknown.delivery.unavailable = pengiriman tidak tersedia

journal.window.network.delivery.never = belum ada yang ditambahkan

journal.window.network.delivery.pair.image = QR pemasangan

journal.window.network.delivery.unknown = pengiriman tidak tersedia

journal.window.network.details.disclosure = detail teknis

journal.window.network.device.alerts.label = peringatan

journal.window.network.device.alerts.manage = kelola di Pengaturan

journal.window.network.device.alerts.registered = terdaftar

journal.window.network.device.back = kembali ke jaringan

journal.window.network.device.delivery.attention = jurnal Anda tidak dapat menerima unggahan dari perangkat ini

journal.window.network.device.delivery.attention.source = { $source }: jurnal Anda tidak dapat menerima unggahan dari perangkat ini

journal.window.network.device.details.heading = detail

journal.window.network.device.empty.body = pasangkan perangkat untuk membaca jurnal Anda saat bepergian.

journal.window.network.device.empty.title = belum ada perangkat terhubung

journal.window.network.device.fact.paired = dipasangkan

journal.window.network.device.fact.type = jenis

journal.window.network.device.forget.confirm = lupakan { $device_name }? perangkat ini perlu dipasangkan lagi untuk menambahkan apa pun.

journal.window.network.device.forgetting = melupakan…

journal.window.network.device.label.saved = disimpan.

journal.window.network.device.label.saving = menyimpan…

journal.window.network.device.name.heading = nama

journal.window.network.device.not.found = perangkat ini sudah tidak dipasangkan dengan jurnal Anda.

journal.window.network.device.pair.cta = pasangkan perangkat

journal.window.network.device.refusal.that.device.couldn.t.be.forgotten = perangkat itu tidak dapat dilupakan.

journal.window.network.device.refusal.that.device.couldn.t.be.forgotten.variant2 = perangkat itu tidak dapat dilupakan. jurnal Anda mungkin tidak dapat dijangkau.

journal.window.network.device.refusal.that.device.couldn.t.be.removed = perangkat itu tidak dapat dikeluarkan. jurnal Anda mungkin tidak dapat dijangkau.

journal.window.network.device.remove.heading = keluarkan dari jurnal Anda

journal.window.network.device.security.body = aplikasi solstone di { $device } menjalankan { $installed }, yang belum memiliki perbaikan keamanan. perbarui ke { $fixed_in } atau lebih baru.

journal.window.network.device.security.body.no.version = aplikasi solstone di { $device } belum memiliki perbaikan keamanan. perbarui ke { $fixed_in } atau lebih baru.

journal.window.network.device.security.recovery = { $kind ->
        [mac] perbarui aplikasi solstone di mac itu untuk menghilangkan pemberitahuan ini.
        [iphone] perbarui aplikasi solstone di iphone itu untuk menghilangkan pemberitahuan ini.
        [ipad] perbarui aplikasi solstone di ipad itu untuk menghilangkan pemberitahuan ini.
        [phone] perbarui aplikasi solstone di ponsel itu untuk menghilangkan pemberitahuan ini.
        [tablet] perbarui aplikasi solstone di tablet itu untuk menghilangkan pemberitahuan ini.
        [computer] perbarui aplikasi solstone di komputer itu untuk menghilangkan pemberitahuan ini.
        [watch] perbarui aplikasi solstone di jam tangan itu untuk menghilangkan pemberitahuan ini.
       *[other] perbarui aplikasi solstone di perangkat itu untuk menghilangkan pemberitahuan ini.
    }

journal.window.network.device.sources.empty = belum ada yang dibagikan dari perangkat ini.

journal.window.network.device.sources.heading = sumber dari perangkat ini

journal.window.network.device.sources.open = buka sumber

journal.window.network.disclosure.label.device.details = detail perangkat

journal.window.network.error.access.basis.required = dasar akses wajib ada

journal.window.network.error.authorization.ledger.duplicate.cid.authorized.client.ledger.contains.a = daftar klien terotorisasi berisi pengenal klien duplikat

journal.window.network.error.authorization.ledger.malformed.authorized.client.ledger.is.invalid = daftar klien terotorisasi tidak valid

journal.window.network.error.authorization.ledger.unreadable.authorized.client.ledger.could.not = daftar klien terotorisasi tidak dapat dibaca

journal.window.network.error.client.description.unreadable.client.description.store.could.not = penyimpanan deskripsi klien tidak dapat dibaca

journal.window.network.error.device.activity.unavailable.the.delivery.record.for.this = catatan pengiriman untuk perangkat ini tidak dapat dibaca, sehingga perangkat ini tidak dapat dilupakan saat ini.

journal.window.network.error.device.has.delivered.this.device.has.added.material = perangkat ini telah menambahkan materi ke jurnal Anda, sehingga tidak dapat dilupakan dari sini. sebagai gantinya, lepaskan pemasangannya dari detail perangkat.

journal.window.network.error.device.is.this.host.this.is.the.computer.your = ini komputer tempat jurnal Anda berada. komputer ini tidak dapat dilupakan dari sini.

journal.window.network.error.internal.error.couldn.t.read.journal.config = tidak dapat membaca konfigurasi jurnal

journal.window.network.error.internal.error.couldn.t.unpair.this.device = tidak dapat melepaskan pemasangan perangkat ini

journal.window.network.error.invalid.operation.for.state.device.label.matches.more.than = label perangkat cocok dengan lebih dari satu perangkat yang dipasangkan

journal.window.network.error.linked.device.access.required = akses perangkat tertaut wajib ada

journal.window.network.error.linked.device.revoked.or.unlisted = perangkat tertaut dicabut atau tidak tercantum

journal.window.network.error.local.network.closed.your.journal.is.closed.to = jurnal Anda tertutup untuk perangkat di jaringan Anda. buka aksesnya untuk memasangkan perangkat lain secara langsung, atau aktifkan jaringan pribadi Anda untuk memasangkan melalui relai.

journal.window.network.error.missing.required.field.fingerprint.or.device.label.is = fingerprint atau device_label wajib diisi

journal.window.network.error.missing.required.field.nonce.is.required = nonce wajib diisi

journal.window.network.error.missing.required.field.that.device.couldn.t.be = perangkat itu tidak dapat diidentifikasi.

journal.window.network.error.pair.window.manager.unavailable = pengelola waktu pemasangan tidak tersedia

journal.window.network.error.paired.device.not.found.paired.device.not.found = perangkat yang dipasangkan tidak ditemukan

journal.window.network.error.pairing.request.invalid.owner.access.is.required = akses pemilik wajib ada

journal.window.network.error.pairing.request.invalid.pairing.nonce.does.not.match = nonce pemasangan tidak cocok dengan pembawa pemasangan

journal.window.network.error.pairing.request.invalid.pairing.request.could.not.be = permintaan pemasangan tidak dapat diselesaikan

journal.window.network.error.pairing.request.invalid.pairing.request.must.be.an = permintaan pemasangan harus berupa objek

journal.window.network.error.pairing.request.invalid.pairing.requires.a.pairing.carrier = pemasangan memerlukan pembawa pemasangan

journal.window.network.error.relay.access.is.unavailable = akses relai tidak tersedia

journal.window.network.error.relay.service.configuration.changed = konfigurasi layanan relai berubah

journal.window.network.error.same.computer.pairing.unavailable.same.computer.pairing.isn.t = pemasangan di komputer yang sama tidak tersedia di tempat jurnal Anda berada

journal.window.network.error.service.operation.failed.couldn.t.save.your.journal = tidak dapat menyimpan alamat jurnal Anda

journal.window.network.error.the.choice.couldn.t.be.saved.nothing.changed = pilihan tidak dapat disimpan. tidak ada yang berubah.

journal.window.network.error.the.journal.is.stopping = jurnal sedang berhenti.

journal.window.network.expired.button = kode ini kedaluwarsa. tampilkan kode baru

journal.window.network.field.label.your.name.for.this.device = nama Anda untuk perangkat ini

journal.window.network.free.already.away.note = sudah memasangkan ponsel di rumah? saat terhubung lagi di Wi-Fi atau VPN Anda, ponsel otomatis mendapatkan akses dari mana saja. tidak perlu memasangkan lagi.

journal.window.network.free.cancel.cta = batal

journal.window.network.free.cancelled.headline = jaringan pribadi tidak diaktifkan.

journal.window.network.free.contact.support = hubungi dukungan

journal.window.network.free.detail.p1 = { $slot1 } mengoperasikan relai ini di { $slot2 } dan bertanggung jawab atasnya. relai meneruskan byte terenkripsi yang tidak dapat dibacanya. { $slot3 } dan { $slot4 } dapat melihat alamat jaringan, waktu, dan seberapa banyak data terenkripsi yang berpindah, serta tidak melihat apa pun di dalamnya. jaringan pribadi tidak meminta Anda masuk.

journal.window.network.free.detail.p2 = komputer yang menjalankan jurnal Anda tetap perlu aktif agar perangkat dapat terhubung saat Anda bepergian.

journal.window.network.free.detail.p3 = jika layanan { $slot1 } tidak dapat dijangkau sementara waktu, akses jarak jauh mungkin dijeda sampai layanan kembali aktif. akses jaringan lokal dan VPN tidak terpengaruh.

journal.window.network.free.detail.p4 = menonaktifkan jaringan pribadi menghentikan akses jarak jauh dan menghentikan jurnal Anda memperpanjang akses relai.

journal.window.network.free.detail.summary = bagaimana ini dilindungi

journal.window.network.free.disable.confirm = nonaktifkan jaringan pribadi? jurnal Anda tetap aman, perangkat Anda tetap dipasangkan, dan masih dapat terhubung ke jurnal Anda melalui Wi-Fi atau VPN Anda sendiri. menonaktifkannya menghentikan akses dari mana saja, menutup koneksi relai aktif, dan menghentikan jurnal Anda memperpanjang akses relai. Anda dapat mengaktifkannya kembali kapan saja.

journal.window.network.free.disable.confirm.closed = nonaktifkan jaringan pribadi? jurnal Anda tetap aman dan perangkat Anda tetap dipasangkan, meskipun perangkat lain tidak akan dapat terhubung ke jurnal Anda selama akses jaringan lokal tertutup. menonaktifkannya menghentikan akses dari mana saja, menutup koneksi relai aktif, dan menghentikan jurnal Anda memperpanjang akses relai. Anda dapat mengaktifkannya kembali kapan saja atau membuka akses jaringan lokal.

journal.window.network.free.enrollments.paused.detail = jurnal Anda akan terus mencoba, atau Anda dapat membatalkan agar tetap nonaktif. akses jaringan lokal dan VPN tidak terpengaruh.

journal.window.network.free.enrollments.paused.headline = pengaktifan jaringan pribadi sedang dijeda saat ini

journal.window.network.free.local.fail.detail = tidak dapat terhubung ke jurnal Anda untuk mengaktifkan jaringan pribadi. coba lagi sebentar lagi.

journal.window.network.free.local.fail.headline = tidak dapat terhubung ke jurnal Anda

journal.window.network.free.mode.hosted.desc = terhubung ke jurnal Anda dari mana saja, melalui relai gratis yang dijalankan { $slot1 } untuk Anda.

journal.window.network.free.outage.body = akses jarak jauh mulai berfungsi kembali secara otomatis setelah layanan { $slot1 } kembali aktif. tidak ada yang perlu disiapkan ulang.

journal.window.network.free.outage.status = jaringan pribadi Anda dijeda selama layanan { $slot1 } tidak dapat dijangkau. jurnal Anda mencoba lagi secara otomatis. akses jaringan lokal dan VPN tidak terpengaruh.

journal.window.network.free.pair.local.closed.body = jurnal Anda tertutup untuk perangkat di jaringan Anda. buka aksesnya untuk memasangkan perangkat di Wi-Fi atau VPN yang sama, atau aktifkan jaringan pribadi untuk memasangkan dari mana saja.

journal.window.network.free.pair.network.expiry = perangkat harus berada di jaringan Anda (atau VPN Anda) untuk dipasangkan. kedaluwarsa dalam { $remaining_time }.

journal.window.network.free.paused.body = { $slot1 } telah menjeda akses relai untuk jurnal ini. mengaktifkan kembali jaringan pribadi tidak akan mencabut jeda. akses jaringan lokal dan VPN tidak terpengaruh. hubungi dukungan jika Anda merasa ini adalah kesalahan.

journal.window.network.free.paused.status = jaringan pribadi dijeda untuk jurnal ini.

journal.window.network.free.pending.detail = jurnal Anda belum dapat terhubung ke { $slot1 } dan akan terus mencoba. akses jaringan lokal dan VPN tidak terpengaruh. Anda dapat membatalkan agar tetap nonaktif.

journal.window.network.free.pending.headline = menunggu untuk mengaktifkan jaringan pribadi...

journal.window.network.free.relay.sees = { $company } melihat bahwa terjadi koneksi.

journal.window.network.free.selector.hint = pilihan Anda, ganti kapan saja. dengan pilihan mana pun, koneksi antara perangkat Anda dan jurnal Anda terenkripsi ujung ke ujung; tidak ada pihak di tengah yang dapat membacanya.

journal.window.network.free.turning.on.detail = menghubungkan ke relai { $slot1 }. tidak perlu masuk.

journal.window.network.free.turning.on.status = mengaktifkan jaringan pribadi Anda...

journal.window.network.free.turnon.cta = aktifkan jaringan pribadi

journal.window.network.heading.can.t.reach.pairing.service = tidak dapat terhubung ke jurnal Anda saat ini

journal.window.network.heading.couldn.t.load.network = tidak dapat memuat jaringan

journal.window.network.heading.your.devices.couldn.t.be.loaded = perangkat Anda tidak dapat dimuat.

journal.window.network.home.candidates.error = tidak dapat memeriksa alamat jurnal Anda

journal.window.network.identity.header.label = ini jurnal Anda

journal.window.network.identity.id.copy.fail.toast = tidak dapat menyalin ID jurnal

journal.window.network.identity.id.copy.label = salin

journal.window.network.identity.id.copy.success.toast = ID jurnal disalin

journal.window.network.identity.id.label = ID jurnal

journal.window.network.local.network.agents.closes.note = jurnal akan tertutup untuk perangkat tersebut saat Anda menonaktifkannya di bagian agen.

journal.window.network.local.network.agents.note = jurnal Anda tetap terbuka untuk perangkat di jaringan Anda selama "agen di jaringan Anda" aktif.

journal.window.network.local.network.agents.on = jurnal Anda tetap terbuka untuk perangkat di jaringan Anda selama "agen di jaringan Anda" aktif. jurnal akan tertutup untuk perangkat tersebut saat Anda menonaktifkannya di bagian agen.

journal.window.network.local.network.close.confirm = tutup jurnal Anda untuk perangkat di jaringan Anda? perangkat mana pun yang sedang terhubung melalui jaringan Anda akan terputus.

journal.window.network.local.network.close.cta = tutup untuk perangkat di jaringan Anda

journal.window.network.local.network.failed = tidak dapat mengubah apakah jurnal Anda terbuka untuk perangkat di jaringan Anda. coba lagi.

journal.window.network.local.network.firewall.blocked = windows memblokir perangkat di jaringan Anda agar tidak dapat terhubung ke jurnal Anda.

journal.window.network.local.network.firewall.blocked.note = windows memiliki aturan Block masuk untuk journal, yang dapat tersisa setelah memilih Batal. administrator perlu membuka { $windowsRules } dan menghapus aturan Block untuk { $executable } milik jurnal ini, lalu mengizinkan journal melewati firewall. setelah itu, muat ulang tampilan ini.

journal.window.network.local.network.firewall.note = jika windows tidak bertanya dan perangkat tetap tidak dapat terhubung ke jurnal Anda, pilihan sebelumnya di windows mungkin memblokir journal. administrator dapat mengizinkannya di { $windowsSecurity }, pada bagian { $windowsPath }.

journal.window.network.local.network.not.reachable = perangkat tidak dapat terhubung ke jurnal Anda saat ini.

journal.window.network.local.network.open = terbuka untuk perangkat di jaringan Anda

journal.window.network.local.network.open.cta = buka untuk perangkat di jaringan Anda

journal.window.network.local.network.open.note = perangkat di jaringan yang sama dapat dipasangkan langsung dengan jurnal Anda.

journal.window.network.local.network.other.devices.note = perangkat dapat dipasangkan melalui jaringan pribadi Anda saat aktif. buka jurnal Anda untuk perangkat di jaringan Anda agar dapat dipasangkan langsung.

journal.window.network.local.network.paired.change.note = Anda dapat mengubah akses jaringan lokal di komputer yang menjalankan jurnal Anda.

journal.window.network.local.network.paired.closed.note = perangkat dapat dipasangkan melalui jaringan pribadi Anda saat aktif. untuk memasangkan langsung, buka akses jaringan lokal di komputer yang menjalankan jurnal Anda.

journal.window.network.local.network.this.pc = tertutup untuk perangkat di jaringan Anda

journal.window.network.local.network.this.pc.note = aplikasi solstone di komputer ini tetap dapat dipasangkan dari "pasangkan perangkat", begitu pula perangkat lain setelah jaringan pribadi Anda aktif. untuk memasangkan ponsel atau komputer lain melalui jaringan Anda sendiri, buka akses jurnal Anda ke perangkat tersebut.

journal.window.network.local.network.windows.asks.note = windows kemudian mungkin bertanya apakah journal dapat menggunakan jaringan, dan pada akun standar administrator harus mengizinkannya.

journal.window.network.modal.title = pasangkan perangkat

journal.window.network.mode.byo.body.note = perangkat Anda terhubung langsung ke jurnal Anda. tidak ada yang melewati { $company }.

journal.window.network.mode.byo.name = milik Anda sendiri

journal.window.network.mode.byo.summary = default: melalui Wi-Fi atau VPN Anda sendiri, tidak pernah melalui { $company }.

journal.window.network.mode.byo.summary.closed = melalui Wi-Fi atau VPN Anda sendiri setelah Anda membukanya untuk perangkat Anda, tidak pernah melalui { $company }.

journal.window.network.mode.hosted.desc = terhubung ke jurnal Anda dari mana saja, melalui relai yang dijalankan { $company } untuk Anda.

journal.window.network.mode.hosted.name = jaringan pribadi

journal.window.network.mode.hosted.setup.cta = siapkan relai →

journal.window.network.mode.hosted.setup.note = relai hanya meneruskan lalu lintas terenkripsi yang tidak dapat dibacanya.

journal.window.network.notice.pair.body = jika bukan Anda yang memasangkannya, lepaskan pemasangannya di tampilan jaringan.

journal.window.network.offered.busy = operasi layanan sudah berjalan. coba lagi sebentar lagi.

journal.window.network.operation.busy = operasi sudah berjalan

journal.window.network.pair.closefailed = tidak dapat menutup tautan ini. tautan mungkin masih berfungsi sampai kedaluwarsa. coba lagi.

journal.window.network.pair.closewarning = tidak dapat menutup tautan pemasangan. tautan mungkin masih berfungsi sampai kedaluwarsa.

journal.window.network.pair.compare = periksa apakah tanda cocok, lalu konfirmasi di perangkat Anda yang lain.

journal.window.network.pair.devices = tinjau perangkat

journal.window.network.pair.error.body = tidak dapat memulai pemasangan. jurnal Anda belum dapat dijangkau melalui alamat jaringan.

journal.window.network.pair.help = menggunakan aplikasi lama?

journal.window.network.pair.link.addresses.line = tautan ini mengarahkan perangkat Anda ke:

journal.window.network.pair.link.copy.fail.toast = tidak dapat menyalin tautan pemasangan

journal.window.network.pair.link.copy.label = salin tautan

journal.window.network.pair.link.copy.success.toast = tautan pemasangan disalin

journal.window.network.pair.link.field.label = tautan pemasangan

journal.window.network.pair.local.network.closed.body = jurnal Anda tertutup untuk perangkat di jaringan Anda, sehingga ponsel atau komputer lain belum dapat menjangkaunya untuk pemasangan. membukanya memungkinkan perangkat di Wi-Fi atau VPN yang sama dipasangkan langsung dengan jurnal Anda. Anda juga dapat memasangkan aplikasi solstone di komputer ini, atau menyiapkan relai yang dijalankan { $company } untuk memasangkan dari mana saja.

journal.window.network.pair.local.network.closed.paired.body = jurnal Anda tertutup untuk perangkat di jaringan Anda. buka akses jaringan lokal di komputer yang menjalankan jurnal Anda untuk memasangkan perangkat di Wi-Fi atau VPN yang sama, atau siapkan relai yang dijalankan { $company } untuk memasangkan dari mana saja.

journal.window.network.pair.local.network.closed.without.local.body = jurnal Anda tertutup untuk perangkat di jaringan Anda. buka aksesnya untuk memasangkan perangkat di Wi-Fi atau VPN yang sama, atau siapkan relai yang dijalankan { $company } untuk memasangkan dari mana saja.

journal.window.network.pair.moved = pemasangan dipindahkan ke perangkat baru

journal.window.network.pair.movedbody = pemasangan lama untuk { $device } tidak dapat terhubung lagi.

journal.window.network.pair.movehelp = jika bukan Anda yang memindahkan ini, tinjau perangkat Anda yang dipasangkan.

journal.window.network.pair.network.expiry = perangkat ini harus berada di jaringan Anda (atau VPN Anda) untuk dipasangkan. kedaluwarsa dalam { $remaining_time }.

journal.window.network.pair.note = tautan ini memungkinkan aplikasi lama dipasangkan. perbarui aplikasi sesegera mungkin.

journal.window.network.pair.older = pasangkan aplikasi lama

journal.window.network.pair.public.address.expiry = tautan pemasangan ini menggunakan alamat publik Anda. kedaluwarsa dalam { $remaining_time }.

journal.window.network.pair.relay.expiry = tautan ini memasangkan perangkat melalui jaringan pribadi Anda, sehingga perangkat dapat berada di mana saja. kedaluwarsa dalam { $remaining_time }.

journal.window.network.pair.removalunknown = tidak dapat memastikan apakah perangkat ini dikeluarkan. segarkan daftar sebelum mencoba lagi.

journal.window.network.pair.start.fail.body = tidak dapat memulai pemasangan. coba lagi.

journal.window.network.pair.start.paired.device.body = pemasangan tidak dimulai. selesaikan pemasangan perangkat ini terlebih dahulu.

journal.window.network.pair.success.named.device = "{ $device_name }" sekarang dapat terhubung ke jurnal Anda

journal.window.network.pair.this.computer.cta = pasangkan aplikasi solstone di komputer ini

journal.window.network.pair.this.computer.expiry = tautan ini berfungsi hanya untuk aplikasi solstone di komputer ini. kedaluwarsa dalam { $remaining_time }.

journal.window.network.pair.type.computer = komputer lain

journal.window.network.pair.type.phone = ponsel

journal.window.network.pair.type.prompt = perangkat apa yang akan bergabung?

journal.window.network.pair.update = perbarui aplikasi solstone di perangkat yang Anda pasangkan, lalu buka tautan baru.

journal.window.network.pair.updated = dapatkan tautan untuk aplikasi terbaru

journal.window.network.paired.day = dipasangkan{ $slot1 }{ $date }

journal.window.network.pairing.refusal.address.unavailable = tidak ada alamat lokal yang dapat digunakan untuk pemasangan

journal.window.network.pairing.refusal.nonce.encoding = pengodean nonce tidak valid

journal.window.network.pairing.refusal.randomness.unavailable = keacakan sistem tidak tersedia

journal.window.network.pairing.refusal.relay.off.machine = pemasangan relai memerlukan permintaan dari luar komputer ini

journal.window.network.pairing.refusal.role.invalid = peran tidak valid

journal.window.network.pairing.refusal.same.machine.boolean = { $field_name } harus berupa boolean

journal.window.network.pairing.refusal.same.machine.loopback = pemasangan di komputer yang sama memerlukan permintaan loopback yang diperketat

journal.window.network.phone.step.one = buka aplikasi solstone di ponsel Anda dan pindai kode ini

journal.window.network.phone.step.two = atau arahkan kamera ponsel Anda ke kode tersebut dan ketuk tautannya

journal.window.network.private.link.disable.confirm = nonaktifkan jaringan pribadi Anda? perangkat Anda hanya dapat terhubung ke jurnal Anda melalui Wi-Fi atau VPN Anda sendiri sampai Anda mengaktifkannya kembali. perangkat Anda tetap dipasangkan. menonaktifkan ini di sini tidak mengubah apa pun di portal layanan.

journal.window.network.private.link.disable.confirm.closed = nonaktifkan jaringan pribadi Anda? perangkat Anda yang lain tidak akan dapat terhubung ke jurnal Anda sama sekali selama akses jaringan lokal nonaktif. perangkat Anda tetap dipasangkan, dan menonaktifkan ini di sini tidak mengubah apa pun di portal layanan.

journal.window.network.private.link.disable.cta = nonaktifkan jaringan pribadi

journal.window.network.private.link.disable.failed = tidak dapat menonaktifkan jaringan pribadi Anda. jaringan pribadi masih aktif. coba lagi.

journal.window.network.private.link.disable.keep = biarkan tetap aktif

journal.window.network.private.link.disable.success = jaringan pribadi nonaktif. perangkat tetap dapat terhubung melalui Wi-Fi atau VPN Anda.

journal.window.network.private.link.disable.success.closed = jaringan pribadi nonaktif. buka akses jaringan lokal atau aktifkan kembali jaringan pribadi agar perangkat lain dapat terhubung ke jurnal Anda.

journal.window.network.private.link.needs.repair = jaringan pribadi Anda perlu disiapkan ulang.

journal.window.network.private.link.needs.subscription.cta = buka portal layanan

journal.window.network.private.link.needs.subscription.detail = persetujuan Anda disimpan. selesaikan pengaktifannya di portal layanan dalam satu jam, dan jurnal Anda akan menerapkannya secara otomatis.

journal.window.network.private.link.needs.subscription.headline = jaringan pribadi belum aktif

journal.window.network.private.link.portal.cta = lanjutkan untuk menyetujui →

journal.window.network.private.link.retry.cta = coba lagi

journal.window.network.private.link.setting.up = menyiapkan jaringan pribadi Anda…

journal.window.network.private.link.setup.failed = tidak dapat menyelesaikan penyiapan jaringan pribadi Anda.

journal.window.network.private.link.setup.success = jaringan pribadi Anda aktif. perangkat Anda dapat terhubung ke jurnal Anda dari mana saja.

journal.window.network.private.link.timeout.body = jaringan pribadi Anda tidak merespons tepat waktu. coba lagi.

journal.window.network.reach.bar.closed = tertutup untuk perangkat lain di jaringan Anda

journal.window.network.reach.bar.hosted = dapat dijangkau dari mana saja · jaringan pribadi

journal.window.network.reach.bar.local = dapat dijangkau di jaringan Anda sendiri

journal.window.network.reach.bar.settings = pengaturan koneksi

journal.window.network.reach.device.address.local = jaringan lokal

journal.window.network.reach.device.address.vpn = VPN

journal.window.network.reach.device.addresses.label = alamat yang digunakan perangkat Anda

journal.window.network.reach.home.address.label = alamat jurnal Anda

journal.window.network.reach.home.address.unusable = alamat tersimpan ini tidak dapat digunakan untuk pemasangan.

journal.window.network.reach.home.candidates.label = pilih alamat untuk jurnal Anda

journal.window.network.reach.home.candidates.refresh.fail = disimpan, tetapi tidak dapat menyegarkan alamat. menampilkan alamat terakhir yang dikonfirmasi.

journal.window.network.reach.home.candidates.unavailable = tidak dapat memeriksa alamat jurnal Anda. Anda masih dapat mengetik alamat di bawah.

journal.window.network.reach.host.address.apply.label = terapkan

journal.window.network.reach.host.address.clear.label = bersihkan

journal.window.network.reach.host.address.disclosure = gunakan alamat lain

journal.window.network.reach.host.address.note = dapat berupa alamat di jaringan Anda sendiri, VPN Anda, atau alamat publik yang Anda siapkan sendiri, misalnya dengan meneruskan port di router Anda.

journal.window.network.reach.selector.hint = pilihan Anda, ganti kapan saja. dengan pilihan mana pun, data yang disinkronkan dienkripsi ujung ke ujung dan hanya perangkat Anda yang dapat membacanya.

journal.window.network.reach.selector.title = cara perangkat Anda terhubung ke jurnal Anda

journal.window.network.reach.spl.active.body = perangkat Anda terhubung ke jurnal Anda melalui internet, di mana pun Anda berada.

journal.window.network.reach.spl.connecting.note = jurnal Anda sedang berusaha terhubung. ini biasanya cepat.

journal.window.network.reach.spl.manage.label = kelola jaringan pribadi Anda di portal layanan →

journal.window.network.reach.spl.trust.line = koneksi dienkripsi ujung ke ujung. { $company } dan Cloudflare dapat melihat kapan perangkat Anda dan jurnal Anda terhubung serta seberapa banyak data yang lewat, dan tidak melihat apa pun di dalamnya.

journal.window.network.reach.vpn.candidate.label = alamat VPN

journal.window.network.reach.vpn.use.this = gunakan ini

journal.window.network.section.heading.devices = perangkat

journal.window.network.spl.not.enrolled.repair.cta = selesaikan penyiapan jaringan pribadi

journal.window.network.status.checking = memeriksa jurnal Anda…

journal.window.network.status.direct.closed = jurnal Anda tertutup untuk perangkat di jaringan Anda.

journal.window.network.status.direct.online = jurnal Anda dapat dijangkau di jaringan Anda.

journal.window.network.status.direct.online.vpn = jurnal Anda dapat dijangkau di jaringan Anda dan melalui VPN Anda.

journal.window.network.status.lan.unreachable = jurnal Anda berjalan, tetapi perangkat belum dapat menjangkaunya untuk pemasangan.

journal.window.network.status.offline = tidak dapat terhubung ke jurnal Anda saat ini.

journal.window.network.status.reconnecting = menghubungkan kembali ke jurnal Anda…

journal.window.network.status.spl.finishing.setup = menyelesaikan penyiapan dengan jaringan pribadi Anda…

journal.window.network.status.spl.not.enrolled = jaringan pribadi Anda belum disiapkan. perangkat tidak dapat terhubung dari luar.

journal.window.network.status.spl.offline = jurnal Anda tidak terhubung ke jaringan saat ini. perangkat tidak dapat terhubung dari luar. di Wi-Fi yang sama dengan jurnal Anda, perangkat tetap berfungsi.

journal.window.network.status.spl.online = jurnal Anda dapat dijangkau dari mana saja.

journal.window.network.status.text.checking.your.journal = memeriksa jurnal Anda…

journal.window.network.status.text.continue.to.approve = lanjutkan untuk menyetujui →

journal.window.network.status.text.couldn.t.copy.journal.id = tidak dapat menyalin ID jurnal

journal.window.network.status.text.journal.id.copied = ID jurnal disalin

journal.window.network.status.text.open.the.services.portal = buka portal layanan

journal.window.network.status.text.time.unavailable = waktu tidak tersedia

journal.window.network.status.text.try.again = coba lagi

journal.window.network.success.done = selesai

journal.window.network.success.heading.unnamed = perangkat baru sekarang dapat terhubung ke jurnal Anda

journal.window.network.success.remove.fail = tidak dapat melepaskan pemasangan perangkat ini. coba lagi, atau lepaskan pemasangannya di bagian perangkat.

journal.window.network.success.remove.label = lepaskan pemasangan perangkat ini

journal.window.network.success.removed = pemasangan dilepaskan. perangkat tidak dapat terhubung ke jurnal Anda sampai dipasangkan lagi.

journal.window.network.success.verify.note = di perangkat itu, pastikan tanda yang sama ditampilkan, lalu jawab di sana. bukan Anda yang memasangkannya?

journal.window.network.success.verify.note.anywhere = di perangkat itu, pastikan tanda yang sama ditampilkan, lalu jawab di sana. perangkat itu dapat terhubung ke jurnal Anda dari mana saja. bukan Anda yang memasangkannya?

journal.window.network.success.verify.note.this.computer = jika aplikasi solstone bertanya, pastikan tanda yang sama ditampilkan, lalu jawab di sana. bukan Anda yang memasangkannya?

journal.window.network.text.loading.network = memuat jaringan…

journal.window.network.this.computer.app.finds = jika aplikasi solstone di komputer ini belum dipasangkan, aplikasi dapat menemukan sendiri jurnal Anda: buka aplikasinya lalu pilih "hubungkan ke jurnal Anda". untuk menggunakan tautan sebagai gantinya:

journal.window.network.this.computer.step.one = salin tautan pemasangan di bawah dan buka di browser di komputer ini

journal.window.network.title.pair.qr = QR pemasangan

journal.window.network.unpair.action = lepaskan pemasangan perangkat

journal.window.network.unpair.body = perangkat ini langsung kehilangan akses, dan sinkronisasi perpustakaan foto atau notifikasi untuk perangkat ini berhenti sampai Anda memasangkannya lagi. apa pun di perangkat yang belum masuk ke jurnal Anda tetap hanya ada di perangkat itu. kenangan yang sudah ada di jurnal Anda tetap aman.

journal.window.network.unpair.body.named = { $device_name } langsung kehilangan akses, dan sinkronisasi perpustakaan foto atau notifikasi untuk perangkat ini berhenti sampai Anda memasangkannya lagi. apa pun di perangkat yang belum masuk ke jurnal Anda tetap hanya ada di perangkat itu. kenangan yang sudah ada di jurnal Anda tetap aman.

journal.window.network.unpair.cancel = tetap dipasangkan

journal.window.network.unpair.named.device = lepaskan pemasangan '{ $device_name }'?

journal.window.network.unpair.unnamed.device = lepaskan pemasangan 'perangkat ini'?

journal.window.network.visible.text.connection = koneksi

journal.window.network.visible.text.delivery.detail = detail pengiriman

journal.window.network.visible.text.device.details.haven.t.been.shared = detail perangkat belum dibagikan.

journal.window.network.visible.text.device.id = ID perangkat

journal.window.network.visible.text.journal = Anda

journal.window.network.visible.text.last.added = terakhir menambahkan data

journal.window.network.visible.text.last.check.in = kontak terakhir

journal.window.network.visible.text.last.journal.segment = segmen jurnal terakhir

journal.window.network.visible.text.leave.blank.to.use.the.device = biarkan kosong untuk menggunakan nama yang dilaporkan perangkat saat tersedia.

journal.window.network.visible.text.loading.devices = memuat perangkat…

journal.window.network.visible.text.mark = tanda

journal.window.network.visible.text.still.working = masih diproses…

journal.window.network.visible.text.unavailable = tidak tersedia

journal.window.network.visible.text.use.this = gunakan ini

journal.window.network.visible.text.your = jurnal

journal.window.network.window.closed.button = waktu pemasangan sudah habis. buka yang baru

journal.window.network.window.explanation.a.device.can.add.material.without = perangkat dapat menambahkan materi tanpa melakukan kontak lagi, sehingga keduanya dapat berbeda.

journal.window.network.window.explanation.couldn.t.confirm.the.save.check = tidak dapat mengonfirmasi penyimpanan. periksa nama saat ini sebelum mencoba lagi.

journal.window.network.window.explanation.couldn.t.finish.setting.up.your = tidak dapat menyelesaikan penyiapan jaringan pribadi Anda.

journal.window.network.window.explanation.couldn.t.finish.that.request = tidak dapat menyelesaikan permintaan itu.

journal.window.network.window.explanation.couldn.t.turn.off.your.private = tidak dapat menonaktifkan jaringan pribadi Anda.

journal.window.network.window.explanation.link.pairing.link.clipboard.write.failed = link: penulisan tautan pemasangan ke papan klip gagal

journal.window.network.window.explanation.private.network.isn.t.on.yet = jaringan pribadi belum aktif

journal.window.network.window.explanation.timed.out.waiting.for.your.private = waktu habis saat menunggu jaringan pribadi Anda.

journal.window.network.window.explanation.use.a.shorter.name.without.control = gunakan nama yang lebih pendek tanpa karakter kontrol.

journal.window.network.window.explanation.your.private.network.is.off = jaringan pribadi Anda nonaktif.

journal.window.network.window.explanation.your.private.network.is.on = jaringan pribadi Anda aktif.

journal.window.network.window.explanation.your.private.network.needs.setting.up = jaringan pribadi Anda perlu disiapkan ulang.

journal.window.network.window.state.text.another.journal = jurnal lain

journal.window.network.window.state.text.app = aplikasi

journal.window.network.window.state.text.app.version = versi aplikasi

journal.window.network.window.state.text.device.type = jenis perangkat

journal.window.network.window.state.text.failed.to.unpair = tidak dapat melepaskan pemasangan perangkat ini

journal.window.network.window.state.text.nothing.yet = belum ada

journal.window.network.window.state.text.platform = platform

journal.window.network.window.state.text.reported.name = nama yang dilaporkan

journal.window.network.window.state.text.setting.up.your.private.network = menyiapkan jaringan pribadi Anda…

journal.window.network.window.state.text.this.device = perangkat ini

journal.window.stored.attachment.entry.numbered.audio = { $title } (rekaman { $index })

journal.window.stored.attachment.entry.numbered.pdf = { $title } (PDF { $index })

journal.window.stored.attachment.entry.numbered.video = { $title } (video { $index })

journal.window.stored.body.summary.activities.no.facet = { $quantity ->
       *[other] { $count } olahraga, malam tidur, dan sesi kesadaran tidak tercantum di tampilan aktivitas, karena bagian jurnal tersebut tidak memiliki faset.
    }

journal.window.stored.body.summary.activities.refreshed = { $quantity ->
       *[other] { $count } olahraga, malam tidur, dan sesi kesadaran berubah waktu atau jenisnya dalam impor ini, dan kini menampilkan yang baru.
    }

journal.window.stored.body.summary.activities.refused = Beberapa olahraga, malam tidur, atau sesi kesadaran tidak dapat ditampilkan di { $facets }. Impor berikutnya akan mencoba lagi.

journal.window.stored.body.summary.activities.shown = { $quantity ->
       *[other] { $count } olahraga, malam tidur, dan sesi kesadaran kini ditampilkan pada harinya masing-masing.
    }

journal.window.stored.body.summary.counts.base = { $written } ditulis, { $unchanged } tidak berubah, { $unreadable } tidak dapat dibaca dan dibiarkan.

journal.window.stored.body.summary.counts.stayed = { $written } ditulis, { $unchanged } tidak berubah, { $stayed_deleted } tetap dihapus, { $unreadable } tidak dapat dibaca dan dibiarkan.

journal.window.stored.body.summary.deferred = { $quantity ->
       *[other] { $source } memindahkan { $count } entri melewati tengah malam; jurnal Anda mempertahankan waktu yang pertama kali disimpan.
    }

journal.window.stored.body.summary.earlier.waiting = { $quantity ->
       *[other] { $count } olahraga Strava sebelumnya belum dapat diperbarui, sehingga dapat muncul dua kali di samping yang ditambahkan impor ini sampai diperbarui.
    }

journal.window.stored.body.summary.entries.stayed.deleted = { $quantity ->
       *[other] { $count } entri tidak ditambahkan, karena Anda telah menghapus bagian jurnal tempatnya berada.
    }

journal.window.stored.body.summary.facet.chosen = entri baru dikelompokkan di faset { $facet }.

journal.window.stored.body.summary.facet.none = tidak ada faset yang dipilih untuk impor ini. entri tanpa faset dapat dibaca oleh agen yang dapat membaca seluruh jurnal Anda, dan tidak oleh agen yang dibatasi ke faset pilihan.

journal.window.stored.body.summary.facets.another = faset lain

journal.window.stored.body.summary.facets.earlier.only = pengelompokan sebelumnya

journal.window.stored.body.summary.facets.many = faset { $rest } dan { $last } Anda

journal.window.stored.body.summary.facets.one = faset { $facet } Anda

journal.window.stored.body.summary.facets.with.earlier = { $named } dan pengelompokan sebelumnya

journal.window.stored.body.summary.heading = # impor { $source }

journal.window.stored.body.summary.held.back.reading = { $quantity ->
       *[other] { $count } pengukuran tidak ditambahkan, karena bagian jurnal tempatnya berada tidak dapat dibaca.
    }

journal.window.stored.body.summary.hole.converging = - { $endpoint }, { $place }: berubah di Oura sejak itu, dan jurnal belum selesai memindahkannya ke waktu barunya; impor yang meminta tanggal ini lagi akan menyelesaikannya

journal.window.stored.body.summary.hole.deferred = - { $endpoint }, { $place }: Oura memindahkan ini melewati tengah malam; jurnal Anda mempertahankan waktu yang pertama kali disimpan

journal.window.stored.body.summary.hole.held.back = - { $endpoint }, { $place }: belum ditambahkan: mungkin sudah ada di bagian jurnal yang tidak dapat dibaca; impor yang meminta tanggal ini lagi akan mencoba lagi

journal.window.stored.body.summary.hole.moved.far = - { $endpoint }, { $place }: Oura memindahkan ini lebih dari satu hari; jurnal Anda mempertahankannya di tempat pertama kali disimpan

journal.window.stored.body.summary.hole.record.refused = - { $endpoint }, { $place }: tidak dapat ditampilkan pada harinya; impor yang meminta tanggal ini lagi akan mencoba lagi

journal.window.stored.body.summary.hole.unreadable = - { $endpoint }, { $place }: bagian jurnal tempat item ini berada tidak dapat dibaca; impor yang meminta tanggal ini lagi akan mencoba lagi

journal.window.stored.body.summary.joined.hidden = { $quantity ->
       *[other] { $count } item bergabung dengan olahraga yang Anda sembunyikan, sehingga juga disembunyikan.
    }

journal.window.stored.body.summary.kept.facet = { $quantity ->
       *[other] { $count } bagian dari jurnal Anda sudah memiliki faset dari impor sebelumnya, sehingga apa yang ditambahkan impor ini juga dapat dibaca di faset tersebut.
    }

journal.window.stored.body.summary.kept.unfiled = sebagian entri sebelumnya tetap tanpa faset. hanya agen yang dapat membaca seluruh jurnal Anda yang dapat membacanya.

journal.window.stored.body.summary.listed.moved = { $quantity ->
       *[other] { $count } item yang sudah tercantum di tampilan aktivitas dipindahkan ke faset impor ini, dari { $facets }.
    }

journal.window.stored.body.summary.listed.over.none.none.shown = { $quantity ->
       *[other] tidak ada item yang sudah tercantum yang dipindahkan: { $count } item tadinya akan dipindahkan, dan tidak ada yang ditampilkan kepada Anda.
    }

journal.window.stored.body.summary.listed.over.none.shown = { $quantity ->
       *[other] tidak ada item yang sudah tercantum yang dipindahkan: { $count } item tadinya akan dipindahkan, dan Anda diberi tahu { $shown }.
    }

journal.window.stored.body.summary.listed.over.some.none.shown = { $quantity ->
       *[other] sisa item yang sudah tercantum tetap di tempatnya: { $count } item tadinya akan dipindahkan seluruhnya, dan tidak ada yang ditampilkan kepada Anda.
    }

journal.window.stored.body.summary.listed.over.some.shown = { $quantity ->
       *[other] sisa item yang sudah tercantum tetap di tempatnya: { $count } item tadinya akan dipindahkan seluruhnya, dan Anda diberi tahu { $shown }.
    }

journal.window.stored.body.summary.metric.daily.activity = aktivitas harian

journal.window.stored.body.summary.metric.daily.cardiovascular.age = usia kardiovaskular

journal.window.stored.body.summary.metric.daily.readiness = kesiapan

journal.window.stored.body.summary.metric.daily.resilience = ketahanan

journal.window.stored.body.summary.metric.daily.sleep = skor tidur

journal.window.stored.body.summary.metric.daily.spo2 = oksigen darah

journal.window.stored.body.summary.metric.daily.stress = stres

journal.window.stored.body.summary.metric.heartrate = detak jantung

journal.window.stored.body.summary.metric.rest.mode.period = periode istirahat

journal.window.stored.body.summary.metric.ring.configuration = detail cincin

journal.window.stored.body.summary.metric.session = sesi

journal.window.stored.body.summary.metric.sleep.time = saran waktu tidur

journal.window.stored.body.summary.metric.tags = tag

journal.window.stored.body.summary.metric.vo2.max = VO2 max

journal.window.stored.body.summary.metric.workout = olahraga

journal.window.stored.body.summary.moved = { $quantity ->
       *[other] { $source } sejak itu mengubah waktu { $count } entri; jurnal kini menampilkannya pada waktu yang baru.
    }

journal.window.stored.body.summary.moved.far = { $quantity ->
       *[other] { $source } memindahkan { $count } entri lebih dari satu hari; jurnal Anda mempertahankannya di tempat pertama kali disimpan.
    }

journal.window.stored.body.summary.oura.days.heartrate = { $from } hingga { $to }

journal.window.stored.body.summary.oura.days.other = hari Oura { $from } hingga { $to }

journal.window.stored.body.summary.oura.empty = - { $endpoint }: kosong: tidak ada apa-apa untuk { $days }

journal.window.stored.body.summary.oura.failed = - { $endpoint }: gagal: { $error }

journal.window.stored.body.summary.oura.failed.part.way = - { $endpoint }: gagal di tengah proses: dibaca penuh hingga { $through }, lalu { $error }

journal.window.stored.body.summary.oura.read.entries = { $quantity ->
       *[other] - { $endpoint }: dibaca: { $count } entri untuk { $days }
    }

journal.window.stored.body.summary.oura.read.heartrate = { $quantity ->
       *[other] - { $endpoint }: dibaca: { $count } pengukuran untuk { $days }
    }

journal.window.stored.body.summary.oura.refusal.documented = ini memerlukan izin "{ $scope }"; untuk mengimpornya, hubungkan Oura lagi dan berikan izinnya

journal.window.stored.body.summary.oura.refusal.named = Oura menyatakan ini memerlukan izin { $scopes }; untuk mengimpornya, hubungkan Oura lagi dan berikan izinnya

journal.window.stored.body.summary.oura.refusal.not.named = Oura tidak menyebutkan izin yang diperlukan

journal.window.stored.body.summary.oura.refusal.said = Oura mengatakan: { $detail }

journal.window.stored.body.summary.oura.refused = - { $endpoint }: ditolak: { $why }

journal.window.stored.body.summary.oura.refused.part.way = - { $endpoint }: ditolak di tengah proses: dibaca penuh hingga { $through }, lalu { $why }

journal.window.stored.body.summary.oura.through.day = hari Oura { $day }

journal.window.stored.body.summary.overlapping.nights = { $count } malam dari Oura dalam impor ini tumpang tindih dengan malam lain. masing-masing disimpan seperti yang diberikan Oura, jadi jika Oura mencatat malam yang berubah sebagai malam baru, keduanya ditampilkan.

journal.window.stored.body.summary.placed.zone = Hari dan waktu ditempatkan menggunakan { $zone }.

journal.window.stored.body.summary.refiled = { $quantity ->
       *[other] { $count } bagian dari jurnal Anda sudah menyimpan item, dan sekarang item tersebut dikelompokkan di faset ini, bukan faset sebelumnya.
    }

journal.window.stored.body.summary.replaced = Impor ini digantikan oleh impor berikutnya sebelum selesai.

journal.window.stored.body.summary.retained.revisions = { $quantity ->
       *[other] { $count } entri yang diperbarui tetap berada di { $facets }, tempat sebelumnya dikelompokkan.
    }

journal.window.stored.body.summary.retained.unfiled = { $quantity ->
       *[other] { $count } entri yang diperbarui tetap tanpa faset.
    }

journal.window.stored.body.summary.section.couldnt.be.read = ## tidak dapat dibaca

journal.window.stored.body.summary.section.from.oura = ## Dari Oura

journal.window.stored.body.summary.section.held.back = ## Ditahan

journal.window.stored.body.summary.section.held.back.intro = Belum ditambahkan: masing-masing mungkin sudah ada di bagian jurnal yang tidak dapat dibaca. Impor berikutnya akan mencoba lagi.

journal.window.stored.body.summary.section.not.read = ## tidak dibaca

journal.window.stored.body.summary.section.not.saved.yet = ## belum disimpan

journal.window.stored.body.summary.section.not.written.in.full = ## Tidak ditulis seluruhnya

journal.window.stored.body.summary.section.not.written.in.full.intro = Oura menjawab untuk item ini, dan jurnal tidak dapat menulis seluruhnya.

journal.window.stored.body.summary.section.read = ## dibaca

journal.window.stored.body.summary.split.rows = { $quantity ->
       *[other] { $count } entri baru disimpan terpisah dari entri sebelumnya dalam rentang waktu yang sama, sehingga masing-masing mempertahankan fasetnya sendiri.
    }

journal.window.stored.body.summary.stage.end.before.start = berakhir sebelum dimulai

journal.window.stored.body.summary.stage.row.too.large = terlalu besar untuk disimpan

journal.window.stored.body.summary.stage.span.too.long = mencakup rentang waktu yang terlalu panjang

journal.window.stored.body.summary.stage.time = tidak ada waktu yang dapat dibaca jurnal

journal.window.stored.body.summary.stage.type = tidak ada jenis yang dapat dibaca jurnal

journal.window.stored.body.summary.strava.added.and.updated = { $quantity ->
       *[other] { $added }, { $updated } olahraga berubah sejak impor terakhir dan diperbarui.
    }

journal.window.stored.body.summary.strava.added.count = { $quantity ->
       *[other] { $count } olahraga ditambahkan
    }

journal.window.stored.body.summary.strava.added.none = tidak ada olahraga baru.

journal.window.stored.body.summary.strava.added.only = { $quantity ->
       *[other] { $count } olahraga ditambahkan.
    }

journal.window.stored.body.summary.strava.conversion.moves.open = { $quantity ->
       *[other] { $count } item belum selesai dipindahkan. jurnal Anda akan mencoba lagi saat dimulai berikutnya, dan Anda dapat mengeditnya setelah itu.
    }

journal.window.stored.body.summary.strava.conversion.no.workout = { $quantity ->
       *[other] { $count } item sebelumnya tidak diubah karena jurnal Anda tidak dapat memastikan item tersebut milik olahraga yang mana.
    }

journal.window.stored.body.summary.strava.conversion.waiting = sebagian olahraga sebelumnya belum dapat diperbarui. jurnal Anda akan mencoba lagi saat dimulai berikutnya.

journal.window.stored.body.summary.strava.facet.chosen = Anda memilih faset { $facet } untuk impor ini.

journal.window.stored.body.summary.strava.facet.chosen.none = Anda memilih tanpa faset untuk impor ini: olahraga tanpa faset tidak tercantum di tampilan aktivitas, tidak ada orang atau hal yang diambil darinya, dan agen yang dibatasi ke beberapa faset tidak akan melihatnya. pencarian dan tampilan data tubuh tetap menampilkannya.

journal.window.stored.body.summary.strava.facet.default = olahraga baru dikelompokkan di faset { $facet }, yang Anda pilih untuk impor Strava.

journal.window.stored.body.summary.strava.facet.unset = olahraga baru tidak memiliki faset, karena tidak ada yang dipilih untuk impor ini dan tidak ada yang diatur untuk impor Strava, atau yang diatur sedang dijeda atau sudah hilang: olahraga tanpa faset tidak tercantum di tampilan aktivitas, tidak ada orang atau hal yang diambil darinya, dan agen yang dibatasi ke beberapa faset tidak akan melihatnya. pencarian dan tampilan data tubuh tetap menampilkannya.

journal.window.stored.body.summary.strava.filed = { $quantity ->
       *[other] { $count } olahraga kini dikelompokkan di { $facet }.
    }

journal.window.stored.body.summary.strava.filed.one.moved = 1 olahraga kini dikelompokkan di { $facet }. olahraga ini dipindahkan dari faset lain.

journal.window.stored.body.summary.strava.filed.some.moved = { $quantity ->
       *[other] { $count } olahraga kini dikelompokkan di { $facet }. { $moved } di antaranya dipindahkan dari faset lain.
    }

journal.window.stored.body.summary.strava.kept.filed = { $quantity ->
       *[other] { $count } olahraga tetap di { $facet }, tempat sebelumnya dikelompokkan.
    }

journal.window.stored.body.summary.strava.kept.sensed = { $quantity ->
       *[other] { $count } olahraga dibiarkan di tempatnya, karena sudah tercantum di tampilan aktivitas.
    }

journal.window.stored.body.summary.strava.kept.unfiled = { $quantity ->
       *[other] { $count } olahraga tetap tanpa faset.
    }

journal.window.stored.body.summary.strava.kept.unreadable = { $quantity ->
       *[other] { $count } olahraga dibiarkan di tempatnya, karena jurnal Anda tidak dapat membaca yang tercantum di tampilan aktivitas pada harinya. mengimpor lagi akan mencoba sekali lagi.
    }

journal.window.stored.body.summary.strava.listed.moved = { $quantity ->
       *[other] { $count } olahraga dipindahkan ke faset impor ini, dari { $facets }.
    }

journal.window.stored.body.summary.strava.listed.over.none.shown = { $quantity ->
       *[other] tidak ada yang sudah dikelompokkan yang dipindahkan: { $count } olahraga tadinya akan dipindahkan, dan tidak ada yang ditampilkan kepada Anda.
    }

journal.window.stored.body.summary.strava.listed.over.shown = { $quantity ->
       *[other] tidak ada yang sudah dikelompokkan yang dipindahkan: { $count } olahraga tadinya akan dipindahkan, dan Anda diberi tahu { $shown }.
    }

journal.window.stored.body.summary.strava.names.cached = { $quantity ->
       *[other] kata-kata dari { $count } olahraga sudah dibaca pada impor sebelumnya.
    }

journal.window.stored.body.summary.strava.names.created = { $quantity ->
       *[other] { $count } orang atau benda ditambahkan dari olahraga Anda.
    }

journal.window.stored.body.summary.strava.names.elsewhere = { $quantity ->
       *[other] kata-kata dari { $count } olahraga tidak dibaca, karena impor lain sedang membaca kata-kata olahraga saat ini. akan dibaca saat Anda mengimpor lagi.
    }

journal.window.stored.body.summary.strava.names.failed = { $quantity ->
       *[other] { $count } olahraga tidak dapat dibaca, dan mengimpor lagi akan mencoba sekali lagi.
    }

journal.window.stored.body.summary.strava.names.none.created = tidak ada orang atau benda yang ditambahkan kali ini.

journal.window.stored.body.summary.strava.names.promotion.unavailable = tidak ada orang atau benda yang dapat ditambahkan kali ini, karena jurnal Anda tidak dapat membaca faset Anda. mengimpor lagi akan mencoba sekali lagi.

journal.window.stored.body.summary.strava.names.read = { $quantity ->
       *[other] kata-kata dari { $count } olahraga dibaca untuk mencari orang dan perlengkapan yang disebutkan.
    }

journal.window.stored.body.summary.strava.names.set.aside = { $quantity ->
       *[other] kata-kata dari { $count } olahraga tidak dibaca, karena dikelompokkan di faset yang dijeda atau sudah hilang. akan dibaca setelah faset itu aktif lagi, atau impor mengelompokkannya di faset lain.
    }

journal.window.stored.body.summary.strava.names.store.unavailable = jurnal Anda tidak dapat membuka atau menyimpan apa yang dicatatnya dari olahraga Anda, sehingga tidak semua orang atau perlengkapan di dalamnya dibaca atau ditambahkan kali ini. mengimpor lagi akan mencoba sekali lagi.

journal.window.stored.body.summary.strava.names.waiting.lane = { $quantity ->
       *[other] kata-kata dari { $count } olahraga tidak dibaca kali ini: belum ada pemikiran disiapkan yang boleh membacanya, sehingga akan dibaca setelah pemikiran disiapkan dan Anda mengimpor lagi.
    }

journal.window.stored.body.summary.strava.names.waiting.no.condition = { $quantity ->
       *[other] kata-kata dari { $count } olahraga tidak dibaca kali ini: jurnal Anda menunggu periode pemrosesan, dan belum ada yang diatur, sehingga akan dibaca setelah diatur dan Anda mengimpor lagi.
    }

journal.window.stored.body.summary.strava.names.waiting.settings = { $quantity ->
       *[other] kata-kata dari { $count } olahraga tidak dibaca kali ini: pengaturan jurnal Anda tidak dapat dibaca, sehingga akan dibaca saat Anda mengimpor lagi.
    }

journal.window.stored.body.summary.strava.names.waiting.stopped = { $quantity ->
       *[other] kata-kata dari { $count } olahraga tidak dibaca kali ini: akan dibaca saat Anda mengimpor lagi.
    }

journal.window.stored.body.summary.strava.names.waiting.window = { $quantity ->
       *[other] kata-kata dari { $count } olahraga tidak dibaca kali ini: kata-kata tersebut dibaca saat Anda mengimpor selama periode pemrosesan Anda.
    }

journal.window.stored.body.summary.strava.records.no.facet = { $quantity ->
       *[other] { $count } olahraga tidak memiliki faset, sehingga tidak tercantum di tampilan aktivitas.
    }

journal.window.stored.body.summary.strava.records.refused = tidak semua olahraga dapat dicantumkan di tampilan aktivitas kali ini. mengimpor lagi akan mencoba sekali lagi.

journal.window.stored.body.summary.strava.records.written = { $quantity ->
       *[other] { $count } olahraga baru tercantum di tampilan aktivitas untuk harinya masing-masing.
    }

journal.window.stored.body.summary.strava.replaced = { $quantity ->
       *[other] { $count } olahraga ditempatkan kembali pada waktu yang tepat, setelah versi jurnal Anda sebelumnya menempatkannya pada waktu yang salah.
    }

journal.window.stored.body.summary.strava.section.activities = ## aktivitas

journal.window.stored.body.summary.strava.section.facet = ## faset

journal.window.stored.body.summary.strava.section.people.and.gear = ## orang dan perlengkapan

journal.window.stored.body.summary.strava.updated.only = { $quantity ->
       *[other] tidak ada olahraga baru, { $updated } olahraga berubah sejak impor terakhir dan diperbarui.
    }

journal.window.stored.body.summary.took.facet = { $quantity ->
       *[other] { $count } bagian dari jurnal Anda masing-masing mengambil faset dari entri yang dipindahkan Oura ke dalamnya, sehingga isinya dapat dibaca di faset tersebut.
    }

journal.window.stored.body.summary.unsure.bullet = { $quantity ->
       *[other] - { $endpoint }: { $count } tidak ditambahkan; jurnal tidak dapat memastikan apakah termasuk data yang Anda hapus dari { $days }
    }

journal.window.stored.body.summary.windows.count = { $quantity ->
       *[other] { $count } bagian dari jurnal Anda
    }

journal.window.stored.daylio.activities.line = aktivitas di { $daylio } · { $activities }

journal.window.stored.daylio.field = { $name }: { $value }

journal.window.stored.daylio.mood.line = suasana hati di { $daylio } · { $mood }

journal.window.stored.document.calls.count = { $quantity ->
       *[other] { $count } panggilan model
    }

journal.window.stored.document.date = **Tanggal:** { $date } ({ $source })

journal.window.stored.document.engine.unknown = tidak diketahui

journal.window.stored.document.extraction = **Ekstraksi:** { $engine } — { $text_layer } lapisan teks, { $model_extracted } diekstrak model, { $unavailable } tidak tersedia dari { $pages }; { $image_described } gambar dideskripsikan; { $model_calls }

journal.window.stored.document.extraction.recognized = **Ekstraksi:** { $engine } — { $text_layer } lapisan teks, { $recognized } teks dikenali, { $model_extracted } diekstrak model, { $unavailable } tidak tersedia dari { $pages }; { $image_described } gambar dideskripsikan; { $model_calls }

journal.window.stored.document.marker.image.description = > [deskripsi gambar — dibuat oleh model]

journal.window.stored.document.marker.image.description.raster = > [deskripsi gambar — dibuat oleh model; asli: { $path }]

journal.window.stored.document.marker.image.description.unavailable.no.raster = > [deskripsi gambar tidak tersedia — { $reason }; gambar halaman tidak dapat dibuat]

journal.window.stored.document.marker.image.description.unavailable.raster = > [deskripsi gambar tidak tersedia — { $reason }; gambar halaman disimpan di { $path }]

journal.window.stored.document.marker.image.description.unavailable.stripped = > [deskripsi gambar tidak tersedia — { $reason }]

journal.window.stored.document.marker.model.extracted = > [diekstrak model dari gambar halaman — mungkin berisi kesalahan]

journal.window.stored.document.marker.model.extracted.raster = > [diekstrak model dari gambar halaman — mungkin berisi kesalahan; asli: { $path }]

journal.window.stored.document.marker.page.text.unavailable.no.raster = > [teks halaman tidak tersedia — { $reason }; gambar halaman tidak dapat dibuat]

journal.window.stored.document.marker.page.text.unavailable.raster = > [teks halaman tidak tersedia — { $reason }; gambar halaman disimpan di { $path }]

journal.window.stored.document.marker.page.text.unavailable.stripped = > [teks halaman tidak tersedia — { $reason }]

journal.window.stored.document.page.heading = ## Halaman { $page }

journal.window.stored.document.pages = **Halaman:** { $count }

journal.window.stored.document.pages.count = { $quantity ->
       *[other] { $count } halaman
    }

journal.window.stored.document.type = **Jenis:** Dokumen

journal.window.stored.document.worker.warnings = **Peringatan proses pekerja:**

journal.window.stored.event.all.day.multi = { $quantity ->
       *[other] **{ $date }** ({ $days } hari)
    }

journal.window.stored.event.all.day.single = **{ $date }** (seharian)

journal.window.stored.event.preview.all.day = sepanjang hari

journal.window.stored.event.preview.days = { $quantity ->
       *[other] { $days } hari
    }

journal.window.stored.event.repeats = Berulang: { $rule }

journal.window.stored.event.rrule.count = { $quantity ->
       *[other] { $base }, { $count } kali
    }

journal.window.stored.event.rrule.daily = harian

journal.window.stored.event.rrule.every.days = Setiap { $interval } hari

journal.window.stored.event.rrule.every.months = Setiap { $interval } bulan

journal.window.stored.event.rrule.every.weeks = Setiap { $interval } minggu

journal.window.stored.event.rrule.every.years = Setiap { $interval } tahun

journal.window.stored.event.rrule.in.months = { $base } pada bulan { $months }

journal.window.stored.event.rrule.month.apr = Apr

journal.window.stored.event.rrule.month.aug = Agu

journal.window.stored.event.rrule.month.dec = Des

journal.window.stored.event.rrule.month.feb = Feb

journal.window.stored.event.rrule.month.jan = Jan

journal.window.stored.event.rrule.month.jul = Jul

journal.window.stored.event.rrule.month.jun = Jun

journal.window.stored.event.rrule.month.mar = Mar

journal.window.stored.event.rrule.month.may = Mei

journal.window.stored.event.rrule.month.nov = Nov

journal.window.stored.event.rrule.month.oct = Okt

journal.window.stored.event.rrule.month.sep = Sep

journal.window.stored.event.rrule.monthly = Bulanan

journal.window.stored.event.rrule.nth.fri = { $position ->
        [first] Jumat pertama
        [second] Jumat kedua
        [third] Jumat ketiga
        [fourth] Jumat keempat
        [fifth] Jumat kelima
       *[last] Jumat terakhir
    }

journal.window.stored.event.rrule.nth.mon = { $position ->
        [first] Senin pertama
        [second] Senin kedua
        [third] Senin ketiga
        [fourth] Senin keempat
        [fifth] Senin kelima
       *[last] Senin terakhir
    }

journal.window.stored.event.rrule.nth.sat = { $position ->
        [first] Sabtu pertama
        [second] Sabtu kedua
        [third] Sabtu ketiga
        [fourth] Sabtu keempat
        [fifth] Sabtu kelima
       *[last] Sabtu terakhir
    }

journal.window.stored.event.rrule.nth.sun = { $position ->
        [first] hari Minggu pertama
        [second] hari Minggu kedua
        [third] hari Minggu ketiga
        [fourth] hari Minggu keempat
        [fifth] hari Minggu kelima
       *[last] hari Minggu terakhir
    }

journal.window.stored.event.rrule.nth.thu = { $position ->
        [first] Kamis pertama
        [second] Kamis kedua
        [third] Kamis ketiga
        [fourth] Kamis keempat
        [fifth] Kamis kelima
       *[last] Kamis terakhir
    }

journal.window.stored.event.rrule.nth.tue = { $position ->
        [first] Selasa pertama
        [second] Selasa kedua
        [third] Selasa ketiga
        [fourth] Selasa keempat
        [fifth] Selasa kelima
       *[last] Selasa terakhir
    }

journal.window.stored.event.rrule.nth.wed = { $position ->
        [first] Rabu pertama
        [second] Rabu kedua
        [third] Rabu ketiga
        [fourth] Rabu keempat
        [fifth] Rabu kelima
       *[last] Rabu terakhir
    }

journal.window.stored.event.rrule.on.days = { $base } pada hari { $days }

journal.window.stored.event.rrule.on.monthday = { $base } pada tanggal { $days }

journal.window.stored.event.rrule.on.nth = { $base } pada { $days }

journal.window.stored.event.rrule.until = { $base }, hingga { $until }

journal.window.stored.event.rrule.weekday.fri = Jum

journal.window.stored.event.rrule.weekday.mon = Sen

journal.window.stored.event.rrule.weekday.sat = Sab

journal.window.stored.event.rrule.weekday.sun = Min

journal.window.stored.event.rrule.weekday.thu = Kam

journal.window.stored.event.rrule.weekday.tue = Sel

journal.window.stored.event.rrule.weekday.wed = Rab

journal.window.stored.event.rrule.weekly = mingguan

journal.window.stored.event.rrule.yearly = Tahunan

journal.window.stored.event.timed.duration = **{ $when }** ({ $minutes } mnt)

journal.window.stored.event.where = Lokasi: { $location }

journal.window.stored.event.with = Bersama: { $names }

journal.window.stored.evernote.attachment.missing = ada lampiran yang tidak ada di ekspor ini.

journal.window.stored.evernote.attachment.oversized = ada lampiran yang lebih dari 25 MB, sehingga tidak disertakan.

journal.window.stored.evernote.attachment.unmatched = ada lampiran yang tidak cocok dengan catatan ini, sehingga tidak disertakan.

journal.window.stored.evernote.author = penulis: { $author }

journal.window.stored.evernote.encrypted = sebagian catatan ini dienkripsi di Evernote. bagian tersebut tidak diimpor.

journal.window.stored.evernote.tags = tag: { $tags }

journal.window.stored.evernote.task.due = { $title }, tenggat { $due }

journal.window.stored.evernote.url = URL: { $url }

journal.window.stored.image.caption = **Keterangan:**

journal.window.stored.image.date = **Tanggal:** { $date }

journal.window.stored.image.description.header = > [deskripsi gambar — dihasilkan oleh model]

journal.window.stored.image.description.unavailable = > tidak tersedia — { $reason }

journal.window.stored.image.dimensions = **Dimensi:** { $width }×{ $height }

journal.window.stored.image.entry.numbered = { $title } (foto { $index })

journal.window.stored.image.entry.untitled = { $source } · { $date }

journal.window.stored.image.format = **Format:** { $format }

journal.window.stored.image.type = **Jenis:** Gambar

journal.window.system.health.backlog.age.day = { $quantity ->
       *[other] { $count } hari
    }

journal.window.system.health.backlog.age.hour = { $quantity ->
       *[other] { $count } jam
    }

journal.window.system.health.backlog.age.minute = { $quantity ->
       *[other] { $count } menit
    }

journal.window.system.health.backlog.day.a.chatgpt.usage.limit.was.reached.check.usage.and.app.limits.in.chatgpt = batas penggunaan ChatGPT tercapai. periksa penggunaan dan batas aplikasi di Pengaturan ChatGPT

journal.window.system.health.backlog.day.a.processing.step.keeps.failing.try.again = ada langkah pemrosesan yang terus gagal. coba lagi

journal.window.system.health.backlog.day.a.setting.s.missing.check.your.journal.s.setup = ada pengaturan yang kurang. periksa penyiapan jurnal Anda

journal.window.system.health.backlog.day.confidential.processing.isn.t.active.for.this.journal.open.the.thinking = pemrosesan rahasia tidak aktif untuk jurnal ini. buka tampilan pemikiran untuk melihat alasannya.

journal.window.system.health.backlog.day.original.raw.media.is.missing.or.damaged.re.import.it = media mentah asli hilang atau rusak. impor ulang

journal.window.system.health.backlog.day.repair.has.stalled.try.again = perbaikan macet. coba lagi

journal.window.system.health.backlog.day.repair.is.having.trouble.keeping.up.may.need.a.hand = perbaikan kesulitan mengejar ketertinggalan. mungkin perlu bantuan

journal.window.system.health.backlog.day.repair.status.is.unclear.right.now = status perbaikan tidak jelas saat ini

journal.window.system.health.backlog.day.repairing.itself.check.back.soon = sedang memperbaiki diri. periksa kembali sebentar lagi

journal.window.system.health.backlog.day.signed.out.of.chatgpt.sign.in.again.on.the.thinking.page = sudah keluar dari ChatGPT. masuk lagi di halaman pemikiran

journal.window.system.health.backlog.day.the.ai.model.spent.its.whole.reply.thinking.try.another.model.on.the.th = model AI menghabiskan seluruh balasannya untuk berpikir. coba model lain di halaman pemikiran

journal.window.system.health.backlog.day.the.ai.provider.refused.a.request.retrying.won.t.help.this.is.a.defect = penyedia AI menolak permintaan. mencoba lagi tidak akan membantu; ini cacat yang perlu dilaporkan.

journal.window.system.health.backlog.day.the.ai.provider.was.unreachable.try.again = penyedia AI tidak dapat dijangkau. coba lagi

journal.window.system.health.backlog.day.this.chatgpt.account.can.t.be.used.for.thinking.pick.another.provider.o = akun ChatGPT ini tidak dapat digunakan untuk pemikiran. pilih penyedia lain di halaman pemikiran

journal.window.system.health.backlog.day.this.day.s.remaining.content.still.will.not.fit.the.on.device.model.aft = konten tersisa pada tanggal ini tetap tidak muat pada model di perangkat setelah dipangkas. sistem akan terus mencoba lagi

journal.window.system.health.backlog.day.waiting.to.retry.automatically.no.action.needed.yet = menunggu untuk mencoba lagi secara otomatis. belum perlu tindakan

journal.window.system.health.backlog.day.your.ai.provider.turned.down.your.key.check.it.on.the.thinking.page = penyedia AI Anda menolak kunci Anda. periksa kunci itu di halaman pemikiran

journal.window.system.health.backlog.verdict.age.unknown = tanpa waktu yang andal untuk pembaruan status terakhirnya, jurnal Anda tidak dapat memastikan apakah sudah terkini.

journal.window.system.health.backlog.verdict.all.caught.up = semua di jurnal Anda sudah terkini.

journal.window.system.health.backlog.verdict.caught.up = jurnal Anda sudah terkini.

journal.window.system.health.backlog.verdict.mixed = { $stuck_quantity ->
       *[other] { $stuck_days } hari perlu bantuan. { $pending_quantity ->
       *[other] { $pending_days } hari lagi masih mengejar ketertinggalan.
    }
    }

journal.window.system.health.backlog.verdict.pending = { $quantity ->
       *[other] { $count } hari masih mengejar ketertinggalan.
    }

journal.window.system.health.backlog.verdict.stale.day = { $quantity ->
       *[other] tidak jelas apakah jurnal Anda sudah terkini; pembaruan terakhir { $count } hari yang lalu.
    }

journal.window.system.health.backlog.verdict.stale.hour = { $quantity ->
       *[other] tidak jelas apakah jurnal Anda sudah terkini; pembaruan terakhir { $count } jam yang lalu.
    }

journal.window.system.health.backlog.verdict.stale.unknown = tanpa waktu yang andal untuk pembaruan status terakhirnya, jurnal Anda tidak dapat memastikan apakah sudah terkini.

journal.window.system.health.backlog.verdict.stuck = { $quantity ->
       *[other] sudah terkini kecuali { $count } hari yang perlu bantuan.
    }

journal.window.system.health.backlog.verdict.unclear.now = tidak jelas apakah jurnal Anda sudah terkini saat ini.

journal.window.system.health.index.behind.count = { $quantity ->
       *[other] pencarian sedang mengejar ketertinggalan untuk { $count } perubahan di jurnal Anda.
    }

journal.window.system.health.index.building = pencarian masih dibangun.

journal.window.system.health.index.catching.up = pencarian sedang mengejar ketertinggalan dari jurnal Anda.

journal.window.system.health.index.check.overdue = pemeriksaan harian pencarian belum selesai selama lebih dari dua hari, sehingga sebagian perubahan mungkin tidak ada di pencarian.

journal.window.system.health.index.classification.stalled = pencarian berhenti mengelompokkan beberapa entri lama ke faset Anda dan perlu diperbaiki.

journal.window.system.health.index.damage.check = pencarian menemukan masalah pada indeksnya dan sedang memeriksanya.

journal.window.system.health.index.failed.deletions = beberapa entri yang dikeluarkan tidak dapat dihilangkan dari pencarian.

journal.window.system.health.index.failed.files = beberapa pembaruan jurnal tidak dapat ditambahkan ke pencarian.

journal.window.system.health.index.newer.generation = versi solstone yang lebih baru terakhir memperbarui pencarian, sehingga versi ini tidak akan menambahkan perubahan baru ke dalamnya.

journal.window.system.health.index.ok = pencarian sudah terkini dengan jurnal Anda.

journal.window.system.health.index.queued.unavailable = pencarian tidak dapat memeriksa pembaruan dalam antreannya saat ini.

journal.window.system.health.index.repair = pencarian berhenti diperbarui dan perlu diperbaiki.

journal.window.system.health.index.repeated.rebuild = pencarian harus dibangun ulang lebih dari sekali minggu ini, yang dapat berarti disk mulai rusak.

journal.window.system.health.index.retained.count = { $quantity ->
       *[other] pencarian masih menampilkan { $count } entri yang sudah tidak ada di jurnal Anda.
    }

journal.window.system.health.index.unreadable = pencarian tidak dapat membaca indeksnya saat ini.

journal.window.system.health.not.yet.engine = jurnal Anda mulai mengejar ketertinggalan setelah Anda memilih tempat pemikiran berlangsung.

journal.window.system.health.not.yet.engine.byo = jurnal Anda mulai mengejar ketertinggalan setelah model Anda sendiri disiapkan.

journal.window.system.health.not.yet.engine.local = jurnal Anda mulai mengejar ketertinggalan setelah pemikiran lokal disiapkan.

journal.window.system.health.not.yet.engine.spp = jurnal Anda mulai mengejar ketertinggalan setelah pemrosesan rahasia disiapkan.

journal.window.system.health.not.yet.first.night = Anda akan melihat apakah jurnal Anda sudah terkini setelah malam pertamanya.

journal.window.system.health.not.yet.search = pencarian mengejar ketertinggalan pada malam hari.

journal.window.system.health.unfinished.template.many.days = { $slot1 } aktivitas tidak selesai diproses. terlama: { $slot2 }

journal.window.system.health.unfinished.template.many.one.day = { $slot1 } aktivitas dari { $slot2 } tidak selesai diproses

journal.window.system.health.unfinished.template.one = aktivitas dari { $slot1 } tidak selesai diproses

journal.window.time.duration.day.count = { $quantity ->
       *[other] { $count } hari
    }

journal.window.time.duration.hour.count = { $quantity ->
       *[other] { $count } jam
    }

journal.window.time.duration.minute.count = { $quantity ->
       *[other] { $count } menit
    }

journal.window.time.duration.month.count = { $quantity ->
       *[other] { $count } bulan
    }

journal.window.time.duration.second.count = { $quantity ->
       *[other] { $count } detik
    }

journal.window.time.duration.week.count = { $quantity ->
       *[other] { $count } minggu
    }
