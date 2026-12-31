journal.setup.heading = jurnal Anda

journal.setup.refusal.action.is.required = tindakan wajib diisi

journal.setup.refusal.attempt.id.is.required = { $attempt_id_value } wajib diisi

journal.setup.refusal.bad.request = Permintaan Tidak Valid

journal.setup.refusal.choice.is.required = pilihan wajib diisi

journal.setup.refusal.choose.local.thinking.before.starting.its.download = pilih pemikiran lokal sebelum memulai unduhannya

journal.setup.refusal.choose.thinking.before.finishing.setup = pilih pemikiran sebelum menyelesaikan penyiapan

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = hapus endpoint Anda sendiri terlebih dahulu untuk menjalankan model lokal bawaan.

journal.setup.refusal.conflict = Konflik

journal.setup.refusal.forbidden = Dilarang

journal.setup.refusal.identity.proposal.conflict = konflik usulan identitas

journal.setup.refusal.internal.server.error = Kesalahan Server Internal

journal.setup.refusal.invalid.timezone = zona waktu tidak valid

journal.setup.refusal.journal.id.already.locked = ID jurnal sudah terkunci

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = ID jurnal harus terkunci sebelum penyiapan dapat selesai

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = opsi harus salah satu dari: { $byo_value }, confidential, local

journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer = pemikiran lokal tidak tersedia di komputer jurnal Anda

journal.setup.refusal.malformed.json.request = permintaan JSON berformat salah

journal.setup.refusal.malformed.lock.request = permintaan penguncian berformat salah

journal.setup.refusal.not.found = tidak ditemukan

journal.setup.refusal.owner.identity.failed = tidak dapat menyimpan profil pemilik jurnal Anda

journal.setup.refusal.proposal.id.is.required = { $proposal_id_value } wajib diisi

journal.setup.refusal.retention.days.must.be.a.positive.integer = retention_days harus berupa bilangan bulat positif

journal.setup.refusal.retry.continues.the.same.backup.restore = percobaan ulang melanjutkan pemulihan cadangan yang sama.

journal.setup.refusal.service.unavailable = Layanan Tidak Tersedia

journal.setup.refusal.settings.lock.unavailable = kunci pengaturan tidak tersedia

journal.setup.refusal.settings.read.failed = gagal membaca pengaturan

journal.setup.refusal.settings.write.failed = gagal menulis pengaturan

journal.setup.refusal.setup.routes.require.a.localhost.connection = rute penyiapan perlu koneksi localhost

journal.setup.refusal.setup.target.use.was.refused = penggunaan target penyiapan ditolak

journal.setup.refusal.speech.recognition.needs.repair = pengenalan ucapan perlu perbaikan

journal.setup.refusal.the.restore.didn.t.complete = pemulihan tidak selesai

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = pilihan pemikiran wajib diisi sebelum penyiapan dapat selesai

journal.setup.refusal.thinking.download.could.not.start = unduhan pemikiran tidak dapat dimulai

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = jurnal ini masih dipulihkan dan belum siap menyelesaikan penyiapan.

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = jurnal ini masih dipulihkan dan belum siap digunakan.

journal.setup.refusal.this.journal.isn.t.ready.to.use = jurnal ini belum siap digunakan.

journal.setup.refusal.unknown.action = tindakan tidak dikenal

journal.setup.refusal.unknown.thinking.choice = pilihan pemikiran tidak diketahui

journal.setup.refusal.whole.journal.restore.is.pending = pemulihan seluruh jurnal sedang menunggu

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = identitas jurnal Anda tidak dapat disiapkan.

journal.setup.refusal.your.journal.settings.could.not.be.read = pengaturan jurnal Anda tidak dapat dibaca

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = pilihan pemikiran Anda berubah; tinjau pilihan itu sebelum mencoba lagi

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = pengaturan pemikiran Anda berubah; buka halaman pemikiran untuk memilih apa yang akan digunakan

journal.window.body.accessible.name.body.views = tampilan data tubuh

journal.window.body.accessible.name.close = tutup

journal.window.body.accessible.name.days.your.journal.holds.body.data = hari-hari saat jurnal Anda menyimpan data tubuh

journal.window.body.accessible.name.empty.day = hari kosong

journal.window.body.button.label.delete = hapus

journal.window.body.count.day = { $quantity ->
   *[other] { $count } hari
}

journal.window.body.count.entry = { $quantity ->
   *[other] { $count } entri
}

journal.window.body.count.interval = { $quantity ->
   *[other] { $count } interval
}

journal.window.body.count.reading = { $quantity ->
   *[other] { $count } pengukuran
}

journal.window.body.date.clock.afternoon = { $hour }.{ $minute } PM

journal.window.body.date.clock.morning = { $hour }.{ $minute } AM

journal.window.body.date.clock.range = { $first_clock }–{ $last_clock }

journal.window.body.date.full = {$day}{ $slot1 }{$month}{ $slot2 }{$year}

journal.window.body.date.month.year = {$month}{ $slot1 }{$year}

journal.window.body.date.time.before = {$date},{ $slot1 }{$time}

journal.window.body.date.with.clock = {$day}{ $slot1 }{$month}{ $slot2 }{$year},{ $slot3 }{$time}

journal.window.body.day.invalid = hari itu tidak dapat dipakai.

journal.window.body.day.invalid.detail = Hari tidak valid

journal.window.body.day.nearby.with.data = hari terdekat dengan data: { $nearby_days }

journal.window.body.document.dated = untuk tanggal ini: { $name } { $value }

journal.window.body.document.dated.list = { $quantity ->
   *[other] dokumen harian { $source } untuk tanggal ini: { $leading } dan { $last }
}

journal.window.body.document.dated.one = { $quantity ->
   *[other] dokumen harian { $source } untuk tanggal ini: { $last }
}

journal.window.body.document.experience.continuing.generic = pengalaman berlanjut: { $name }, { $start } hingga { $end }

journal.window.body.document.experience.continuing.generic.recorder = pengalaman berlanjut: { $name }, { $start } hingga { $end } ({ $recorder })

journal.window.body.document.experience.continuing.named = { $kind } berlanjut: { $name }, { $start } hingga { $end }

journal.window.body.document.experience.continuing.named.recorder = { $kind } berlanjut: { $name }, { $start } hingga { $end } ({ $recorder })

journal.window.body.document.experience.generic = pengalaman: { $name }, { $start } hingga { $end }

journal.window.body.document.experience.generic.recorder = pengalaman: { $name }, { $start } hingga { $end } ({ $recorder })

journal.window.body.document.experience.generic.recorder.words = pengalaman: { $name }, { $start } hingga { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.generic.words = pengalaman: { $name }, { $start } hingga { $end }: { $words }

journal.window.body.document.experience.named = { $kind }: { $name }, { $start } hingga { $end }

journal.window.body.document.experience.named.recorder = { $kind }: { $name }, { $start } hingga { $end } ({ $recorder })

journal.window.body.document.experience.named.recorder.words = { $kind }: { $name }, { $start } hingga { $end } ({ $recorder }): { $words }

journal.window.body.document.experience.named.words = { $kind }: { $name }, { $start } hingga { $end }: { $words }

journal.window.body.document.heading = data tubuh pada { $weekday }, { $day } { $month } { $year }

journal.window.body.document.heading.raw = data tubuh pada { $day }

journal.window.body.document.tally.count.plain.at = { $quantity ->
   *[other] { $name }: { $count } interval, { $start }
}

journal.window.body.document.tally.count.plain.count = { $quantity ->
   *[other] { $name }: { $count } interval
}

journal.window.body.document.tally.count.plain.range = { $quantity ->
   *[other] { $name }: { $count } interval, { $start } hingga { $end }
}

journal.window.body.document.tally.count.recorder.at = { $quantity ->
   *[other] { $name }: { $count } interval, { $start } ({ $recorder })
}

journal.window.body.document.tally.count.recorder.count = { $quantity ->
   *[other] { $name }: { $count } interval ({ $recorder })
}

journal.window.body.document.tally.count.recorder.range = { $quantity ->
   *[other] { $name }: { $count } interval, { $start } hingga { $end } ({ $recorder })
}

journal.window.body.document.tally.count.value.plain.at = { $quantity ->
   *[other] { $name }: { $value }, { $count } interval, { $start }
}

journal.window.body.document.tally.count.value.plain.count = { $quantity ->
   *[other] { $name }: { $value }, { $count } interval
}

journal.window.body.document.tally.count.value.plain.range = { $quantity ->
   *[other] { $name }: { $value }, { $count } interval, { $start } hingga { $end }
}

journal.window.body.document.tally.count.value.recorder.at = { $quantity ->
   *[other] { $name }: { $value }, { $count } interval, { $start } ({ $recorder })
}

journal.window.body.document.tally.count.value.recorder.count = { $quantity ->
   *[other] { $name }: { $value }, { $count } interval ({ $recorder })
}

journal.window.body.document.tally.count.value.recorder.range = { $quantity ->
   *[other] { $name }: { $value }, { $count } interval, { $start } hingga { $end } ({ $recorder })
}

journal.window.body.document.tally.logged.owner.at = { $quantity ->
   *[other] { $name }: { $count } entri, { $start } (dimasukkan oleh pemilik)
}

journal.window.body.document.tally.logged.owner.count = { $quantity ->
   *[other] { $name }: { $count } entri (dimasukkan oleh pemilik)
}

journal.window.body.document.tally.logged.owner.range = { $quantity ->
   *[other] { $name }: { $count } entri, { $start } hingga { $end } (dimasukkan oleh pemilik)
}

journal.window.body.document.tally.logged.owner.recorder.at = { $quantity ->
   *[other] { $name }: { $count } entri, { $start } (dimasukkan oleh pemilik di { $recorder })
}

journal.window.body.document.tally.logged.owner.recorder.count = { $quantity ->
   *[other] { $name }: { $count } entri (dimasukkan oleh pemilik di { $recorder })
}

journal.window.body.document.tally.logged.owner.recorder.range = { $quantity ->
   *[other] { $name }: { $count } entri, { $start } hingga { $end } (dimasukkan oleh pemilik di { $recorder })
}

journal.window.body.document.tally.logged.plain.at = { $quantity ->
   *[other] { $name }: { $count } entri, { $start }
}

journal.window.body.document.tally.logged.plain.count = { $quantity ->
   *[other] { $name }: { $count } entri
}

journal.window.body.document.tally.logged.plain.range = { $quantity ->
   *[other] { $name }: { $count } entri, { $start } hingga { $end }
}

journal.window.body.document.tally.logged.recorder.at = { $quantity ->
   *[other] { $name }: { $count } entri, { $start } (dicatat oleh { $recorder })
}

journal.window.body.document.tally.logged.recorder.count = { $quantity ->
   *[other] { $name }: { $count } entri (dicatat oleh { $recorder })
}

journal.window.body.document.tally.logged.recorder.range = { $quantity ->
   *[other] { $name }: { $count } entri, { $start } hingga { $end } (dicatat oleh { $recorder })
}

journal.window.body.document.tally.reading.plain.at = { $quantity ->
   *[other] { $name }: { $count } pengukuran, { $start }
}

journal.window.body.document.tally.reading.plain.count = { $quantity ->
   *[other] { $name }: { $count } pengukuran
}

journal.window.body.document.tally.reading.plain.range = { $quantity ->
   *[other] { $name }: { $count } pengukuran, { $start } hingga { $end }
}

journal.window.body.document.tally.reading.recorder.at = { $quantity ->
   *[other] { $name }: { $count } pengukuran, { $start } ({ $recorder })
}

journal.window.body.document.tally.reading.recorder.count = { $quantity ->
   *[other] { $name }: { $count } pengukuran ({ $recorder })
}

journal.window.body.document.tally.reading.recorder.range = { $quantity ->
   *[other] { $name }: { $count } pengukuran, { $start } hingga { $end } ({ $recorder })
}

journal.window.body.document.tally.reading.value.plain.at = { $quantity ->
   *[other] { $name }: { $value }, { $count } pengukuran, { $start }
}

journal.window.body.document.tally.reading.value.plain.count = { $quantity ->
   *[other] { $name }: { $value }, { $count } pengukuran
}

journal.window.body.document.tally.reading.value.plain.range = { $quantity ->
   *[other] { $name }: { $value }, { $count } pengukuran, { $start } hingga { $end }
}

journal.window.body.document.tally.reading.value.recorder.at = { $quantity ->
   *[other] { $name }: { $value }, { $count } pengukuran, { $start } ({ $recorder })
}

journal.window.body.document.tally.reading.value.recorder.count = { $quantity ->
   *[other] { $name }: { $value }, { $count } pengukuran ({ $recorder })
}

journal.window.body.document.tally.reading.value.recorder.range = { $quantity ->
   *[other] { $name }: { $value }, { $count } pengukuran, { $start } hingga { $end } ({ $recorder })
}

journal.window.body.document.tally.stage.plain.at = { $quantity ->
   *[other] tahap tidur { $name }: { $count } interval, { $start }
}

journal.window.body.document.tally.stage.plain.count = { $quantity ->
   *[other] tahap tidur { $name }: { $count } interval
}

journal.window.body.document.tally.stage.plain.range = { $quantity ->
   *[other] tahap tidur { $name }: { $count } interval, { $start } hingga { $end }
}

journal.window.body.document.tally.stage.recorder.at = { $quantity ->
   *[other] tahap tidur { $name }: { $count } interval, { $start } ({ $recorder })
}

journal.window.body.document.tally.stage.recorder.count = { $quantity ->
   *[other] tahap tidur { $name }: { $count } interval ({ $recorder })
}

journal.window.body.document.tally.stage.recorder.range = { $quantity ->
   *[other] tahap tidur { $name }: { $count } interval, { $start } hingga { $end } ({ $recorder })
}

journal.window.body.document.tally.stage.value.plain.at = { $quantity ->
   *[other] tahap tidur { $name }: { $value }, { $count } interval, { $start }
}

journal.window.body.document.tally.stage.value.plain.count = { $quantity ->
   *[other] tahap tidur { $name }: { $value }, { $count } interval
}

journal.window.body.document.tally.stage.value.plain.range = { $quantity ->
   *[other] tahap tidur { $name }: { $value }, { $count } interval, { $start } hingga { $end }
}

journal.window.body.document.tally.stage.value.recorder.at = { $quantity ->
   *[other] tahap tidur { $name }: { $value }, { $count } interval, { $start } ({ $recorder })
}

journal.window.body.document.tally.stage.value.recorder.count = { $quantity ->
   *[other] tahap tidur { $name }: { $value }, { $count } interval ({ $recorder })
}

journal.window.body.document.tally.stage.value.recorder.range = { $quantity ->
   *[other] tahap tidur { $name }: { $value }, { $count } interval, { $start } hingga { $end } ({ $recorder })
}

journal.window.body.document.words.owner = dalam kata-kata pemilik: { $words }

journal.window.body.document.words.source = dalam kata-kata sumber: { $words }

journal.window.body.empty.choice.apple = impor ekspor Apple Health

journal.window.body.empty.choice.garmin = hubungkan Garmin

journal.window.body.empty.choice.oura = hubungkan Oura

journal.window.body.empty.choice.strava = impor unduhan Strava

journal.window.body.empty.computer = Apple Health, Oura, dan Garmin perlu jurnal yang berjalan di komputer.

journal.window.body.empty.lead = belum ada apa-apa di sini. masukkan olahraga dan data tubuh lainnya:

journal.window.body.empty.workouts.import.resources = jika jurnal Anda berjalan di komputer, Anda juga dapat mengimpor ekspor Apple Health di tampilan impor atau data Oura dari baris perintah komputer tersebut. { $docs_link_start }baca tentang impor data tubuh{ $docs_link_end }.

journal.window.body.error.day.detail = Hari tidak valid

journal.window.body.error.day.invalid = hari itu tidak dapat dipakai.

journal.window.body.error.hidden.body = Isi permintaan harus berupa objek JSON

journal.window.body.error.hidden.days.empty = days harus menyebutkan setidaknya satu hari

journal.window.body.error.hidden.days.list = days harus berupa daftar hari

journal.window.body.error.hidden.hidden = hidden harus berupa true atau false

journal.window.body.error.hidden.unreadable = jurnal Anda tidak dapat membaca hari mana yang Anda sembunyikan.

journal.window.body.error.hidden.unreadable.detail = hari data tubuh yang tersembunyi tidak dapat dibaca

journal.window.body.error.hidden.unsaved = perubahan itu tidak dapat disimpan.

journal.window.body.error.invalid.request = salah satu nilai itu tidak dapat dipakai.

journal.window.body.error.limit.integer = limit harus berupa bilangan bulat

journal.window.body.error.limit.minimum = limit harus minimal 1

journal.window.body.error.month.invalid = Bulan tidak valid

journal.window.body.error.unreadable = tampilan data tubuh tidak dapat membaca jurnal Anda.

journal.window.body.error.window.bounds = Rentang waktu perlu stempel waktu ISO from dan to yang valid.

journal.window.body.error.window.order = Akhir rentang waktu harus setelah awal rentang waktu.

journal.window.body.error.window.span = { $quantity ->
   *[other] Rentang waktu maksimal { $maximum_days } hari.
}

journal.window.body.experience.continuing.generic = pengalaman berlanjut

journal.window.body.experience.continuing.named = { $experience_kind } berlanjut

journal.window.body.experience.fallback = pengalaman

journal.window.body.grid.empty = {$date}{ $slot1 }· tidak ada data

journal.window.body.grid.held = {$date}{ $slot1 }· tersimpan di impor sebelumnya

journal.window.body.grid.held.month = {$date}{ $slot1 }· pada bulan yang disimpan impor sebelumnya

journal.window.body.grid.hidden = {$date}{ $slot1 }· Anda menyembunyikan tanggal ini

journal.window.body.grid.source.all = { $date } · { $slot1 }, { $slot2 }, dan { $slot3 }

journal.window.body.grid.source.apple = { $date } · { $slot1 }

journal.window.body.grid.source.apple.oura = { $date } · { $slot1 } dan { $slot2 }

journal.window.body.grid.source.apple.strava = { $date } · { $slot1 } dan { $slot2 }

journal.window.body.grid.source.list = { $date } · { $sources }

journal.window.body.grid.source.oura = { $date } · { $slot1 }

journal.window.body.grid.source.oura.strava = { $date } · { $slot1 } dan { $slot2 }

journal.window.body.grid.source.strava = { $date } · { $slot1 }

journal.window.body.hide.copy.grid.foot.striped.days.are.ones.you.hid = hari bergaris adalah hari yang Anda sembunyikan.

journal.window.body.hide.copy.hide.failed.couldn.t.hide.this.day.nothing = tidak dapat menyembunyikan tanggal ini. tidak ada yang berubah.

journal.window.body.hide.copy.hide.hide.this.day = sembunyikan tanggal ini

journal.window.body.hide.copy.mark.head.you.hid.this.day.s.body = Anda menyembunyikan data tubuh tanggal ini

journal.window.body.hide.copy.mark.line1.it.s.still.in.your.journal = data masih ada di jurnal Anda, dan tetap tersembunyi saat Anda mengimpor atau menyinkronkannya lagi.

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = pencarian dan tampilan aktivitas tidak menyertakannya, dan agen yang terhubung tidak dapat mengaksesnya. malam yang dimulai pada tanggal ini disembunyikan bersamanya, termasuk setelah tengah malam.

journal.window.body.hide.copy.mark.unhide.unhide.this.day = tampilkan lagi tanggal ini

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = jurnal Anda tidak menjawab

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = tetap tersembunyi saat Anda mengimpor atau menyinkronkannya lagi.

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = pencarian dan agen yang terhubung mungkin masih dapat menemukannya.

journal.window.body.hide.copy.try.again.try.again = coba lagi

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = tidak dapat menampilkan lagi tanggal ini. tidak ada yang berubah.

journal.window.body.hide.copy.unhide.unhide = tampilkan lagi

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = jurnal Anda tidak dapat membaca hari mana yang Anda sembunyikan, sehingga setiap hari ditampilkan di sini, dan Anda tidak dapat menyembunyikan atau menampilkannya lagi. sampai dapat dibaca, pencarian dan agen yang terhubung tidak menyertakan data tubuh Anda sama sekali.

journal.window.body.hide.data.from.day = sembunyikan data tubuh dari { $day }

journal.window.body.hide.data.receipt = data tubuh dari { $day } disembunyikan.

journal.window.body.hide.previous.day.carryover = sisa malam atau olahraga dari { $hidden_day_link }, hari yang Anda sembunyikan, juga disembunyikan di sini.

journal.window.body.import.again.apple.health = impor lagi dari ekspor Apple Health baru untuk memasukkannya.

journal.window.body.import.again.dexcom = saat ini tidak ada pengimpor untuk Dexcom Clarity, jadi data tetap seperti adanya.

journal.window.body.import.again.oura = impor lagi dari akun Oura Anda untuk memasukkannya.

journal.window.body.import.old.day = impor{ $slot1 }{$source}{ $slot2 }sebelumnya menyimpan data tubuh tanggal ini, disimpan tetapi tidak dibaca di sini.{ $slot3 }{$action}

journal.window.body.import.old.listing = {$source}{ $slot1 }dari{ $slot2 }{$span}, disimpan tetapi tidak dibaca di sini.{ $slot3 }{$action}

journal.window.body.import.old.month = impor{ $slot1 }{$source}{ $slot2 }sebelumnya menyimpan data tubuh untuk{ $slot3 }{$month}, disimpan tetapi tidak dibaca di sini, sehingga tidak tampil di halaman ini.{ $slot4 }{$action}

journal.window.body.import.progress.running.days = { $total_quantity ->
   *[other] { $done_quantity ->
       *[other] masih berjalan: { $done_days } dari { $total_days } hari selesai.
    }
}

journal.window.body.import.progress.running.empty = masih berjalan, belum ada yang disimpan.

journal.window.body.import.progress.running.entries = { $quantity ->
   *[other] masih berjalan: { $entry_count } entri dibaca sejauh ini.
}

journal.window.body.import.progress.stopped.days = { $total_quantity ->
   *[other] { $done_quantity ->
       *[other] berhenti di tengah jalan: { $done_days } dari { $total_days } hari selesai.
    }
}

journal.window.body.import.progress.stopped.empty = berhenti di tengah jalan, belum ada yang disimpan.

journal.window.body.import.progress.stopped.entries = { $quantity ->
   *[other] berhenti di tengah jalan: { $entry_count } entri dibaca sejauh ini.
}

journal.window.body.import.span.counted.days = { $quantity ->
   *[other] { $first } hingga { $last }, { $count } hari
}

journal.window.body.import.span.counted.months = { $quantity ->
   *[other] { $first } hingga { $last } ({ $count } bulan)
}

journal.window.body.import.span.month = {$month}{ $slot1 }(menurut bulan)

journal.window.body.import.span.unknown = rentang tidak diketahui

journal.window.body.link.label.body.overview = ikhtisar tubuh →

journal.window.body.link.label.body.overview.variant2 = ← ikhtisar tubuh

journal.window.body.link.label.body.overview.variant3 = ikhtisar tubuh

journal.window.body.logged.who.by = Anda, di{ $slot1 }{$source}

journal.window.body.logged.who.you = Anda

journal.window.body.message.it.may.already.be.back.in = mungkin sudah kembali di jurnal Anda. muat ulang untuk memeriksa.

journal.window.body.message.it.may.already.be.erased.reload = mungkin sudah dihapus permanen. muat ulang untuk memeriksa.

journal.window.body.message.it.may.already.be.in.the = mungkin sudah ada di tong sampah. muat ulang untuk memeriksa.

journal.window.body.message.it.s.back.in.your.journal = sudah kembali di jurnal Anda.

journal.window.body.message.it.s.in.the.trash.you = ada di tong sampah. Anda dapat mencoba lagi dari sana.

journal.window.body.message.it.s.still.in.the.trash = masih ada di tong sampah. Anda dapat mencoba lagi dari sana.

journal.window.body.message.it.s.still.in.your.journal = masih ada di jurnal Anda.

journal.window.body.section.heading.counts = jumlah

journal.window.body.section.heading.earlier.imports.kept.but.not.read = impor sebelumnya, disimpan tetapi tidak dibaca di sini

journal.window.body.section.heading.every.day.held = setiap hari yang disimpan

journal.window.body.section.heading.for.this.date = untuk tanggal ini

journal.window.body.section.heading.imports = impor

journal.window.body.section.heading.logged = tercatat

journal.window.body.section.heading.readings = pengukuran

journal.window.body.section.heading.sources.held = sumber yang disimpan

journal.window.body.section.heading.strava = Strava

journal.window.body.sleep.stage = tahap tidur{ $slot1 }{$stage}

journal.window.body.status.text.couldn.t.load.body.day = tidak dapat memuat hari data tubuh

journal.window.body.status.text.couldn.t.load.your.body.data = tidak dapat memuat data tubuh Anda

journal.window.body.strava.commute = komuting

journal.window.body.strava.distance = {$distance}{ $slot1 }km

journal.window.body.strava.duration.hours = {$hours}{ $slot1 }j

journal.window.body.strava.duration.minutes = {$minutes}{ $slot1 }mnt

journal.window.body.strava.duration.time = {$hours}{ $slot1 }j{ $slot2 }{$minutes}{ $slot3 }mnt

journal.window.body.strava.elevation = kenaikan elevasi{ $slot1 }{$metres}{ $slot2 }m

journal.window.body.strava.energy = {$value}{ $slot1 }kkal

journal.window.body.strava.heart = detak jantung rata-rata{ $slot1 }{$average}, maks{ $slot2 }{$maximum}{ $slot3 }bpm

journal.window.body.strava.heart.average = detak jantung rata-rata{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.heart.maximum = detak jantung maks{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.manual = dimasukkan manual

journal.window.body.strava.moving.hours = bergerak { $hours } j

journal.window.body.strava.moving.minutes = bergerak { $minutes } mnt

journal.window.body.strava.moving.time = bergerak { $hours } j { $minutes } mnt

journal.window.body.strava.power = daya rata-rata{ $slot1 }{$average}{ $slot2 }W, tertimbang{ $slot3 }{$weighted}{ $slot4 }W

journal.window.body.strava.power.average = daya rata-rata{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.power.weighted = daya tertimbang{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.workout = olahraga

journal.window.body.title.couldn.t.erase.that.workout = tidak dapat menghapus permanen olahraga itu

journal.window.body.title.couldn.t.move.that.to.the = tidak dapat memindahkannya ke tong sampah

journal.window.body.title.couldn.t.recover.that.workout = tidak dapat memulihkan olahraga itu

journal.window.body.title.delete.this.workout = hapus olahraga ini?

journal.window.body.title.erase.this.workout.now = hapus permanen olahraga ini sekarang?

journal.window.body.title.moved.to.the.trash = dipindahkan ke tong sampah

journal.window.body.title.workout.erased.from.your.journal = olahraga dihapus permanen dari jurnal Anda

journal.window.body.title.workout.recovered = olahraga dipulihkan

journal.window.body.title.your.journal.didn.t.answer = jurnal Anda tidak menjawab

journal.window.body.visible.text.nothing.for.this.day = tidak ada data untuk tanggal ini.

journal.window.body.visible.text.part.of.this.day.couldn.t = sebagian data tanggal ini tidak dapat dibaca.

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = data tubuh Anda, dimasukkan ke jurnal Anda.

journal.window.body.window.state.text.loading.body.data = memuat data tubuh…

journal.window.body.window.state.text.loading.body.day = memuat hari data tubuh…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = mengimpor unduhan Strava lagi akan mengembalikan olahraga ini. hari yang Anda sembunyikan tetap tersembunyi saat Anda mengimpornya lagi.

journal.window.body.workout.copy.back.back = kembali

journal.window.body.workout.copy.cancel.cancel = batal

journal.window.body.workout.copy.erase.now.erase.now = hapus permanen sekarang

journal.window.body.workout.copy.move.to.trash.move.to.trash = pindahkan ke tong sampah

journal.window.body.workout.copy.open.trash.open.trash = buka tong sampah

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = olahraga ini keluar dari jurnal Anda sekarang dan tidak dapat dipulihkan.

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = olahraga ini keluar dari jurnal Anda sekarang dan menunggu di tong sampah, lalu dihapus permanen. Anda dapat memulihkannya sampai saat itu.

journal.window.body.workout.copy.recover.recover = pulihkan

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = aktivitas, ringkasan, dan entitas yang dibuat darinya di bagian lain jurnal Anda tidak dihapus permanen dan mungkin masih menyebutkannya.

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = aktivitas, ringkasan, dan entitas yang dibuat darinya di bagian lain jurnal Anda tetap di tempatnya dan mungkin masih menyebutkannya.

journal.window.body.workout.delete.name = hapus { $workout_name }

journal.window.body.workout.strava.additional.count = { $quantity ->
   *[other] lainnya dari Strava · { $count }
}

journal.window.body.workout.strava.figures = angka dari Strava: { $figures }

journal.window.body.workout.trash.recovers.until.when = { $when ->
        [today] dihapus permanen hari ini kecuali Anda memulihkannya.
        [tomorrow] dihapus permanen besok kecuali Anda memulihkannya.
       *[date] dihapus permanen pada { $erase_day } kecuali Anda memulihkannya.
    }

journal.window.import.accessible.label.notebook = buku catatan

journal.window.import.accessible.name.choose.file.to.upload = pilih file untuk diunggah

journal.window.import.accessible.name.close = tutup

journal.window.import.accessible.name.filter.by.month = filter berdasarkan bulan

journal.window.import.answer.yes = ya

journal.window.import.apple.export.too.large = ekspor ini lebih besar dari 4,3 { $slot1 }, batas maksimal unggahan halaman ini. sebagai gantinya, jalankan: { $slot2 }

journal.window.import.apple.words.cancel.cancel = batal

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = proses ini tetap berjalan jika Anda menutup halaman ini. riwayat yang panjang dapat memakan waktu satu jam atau lebih.

journal.window.import.apple.words.reading.reading.your.export = membaca ekspor Anda…

journal.window.import.body.facet.apple.ask.make.body = buat faset data tubuh untuk olahraga, tidur, dan data tubuh lainnya?

journal.window.import.body.facet.apple.ask.named = kelompokkan olahraga, tidur, dan data tubuh lainnya di faset yang Anda namai { $facet_name }?

journal.window.import.body.facet.apple.ask.unmute = faset data tubuh Anda sedang dijeda. aktifkan lagi untuk olahraga, tidur, dan data tubuh lainnya?

journal.window.import.body.facet.apple.files.named = tindakan ini mengelompokkan semua isi ekspor ini di { $facet_name }, termasuk yang sudah tercantum di tampilan aktivitas. pratinjau menyebutkan jumlah maksimal yang dapat dipindahkan.

journal.window.import.body.facet.apple.no.means = jika Anda menjawab tidak, olahraga dan tidur baru tidak dicantumkan di tampilan aktivitas, dan agen yang dibatasi ke beberapa faset tidak akan melihatnya. pencarian dan tampilan data tubuh tetap menampilkannya.

journal.window.import.body.facet.apple.none.hint = olahraga dan tidur baru dalam impor ini tidak dicantumkan di tampilan aktivitas, dan agen yang dibatasi ke beberapa faset tidak akan melihatnya. pencarian dan tampilan data tubuh tetap menampilkannya.

journal.window.import.body.facet.shared.answer.failed = jawaban Anda tidak dapat disimpan. coba lagi.

journal.window.import.body.facet.shared.ask.make.body = buat faset tubuh untuk olahraga Anda?

journal.window.import.body.facet.shared.ask.named = kelompokkan olahraga Anda di faset yang Anda namai { $facet_name }?

journal.window.import.body.facet.shared.ask.unmute = faset tubuh Anda dijeda. aktifkan lagi untuk olahraga Anda?

journal.window.import.body.facet.shared.files.named = tindakan ini mengelompokkan semua olahraga dalam unduhan ini di { $facet_name }, termasuk yang sudah tercantum di tampilan aktivitas. pratinjau menyebutkan berapa banyak yang akan dipindahkan.

journal.window.import.body.facet.shared.heading = faset

journal.window.import.body.facet.shared.no = tidak

journal.window.import.body.facet.shared.no.means = jika Anda menjawab tidak, olahraga baru tidak dicantumkan di tampilan aktivitas, tidak ada orang atau hal yang diambil darinya, dan agen yang dibatasi ke beberapa faset tidak akan melihatnya. pencarian dan tampilan data tubuh tetap menampilkannya.

journal.window.import.body.facet.shared.none.hint = olahraga baru dalam impor ini tidak dicantumkan di tampilan aktivitas, tidak ada orang atau hal yang diambil darinya, dan agen yang dibatasi ke beberapa faset tidak akan melihatnya. pencarian dan tampilan data tubuh tetap menampilkannya.

journal.window.import.body.facet.shared.none.option = tanpa faset

journal.window.import.body.facet.shared.offer.changed = pertanyaan faset berubah setelah Anda melihatnya, jadi jawaban Anda tidak disimpan. kartu kini menunjukkan status terbarunya.

journal.window.import.body.facet.shared.this.import = faset untuk impor ini

journal.window.import.body.facet.shared.unanswered = jawab pertanyaan faset dulu, lalu buat pratinjau lagi.

journal.window.import.body.facet.shared.yes = ya

journal.window.import.body.history.busy = { $reason }{ $slot1 }setelah selesai, impor ekspor lagi.

journal.window.import.body.history.carried = berhenti sebelum selesai. dilanjutkan oleh impor Anda pada{ $slot1 }{ $time }.

journal.window.import.body.history.carried.running = berhenti sebelum selesai. dilanjutkan oleh impor Anda pada{ $slot1 }{ $time }, yang sedang berjalan sekarang.

journal.window.import.body.history.followed.done = berhenti sebelum selesai. impor Anda pada{ $slot1 }{ $time }{ $slot2 }berjalan setelahnya.

journal.window.import.body.history.followed.running = berhenti sebelum selesai. impor Anda pada{ $slot1 }{ $time }{ $slot2 }sedang berjalan sekarang.

journal.window.import.body.history.partly.saved.many = { $count }{ $slot1 }bagian jurnal Anda belum selesai disimpan. mengimpor ekspor { $slot2 } mana pun lagi akan mencoba menyimpannya.

journal.window.import.body.history.partly.saved.one = 1 bagian jurnal Anda belum selesai disimpan. mengimpor ekspor { $slot1 } mana pun lagi akan mencoba menyimpannya.

journal.window.import.body.history.partly.saved.unknown = sebagian jurnal Anda belum selesai disimpan. mengimpor ekspor { $slot1 } mana pun lagi akan mencoba menyimpannya.

journal.window.import.body.history.stopped.default = berhenti sebelum selesai. impor ekspor lagi untuk menyelesaikannya.

journal.window.import.body.history.time.label = { $day }{ $slot1 }{ $month },{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = tidak dimulai

journal.window.import.body.label.failed = tidak dimasukkan

journal.window.import.body.label.partly.saved = sebagian tersimpan

journal.window.import.body.label.saved = tersimpan

journal.window.import.body.label.stopped = berhenti

journal.window.import.body.phase.words.place.sorting.what.it.read = menyortir apa yang dibaca

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = memeriksa apa yang tersisa dari impor sebelumnya

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = mencoba lagi apa yang belum tersimpan

journal.window.import.body.phase.words.scan.reading.your.export = membaca ekspor Anda

journal.window.import.body.phase.words.write.saving = menyimpan

journal.window.import.body.status.reason.busy = impor { $slot1 } lain sedang berjalan, jadi yang ini tidak dimulai.

journal.window.import.body.status.reason.disk.full = disk di komputer tempat jurnal Anda berjalan penuh sebelum impor selesai.

journal.window.import.body.status.reason.export.incomplete = ekspor ini terlihat tidak lengkap, jadi tidak ada yang disimpan. ekspor lagi dari { $slot1 } dan impor salinan baru.

journal.window.import.body.status.reason.export.too.large = ekspor ini saat diekstrak lebih dari 68,7 { $slot1 }, batas maksimal yang dibaca satu impor.

journal.window.import.body.status.reason.export.unreadable = ekspor ini tidak dapat dibaca. ekspor lagi dari { $slot1 } dan impor salinan baru.

journal.window.import.body.status.reason.facet = faset yang dipilih untuk ini dijeda atau sudah hilang, jadi tidak ada yang dimasukkan.

journal.window.import.body.status.reason.go.ahead = belum ada persetujuan Anda, jadi tidak ada yang dimasukkan.

journal.window.import.body.status.reason.no.room = tidak ada cukup ruang di komputer tempat jurnal Anda berjalan untuk memulainya, jadi tidak ada yang dimasukkan. kosongkan ruang, lalu impor ekspor lagi.

journal.window.import.body.status.reason.not.started = tidak dimulai, jadi tidak ada yang dimasukkan.

journal.window.import.body.status.reason.not.this.import = impor ini tidak menyimpan ekspor itu, jadi tidak ada yang dimasukkan.

journal.window.import.body.status.reason.other = berhenti sebelum selesai.

journal.window.import.body.status.reason.permission = jurnal tidak diizinkan membuka ekspor.

journal.window.import.body.status.reason.preview.again = faset, zona waktu, atau ekspor berubah setelah pratinjau, jadi tidak ada yang dimasukkan. impor ekspor lagi dari kartu { $slot1 }.

journal.window.import.body.status.reason.whole.export = impor { $slot1 } selalu membaca seluruh ekspor, jadi tidak ada yang dimasukkan.

journal.window.import.body.status.reason.windows.not.saving = terlalu banyak bagian jurnal Anda secara berurutan tidak dapat disimpan, jadi impor berhenti.

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }kosongkan ruang, lalu impor ekspor lagi.

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }impor ekspor lagi untuk menyelesaikannya.

journal.window.import.body.status.upload.limit.mac = ekspor ini lebih besar dari 4,3 { $slot1 }, batas maksimal unggahan halaman ini. sebagai gantinya, di menu journal pada aplikasi jurnal, pilih buka terminal admin, dan jalankan: { $slot2 }

journal.window.import.body.status.upload.limit.other = ekspor ini lebih besar dari 4,3 { $slot1 }, batas maksimal unggahan halaman ini. sebagai gantinya, dari terminal di komputer tempat jurnal Anda berjalan, jalankan: { $slot2 }

journal.window.import.bulk.keep.file = simpan salinan file ini

journal.window.import.bulk.keep.zip = simpan salinan seluruh { $slot1 }

journal.window.import.bulk.paused = pemrosesan hari-hari sebelumnya dijeda. hari-hari tersebut menunggu sampai Anda melanjutkannya.

journal.window.import.bulk.thoughts.zero = 0 pemikiran

journal.window.import.button.label.check.status = periksa status

journal.window.import.button.label.choose.folder = pilih folder

journal.window.import.button.label.next = berikutnya

journal.window.import.button.label.prev = sebelumnya

journal.window.import.button.label.preview.import = pratinjau impor

journal.window.import.button.label.validate = validasi

journal.window.import.catalog.empty = tidak ada pengimpor yang cocok dengan "{ $query }".

journal.window.import.catalog.facets.aria = filter pengimpor menurut kategori

journal.window.import.catalog.heading = impor dari aplikasi atau ekspor

journal.window.import.catalog.reset = tampilkan semua pengimpor

journal.window.import.catalog.search.aria = cari pengimpor

journal.window.import.catalog.search.clear = bersihkan pencarian

journal.window.import.catalog.search.placeholder = cari aplikasi atau format…

journal.window.import.column.heading.entries = entri

journal.window.import.column.heading.file = file

journal.window.import.column.heading.imported.at = diimpor pada

journal.window.import.column.heading.imported.to = diimpor ke

journal.window.import.column.heading.source = sumber

journal.window.import.column.heading.status = status

journal.window.import.consent.import.removal.erasenow.erase.now = hapus permanen sekarang

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = entitas yang terdeteksi juga menghapus referensinya, dan sampel suara apa pun darinya keluar dari daftar suara yang Anda kenal. entitas yang sedang Anda rawat tetap ada, dan apa yang ditulis jurnal Anda tentang entitas tersebut mungkin masih menyebutkannya.

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = entitas yang terdeteksi juga menghapus referensinya, dan sampel suara apa pun darinya keluar dari daftar suara yang Anda kenal. entitas yang sedang Anda rawat tidak dihapus permanen, dan apa yang ditulis jurnal Anda tentang entitas tersebut mungkin masih menyebutkannya.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = entitas yang terdeteksi juga menghapus referensinya, dan sampel suara apa pun darinya keluar dari daftar suara yang Anda kenal. entitas yang sedang Anda rawat tetap ada, dan apa yang ditulis jurnal Anda tentang entitas tersebut mungkin masih menyebutkannya.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = entitas yang terdeteksi juga menghapus referensinya, dan sampel suara apa pun darinya keluar dari daftar suara yang Anda kenal. entitas yang sedang Anda rawat tidak dihapus permanen, dan apa yang ditulis jurnal Anda tentang entitas tersebut mungkin masih menyebutkannya.

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = tindakan ini menghapus permanen bagian milik impor ini sendiri:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = tindakan ini memindahkan bagian milik impor ini sendiri:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = pindahkan ke tong sampah

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = tindakan ini menghapus permanen segmen milik setiap impor, file asli yang disimpannya, dan barisnya di riwayat impor Anda.

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = tindakan ini memindahkan segmen milik setiap impor, file asli yang disimpannya, dan barisnya di riwayat impor Anda.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = impor ini keluar dari jurnal Anda sekarang dan tidak dapat dipulihkan.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = impor ini keluar dari jurnal Anda sekarang dan menunggu di tong sampah, lalu dihapus permanen. Anda dapat memulihkannya sampai saat itu.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = impor-impor ini keluar dari jurnal Anda sekarang dan tidak dapat dipulihkan.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = impor-impor ini keluar dari jurnal Anda sekarang dan menunggu di tong sampah, lalu dihapus permanen. Anda dapat memulihkan masing-masing sampai saat itu.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = sebagian yang dimasukkannya mungkin tetap ada, karena impor yang lebih awal di jurnal Anda memasukkannya lebih dulu. bagian tersebut ikut dengan impor itu.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = sebagian yang dimasukkannya mungkin tetap ada dan tidak dihapus permanen, karena impor yang lebih awal di jurnal Anda memasukkannya lebih dulu. bagian tersebut ikut dengan impor itu.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = sebagian yang dimasukkannya mungkin tetap ada, karena impor yang lebih awal di jurnal Anda memasukkannya lebih dulu. bagian tersebut ikut dengan impor itu.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = sebagian yang dimasukkannya mungkin tetap ada dan tidak dihapus permanen, karena impor yang lebih awal di jurnal Anda memasukkannya lebih dulu. bagian tersebut ikut dengan impor itu.

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = aktivitas yang dibuat darinya menghapus referensinya sekarang, dan tulisan tentang hari dan minggunya keluar dari pencarian. jurnal Anda lalu menulis ulang tulisan itu dari yang tersisa, dengan pemikiran yang Anda pilih.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = aktivitas, ringkasan, dan entitas yang dibuat darinya di bagian lain jurnal Anda tidak dihapus permanen dan mungkin masih menyebutkannya.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = aktivitas, ringkasan, dan entitas yang dibuat darinya di bagian lain jurnal Anda tetap di tempatnya dan mungkin masih menyebutkannya.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = aktivitas, ringkasan, dan entitas yang dibuat darinya di bagian lain jurnal Anda tidak dihapus permanen dan mungkin masih menyebutkannya.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = aktivitas, ringkasan, dan entitas yang dibuat darinya di bagian lain jurnal Anda tetap di tempatnya dan mungkin masih menyebutkannya.

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = aktivitas yang dibuat darinya menghapus referensinya sekarang, dan tulisan tentang hari dan minggunya keluar dari pencarian. jurnal Anda lalu menulis ulang tulisan itu dari yang tersisa, dengan pemikiran yang Anda pilih.

journal.window.import.consent.import.removal.title.delete.this.import = hapus impor ini?

journal.window.import.consent.import.removal.title.erase.this.import.now = hapus permanen impor ini sekarang?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = semua yang dimasukkannya tetap ada dan tidak dihapus permanen, karena impor yang lebih awal di jurnal Anda memasukkannya lebih dulu. bagian tersebut ikut dengan impor itu.

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = semua yang dimasukkannya tetap ada, karena impor yang lebih awal di jurnal Anda memasukkannya lebih dulu. bagian tersebut ikut dengan impor itu.

journal.window.import.consent.removal.again.apple.health.erase = setiap ekspor Apple Health menyimpan seluruh riwayat Anda, sehingga mengimpornya lagi akan mengembalikan apa yang dihapus permanen oleh tindakan ini.

journal.window.import.consent.removal.again.apple.health.move = setiap ekspor Apple Health menyimpan seluruh riwayat Anda, sehingga mengimpornya lagi akan mengembalikan apa yang dihapus oleh tindakan ini.

journal.window.import.consent.removal.again.oura.erase = sinkronisasi Oura tidak menyertakan apa yang dihapus permanen oleh tindakan ini. sinkronisasi yang Anda minta untuk hari-hari yang dicakupnya akan mengembalikannya.

journal.window.import.consent.removal.again.oura.move = sinkronisasi Oura tidak menyertakan apa yang dihapus oleh tindakan ini. sinkronisasi yang Anda minta untuk hari-hari yang dicakupnya akan mengembalikannya.

journal.window.import.consent.removal.again.strava.erase = mengimpor unduhan Strava lagi akan mengembalikan olahraga yang dihapus permanen oleh tindakan ini.

journal.window.import.consent.removal.again.strava.move = mengimpor unduhan Strava lagi akan mengembalikan olahraga yang dihapus oleh tindakan ini.

journal.window.import.consent.removal.multiple.erase = { $quantity ->
   *[other] hapus permanen { $import_count } impor sekarang?
}

journal.window.import.consent.removal.multiple.move = { $quantity ->
   *[other] hapus { $import_count } impor?
}

journal.window.import.consent.removal.never.started.many = impor tersebut tidak pernah dimulai, jadi tidak memasukkan apa pun ke jurnal Anda.

journal.window.import.consent.removal.never.started.one = impor itu tidak pernah dimulai, jadi tidak memasukkan apa pun ke jurnal Anda.

journal.window.import.consent.removal.never.started.own.erase = tindakan ini menghapus permanen file asli apa pun yang disimpan setiap impor, beserta barisnya di riwayat impor Anda.

journal.window.import.consent.removal.never.started.own.move = tindakan ini memindahkan file asli apa pun yang disimpan setiap impor, beserta barisnya di riwayat impor Anda.

journal.window.import.consent.removal.storage.total = ukuran total: { $storage }

journal.window.import.content.fallback.activity.numbered = Aktivitas { $number }

journal.window.import.content.fallback.audio = Impor audio

journal.window.import.content.fallback.conversation.numbered = Percakapan { $number }

journal.window.import.content.fallback.conversation.segment = Segmen percakapan

journal.window.import.content.fallback.event.untitled = Acara tanpa judul

journal.window.import.content.fallback.image = Impor gambar

journal.window.import.content.fallback.note = Catatan

journal.window.import.content.month.heading.count = { $quantity ->
   *[other] { $month } { $year }, { $count } item
}

journal.window.import.content.speaker.assistant = Asisten

journal.window.import.content.speaker.human = Manusia

journal.window.import.content.speaker.unknown = Tidak dikenal

journal.window.import.content.speaker.you = Anda

journal.window.import.content.type.audio = audio

journal.window.import.content.type.conversation = obrolan

journal.window.import.content.type.document = dokumen

journal.window.import.content.type.event = acara

journal.window.import.content.type.highlight.group = sorotan

journal.window.import.content.type.image = gambar

journal.window.import.content.type.note = catatan

journal.window.import.content.type.pdf = PDF

journal.window.import.day.one.conflicts = entri dengan versi yang bertentangan

journal.window.import.day.one.damaged = lampiran yang tidak dapat dibaca

journal.window.import.day.one.files = jurnal Anda tidak dapat membaca file dalam { $slot2 } ini. coba ekspor { $slot1 } baru.

journal.window.import.day.one.future = entri bertanggal setelah hari ini

journal.window.import.day.one.identity = entri tanpa ID { $slot1 }

journal.window.import.day.one.invalid = jurnal Anda tidak dapat membaca entri dalam ekspor ini. coba ekspor { $slot1 } baru.

journal.window.import.day.one.matched = entri yang sudah ada di jurnal Anda

journal.window.import.day.one.missing = lampiran yang tidak ada di ekspor

journal.window.import.day.one.removed = entri yang sebelumnya Anda keluarkan

journal.window.import.day.one.saved = jurnal Anda tidak dapat mengetahui di mana entri { $slot1 } telah disimpan.

journal.window.import.day.one.size = ekspor ini terlalu besar untuk dibaca. coba ekspor { $slot1 } yang lebih kecil.

journal.window.import.day.one.unlinked = file tanpa entri yang cocok

journal.window.import.day.one.unplaced = entri tanpa tanggal yang dapat dipakai

journal.window.import.day.one.unsupported = lampiran dalam format yang tidak dapat dibaca jurnal Anda

journal.window.import.day.one.verify = jurnal Anda tidak dapat memverifikasi lampiran dalam ekspor ini.

journal.window.import.day.one.version = jurnal Anda dapat membaca ekspor { $slot1 } { $slot2 } dalam format versi 1.0.

journal.window.import.daylio.added = { $count ->
   *[other] { $count } entri ditambahkan.
}

journal.window.import.daylio.choice.add = tambahkan { $sample } sebagai entri tersendiri

journal.window.import.daylio.choice.edit = perbarui { $sample } dengan entri Daylio ini

journal.window.import.daylio.choice.include = masukkan { $sample }

journal.window.import.daylio.choice.keep = pertahankan entri yang sudah ada di jurnal Anda untuk { $sample }

journal.window.import.daylio.choice.keep.on = pertahankan entri ini pada { $when }

journal.window.import.daylio.choice.move.to = pindahkan entri ini ke { $when }

journal.window.import.daylio.choice.omit = jangan sertakan { $sample }

journal.window.import.daylio.choice.replace = pindahkan { $sample } ke waktu yang ditampilkan dalam pratinjau ini.

journal.window.import.daylio.conflict = hari-hari tersebut berubah. tidak ada yang ditulis.

journal.window.import.daylio.days = { $count ->
   *[other] { $count } hari.
}

journal.window.import.daylio.edited = { $count ->
   *[other] { $count } entri diperbarui.
}

journal.window.import.daylio.fold.ask = { $when } terjadi dua kali. mana yang Anda maksud?

journal.window.import.daylio.fold.earlier = yang lebih awal

journal.window.import.daylio.fold.later = yang lebih lambat

journal.window.import.daylio.interrupted = impor berhenti sebelum selesai. file masih di sini untuk dicoba lagi.

journal.window.import.daylio.kept = file asli tetap di jurnal Anda.

journal.window.import.daylio.moved = { $count ->
   *[other] { $count } entri dipindahkan.
}

journal.window.import.daylio.page = halaman

journal.window.import.daylio.review.add = { $count ->
   *[other] { $count } entri akan ditambahkan.
}

journal.window.import.daylio.review.move = { $count ->
   *[other] { $count } entri akan dipindahkan.
}

journal.window.import.daylio.review.omit = { $count ->
   *[other] { $count } entri tidak akan disertakan.
}

journal.window.import.daylio.review.update = { $count ->
   *[other] { $count } entri akan diperbarui.
}

journal.window.import.daylio.row.date = tanggal di entri { $record } tidak dapat dibaca.

journal.window.import.daylio.row.fields = entri { $record } memiliki jumlah kolom berbeda dari header CSV.

journal.window.import.daylio.row.gap = perubahan waktu musim panas melewati waktu di entri { $record } pada zona waktu yang dipilih.

journal.window.import.daylio.row.time = waktu di entri { $record } tidak dapat dibaca.

journal.window.import.daylio.selection = salah satu pilihan impor Anda tidak lagi tersedia. tinjau pilihan Anda dan coba lagi.

journal.window.import.daylio.skipped = { $count ->
   *[other] { $count } entri tidak disertakan.
}

journal.window.import.daylio.stale = pratinjau ini tidak lagi cocok dengan jurnal Anda. tinjau impor lagi.

journal.window.import.daylio.unchanged = tidak ada entri baru yang ditambahkan.

journal.window.import.daylio.zone = zona waktu

journal.window.import.daylio.zone.unknown = zona waktu { $zone } tidak dikenali.

journal.window.import.detail.audio.gap.part = { $start } sampai { $end } dalam rekaman

journal.window.import.detail.audio.gap.recording = { $start } sampai { $end } dalam rekaman dari { $recorded }

journal.window.import.detail.audio.gap.said = { $quantity ->
   *[other] ada bagian dari { $count } rekaman yang tidak dapat dibaca, sehingga bagian itu tidak ada di jurnal Anda. bagian lain dari setiap rekaman itu ada di sana.
}

journal.window.import.detail.audio.gap.step.app = jika file aslinya masih ada di { $app }, putar file itu di sana untuk memeriksa bagian yang tidak ada. jurnal Anda tidak akan mencoba lagi.

journal.window.import.detail.audio.gap.step.file = jika Anda masih memiliki file aslinya, putar file itu untuk memeriksa bagian yang tidak ada. jurnal Anda tidak akan mencoba lagi.

journal.window.import.detail.content.attendees = { $quantity ->
   *[other] { $count } peserta
}

journal.window.import.detail.content.duration.minutes = { $minutes } mnt

journal.window.import.detail.content.highlights = { $quantity ->
   *[other] { $count } sorotan
}

journal.window.import.detail.content.messages = { $quantity ->
   *[other] { $count } pesan
}

journal.window.import.detail.content.summary.count = { $quantity ->
   *[other] { $source_name }, { $count } item
}

journal.window.import.detail.count.entities = { $quantity ->
   *[other] { $count } entitas
}

journal.window.import.detail.count.entries = { $quantity ->
   *[other] { $count } entri
}

journal.window.import.detail.count.files = { $quantity ->
   *[other] { $count } file
}

journal.window.import.detail.details.label = detail

journal.window.import.detail.duration.completed.day = { $quantity ->
   *[other] selesai dalam { $count } hari
}

journal.window.import.detail.duration.completed.hour = { $quantity ->
   *[other] selesai dalam { $count } jam
}

journal.window.import.detail.duration.completed.minute = { $quantity ->
   *[other] selesai dalam { $count } menit
}

journal.window.import.detail.duration.completed.short = selesai dalam kurang dari satu menit

journal.window.import.detail.duration.elapsed.day = { $quantity ->
   *[other] { $count } hari
}

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
   *[other] { $count } jam
}

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
   *[other] { $count } menit
}

journal.window.import.detail.duration.elapsed.short = kurang dari satu menit

journal.window.import.detail.failed.lead.detect = impor ini gagal saat memeriksa file.

journal.window.import.detail.failed.lead.execution = impor ini gagal saat memproses file.

journal.window.import.detail.failed.lead.generic = impor ini gagal saat diproses.

journal.window.import.detail.failed.lead.publication = impor ini gagal saat menyimpan ke jurnal Anda.

journal.window.import.detail.failed.lead.timeout = impor ini melewati batas waktu sebelum selesai.

journal.window.import.detail.heading.timestamp = impor: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
   *[other] { $count } hari data tubuh disembunyikan di arsip, jadi juga disembunyikan di jurnal ini.
}

journal.window.import.detail.merge.clock.hours = { $quantity ->
   *[other] { $count } jam data { $source } mungkin tampil pada waktu yang salah: disimpan di zona waktu berbeda dari yang disimpan jurnal ini untuk { $source }.
}

journal.window.import.detail.merge.clock.under.hour = kurang dari satu jam data { $source } mungkin tampil pada waktu yang salah: disimpan di zona waktu berbeda dari yang disimpan jurnal ini untuk { $source }.

journal.window.import.detail.merge.copied = { $quantity ->
   *[other] { $count } disalin
}

journal.window.import.detail.merge.entities.created = { $quantity ->
   *[other] { $count } dibuat
}

journal.window.import.detail.merge.entities.merged = { $quantity ->
   *[other] { $count } digabungkan
}

journal.window.import.detail.merge.errored = { $quantity ->
   *[other] { $count } mengalami kesalahan
}

journal.window.import.detail.merge.facets.created = { $quantity ->
   *[other] { $count } dibuat
}

journal.window.import.detail.merge.facets.merged = { $quantity ->
   *[other] { $count } digabungkan
}

journal.window.import.detail.merge.imports.copied = { $quantity ->
   *[other] { $count } disalin
}

journal.window.import.detail.merge.imports.skipped = { $quantity ->
   *[other] { $count } dilewati
}

journal.window.import.detail.merge.links.left.out = { $quantity ->
   *[other] { $count } kaitan entitas tidak disertakan
}

journal.window.import.detail.merge.owner.collision = jurnal ini milik { $journal_owner }, dan jurnal yang diimpor menandai { $archive_owner } sebagai pemiliknya. pemilik jurnal ini tidak berubah; orang tersebut dimasukkan sebagai entitas biasa.

journal.window.import.detail.merge.owner.collision.staged = jurnal ini milik { $journal_owner }, dan jurnal yang diimpor menandai { $archive_owner } sebagai pemiliknya. pemilik jurnal ini tidak berubah; detail orang tersebut ditahan dan tidak ditambahkan.

journal.window.import.detail.merge.skipped = { $quantity ->
   *[other] { $count } dilewati
}

journal.window.import.detail.merge.staged = { $quantity ->
   *[other] { $count } ditahan, tidak ditambahkan
}

journal.window.import.detail.merge.staged.omitted = { $quantity ->
   *[other] { $count } lainnya ditahan
}

journal.window.import.detail.outcome.next.check.before.reimport = periksa jurnal Anda untuk melihat apakah ada bagian dari file ini yang sudah ada di sana sebelum mengimpornya lagi.

journal.window.import.detail.outcome.next.detect = periksa apakah file dapat dibuka dengan normal dan formatnya didukung, lalu coba impor lagi.

journal.window.import.detail.outcome.next.execution = periksa apakah file dapat dibuka dengan normal dan formatnya didukung, lalu periksa jurnal Anda sebelum mengimpornya lagi.

journal.window.import.detail.outcome.next.failed.generic = periksa file dan jurnal Anda, lalu coba impor lagi.

journal.window.import.detail.outcome.next.interrupted = jurnal Anda mungkin dimulai ulang saat impor ini berjalan. periksa apakah ada bagian dari file ini yang sudah ada di sana sebelum mengimpornya lagi.

journal.window.import.detail.outcome.next.publication.failed = periksa apakah jurnal Anda memiliki ruang kosong, dan periksa apakah ada bagian dari file ini yang sudah ada di sana sebelum mengimpornya lagi.

journal.window.import.detail.outcome.next.reload.or.check = muat ulang halaman ini, atau periksa jurnal Anda untuk melihat apakah ada bagian dari file ini yang sudah ada di sana.

journal.window.import.detail.outcome.next.timeout = periksa jurnal Anda untuk melihat apakah ada bagian dari file ini yang sudah ada di sana sebelum mencoba lagi.

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
   *[other] { $count } halaman tidak dapat diekstraksi
}

journal.window.import.detail.preview.recordings = { $recording_quantity ->
   *[other] { $day_quantity ->
       *[other] { $recordings } segmen dalam { $days } hari
    }
}

journal.window.import.detail.provenance.importer = pengimpor { $source_type }

journal.window.import.detail.provenance.processed = diproses { $finished_at }

journal.window.import.detail.unavailable.lead.storage = jurnal Anda tidak dapat memeriksa status tersimpan impor ini.

journal.window.import.detail.unconfirmed.lead.finalization = jurnal Anda tidak dapat memastikan impor ini selesai.

journal.window.import.detail.unconfirmed.lead.interrupted = impor ini terputus sebelum selesai.

journal.window.import.detail.unconfirmed.lead.publication = jurnal Anda tidak dapat memastikan impor ini selesai disimpan.

journal.window.import.detail.unconfirmed.lead.timeout = impor ini melewati batas waktu sebelum jurnal Anda dapat memastikannya selesai.

journal.window.import.drop.already.imported = sudah ada di jurnal Anda.

journal.window.import.drop.analyzing = memeriksa { $filename }…

journal.window.import.drop.aria = lepaskan file untuk diimpor

journal.window.import.drop.choose = pilih file…

journal.window.import.drop.clear = bersihkan

journal.window.import.drop.confirm.cta = konfirmasi detail

journal.window.import.drop.continue.cta = lanjutkan dengan { $source }

journal.window.import.drop.error.generic = tidak dapat membaca file ini. coba lagi.

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = lepaskan file di sini

journal.window.import.drop.open.existing = buka impor yang ada

journal.window.import.drop.override.error = tidak dapat mengganti pengimpor. coba lagi.

journal.window.import.drop.override.label = pengimpor salah?

journal.window.import.drop.override.saving = mengganti pengimpor…

journal.window.import.drop.paste = tempel teks

journal.window.import.drop.recognized = dikenali sebagai { $source } · { $filename }

journal.window.import.drop.review.cta = tinjau sebelum mengimpor

journal.window.import.drop.subtitle = Day One, Google Takeout, ChatGPT, PDF, audio, atau gambar. jurnal Anda mengenali jenisnya.

journal.window.import.drop.sync.prompt.ics.body = Anda dapat memasukkan acara kalender secara terus-menerus dari aplikasi solstone di iphone, ipad, atau android, atau mengimpor file ini sekali.

journal.window.import.drop.sync.prompt.ics.heading = masukkan acara kalender secara terus-menerus, atau impor file ini sekali?

journal.window.import.drop.sync.prompt.ics.once = impor file ini sekali

journal.window.import.drop.sync.prompt.ics.sync = lihat kalender di sumber

journal.window.import.field.label.context = konteks

journal.window.import.field.label.date = tanggal

journal.window.import.field.label.keep.originals = simpan file asli

journal.window.import.field.label.manifest.filename = nama file manifes

journal.window.import.field.label.source = sumber

journal.window.import.field.label.time.zone.in.recording.filenames = zona waktu di nama file rekaman

journal.window.import.field.placeholder.e.g.paste.from.notes.app = mis. tempel dari aplikasi catatan

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = mis. makan siang rae bersama joe

journal.window.import.field.placeholder.e.g.weekly.planning = mis. perencanaan mingguan

journal.window.import.field.placeholder.paste.text.here = tempel teks di sini…

journal.window.import.field.placeholder.search.items = cari item…

journal.window.import.guide.apple.health.line1 = dapatkan ekspor { $slot1 } Anda

journal.window.import.guide.apple.health.line11 = sebelum mengimpor

journal.window.import.guide.apple.health.line13 = impor ini membaca olahraga, tidur, menit kesadaran, detak jantung dan pengukuran lainnya, total harian seperti langkah dan jarak, serta entri tercatat seperti makanan dan gejala. semua bagian lain dalam ekspor tidak disertakan, dan ringkasan menyebutkan jenis item lain yang dilewati. data ini disimpan di folder jurnal Anda, sehingga ikut ke mana pun folder tersebut disalin, dan cadangan terenkripsi, jika Anda menggunakannya, menyertakannya. file ekspornya sendiri tidak disimpan setelah impor.

journal.window.import.guide.apple.health.line15 = mengimpor ekspor yang sama lagi hanya mengembalikan apa yang Anda hapus, dan ekspor yang lebih baru juga menambahkan yang baru. hari yang Anda sembunyikan di tampilan data tubuh tetap tersembunyi.

journal.window.import.guide.apple.health.line3.v2 = di iphone Anda, buka app **Kesehatan**

journal.window.import.guide.apple.health.line4.v2 = ketuk **Rangkuman**, lalu foto atau inisial Anda di kanan atas

journal.window.import.guide.apple.health.line5.v2 = ketuk **Ekspor Semua Data Kesehatan**, lalu **Ekspor**. riwayat yang panjang dapat memakan waktu cukup lama, jadi biarkan aplikasi tetap terbuka sampai selesai

journal.window.import.guide.apple.health.line6 = kirim { $slot1 } ke perangkat yang Anda gunakan untuk mengunggah. { $slot2 } ke mac, atau menyimpannya di File dan menyalinnya, keduanya dapat dilakukan

journal.window.import.guide.apple.health.line7 = unggah di sini

journal.window.import.guide.apple.health.line9 = jika ekspor selesai hampir seketika dan filenya sangat kecil, berarti tidak berhasil. ekspor lagi.

journal.window.import.guide.apple.journal.line1 = dapatkan ekspor { $slot1 } Anda

journal.window.import.guide.apple.journal.line11 = mengimpor ekspor yang sama lagi melewati entri, foto, dan rekaman yang sudah ada di sini, dan ekspor yang lebih baru menambahkan yang berubah atau baru. file ekspornya sendiri tidak disimpan setelah impor.

journal.window.import.guide.apple.journal.line3.v2 = di iphone atau ipad Anda, buka **Pengaturan**, ketuk **App**, ketuk **Jurnal**, lalu ketuk **Ekspor Semua Entri Jurnal** dan simpan folder { $slot1 } ke **File**.

journal.window.import.guide.apple.journal.line4.v2 = di mac Anda, buka **Jurnal**, pilih **File > Ekspor**, dan simpan folder { $slot1 }.

journal.window.import.guide.apple.journal.line5 = kompres folder { $slot1 } menjadi .zip untuk diunggah di sini, atau impor folder tersebut melalui aplikasi solstone di iphone, ipad, atau mac Anda.

journal.window.import.guide.apple.journal.line7 = sebelum mengimpor

journal.window.import.guide.apple.journal.line9 = impor ini membaca entri, pertanyaan, suasana hati, tempat, kartu olahraga, foto, dan rekaman suara Anda. rekaman suara ditranskripsi di latar belakang. untuk menyertakan foto HEIC, impor folder melalui aplikasi solstone di iphone, ipad, atau mac Anda, yang mengonversinya ke JPEG sebelum masuk ke jurnal Anda. mengunggah .zip secara langsung melewati foto HEIC dan memberi tahu Anda berapa banyak yang tidak disertakan.

journal.window.import.guide.chatgpt.line1 = ekspor riwayat { $slot1 } Anda

journal.window.import.guide.chatgpt.line3 = buka [{ $slot1 }]({ $slot2 })

journal.window.import.guide.chatgpt.line4 = klik ikon profil Anda di sudut kiri bawah

journal.window.import.guide.chatgpt.line5 = pilih { $slot1 }

journal.window.import.guide.chatgpt.line6 = buka { $slot1 }

journal.window.import.guide.chatgpt.line7 = klik { $slot1 }

journal.window.import.guide.chatgpt.line8 = Anda akan menerima email berisi tautan unduhan. ini mungkin memakan waktu beberapa menit

journal.window.import.guide.chatgpt.line9 = unduh file { $slot1 } dari email

journal.window.import.guide.claude.line1 = ekspor riwayat { $slot1 } Anda

journal.window.import.guide.claude.line3 = buka [{ $slot1 }]({ $slot2 })

journal.window.import.guide.claude.line4 = klik ikon profil Anda di sudut kiri bawah

journal.window.import.guide.claude.line5 = pilih { $slot1 }

journal.window.import.guide.claude.line6 = buka { $slot1 } di bilah samping, lalu gulir ke bagian { $slot2 }

journal.window.import.guide.claude.line7 = klik { $slot1 }

journal.window.import.guide.claude.line8 = Anda akan menerima email berisi tautan unduhan

journal.window.import.guide.claude.line9 = unduh file { $slot1 } dari email

journal.window.import.guide.day.one.copy = menyimpan file asli akan menyimpan seluruh { $slot1 }, termasuk entri di luar tanggal yang Anda pilih.

journal.window.import.guide.day.one.export = di { $slot1 }, ekspor jurnal Anda sebagai { $slot2 } dan sertakan media yang ingin Anda masukkan. biarkan ekspor tetap terkompresi (ZIP).

journal.window.import.guide.day.one.review = setelah jurnal Anda memeriksa { $slot1 }, pilih rentang tanggal untuk melihat berapa hari yang akan diubah oleh impor.

journal.window.import.guide.daylio.export = di { $slot1 }, buka { $slot2 }, lalu { $slot3 }, dan pilih { $slot4 }.

journal.window.import.guide.daylio.media = foto dan memo suara tetap di { $slot1 }. { $slot2 } mencakup entri Anda sebagai teks.

journal.window.import.guide.daylio.share = bagikan file ke aplikasi solstone atau pilih di sini.

journal.window.import.guide.daylio.title = dapatkan ekspor { $slot1 } Anda

journal.window.import.guide.facebook.download = { $slot1 } memberi tahu Anda saat file Anda siap. segera unduh karena tautannya akan kedaluwarsa.

journal.window.import.guide.facebook.encrypted = obrolan { $slot1 } yang dienkripsi ujung ke ujung hadir dalam unduhan terpisah. impor ini tidak dapat memasukkan { $slot2 } tersebut.

journal.window.import.guide.facebook.format = pilih { $slot1 } sebagai format dan semua waktu sebagai rentang tanggal. pengaturan tersebut mungkin diatur ke pilihan lain.

journal.window.import.guide.facebook.left = jurnal Anda menyimpan salinan kecil gambar di postingan dan album Anda, serta gambar di obrolan Anda jika Anda memilihnya. impor ini tidak memasukkan video, pesan suara { $slot1 }, atau gambar ukuran penuh.

journal.window.import.guide.facebook.open = di { $slot1 }, buka pengaturan dan cari opsi untuk mengekspor informasi Anda. pilih untuk mengekspornya ke perangkat Anda.

journal.window.import.guide.facebook.several = jika Anda mendapat lebih dari satu { $slot1 }, mulai dengan yang berisi postingan atau obrolan Anda. Anda dapat menambahkan yang hanya berisi gambar dan video ke impor tersebut sebelum memulai impor.

journal.window.import.guide.facebook.sign.in = jurnal Anda tidak menyimpan { $slot1 } setelah impor. file yang Anda unduh dapat berisi akses masuk { $slot2 } yang tersimpan, jadi hapus setelah Anda selesai.

journal.window.import.guide.gemini.line1 = ekspor riwayat { $slot1 } Anda

journal.window.import.guide.gemini.line10 = unduh file { $slot1 } saat sudah siap

journal.window.import.guide.gemini.line3 = buka [{ $slot1 }]({ $slot2 })

journal.window.import.guide.gemini.line4 = klik { $slot1 }

journal.window.import.guide.gemini.line5 = gulir ke bawah dan pilih hanya { $slot1 }

journal.window.import.guide.gemini.line6 = klik { $slot1 }, lalu batalkan semua pilihan kecuali { $slot2 }

journal.window.import.guide.gemini.line7 = klik { $slot1 }, lalu gulir ke bawah dan klik { $slot2 }

journal.window.import.guide.gemini.line8 = pilih { $slot1 }, jenis file { $slot2 }, dan ukuran yang Anda inginkan

journal.window.import.guide.gemini.line9 = klik { $slot1 }. ini mungkin memakan waktu beberapa menit hingga beberapa jam, tergantung pada riwayat Anda

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = pilih kalender yang ingin Anda ekspor di bilah samping

journal.window.import.guide.ics.line11 = buka { $slot1 }

journal.window.import.guide.ics.line12 = simpan file { $slot1 }

journal.window.import.guide.ics.line13 = unggah di sini

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = buka [{ $slot1 } Calendar]({ $slot2 })

journal.window.import.guide.ics.line18 = buka { $slot1 }

journal.window.import.guide.ics.line19 = pilih { $slot1 }

journal.window.import.guide.ics.line20 = di bawah { $slot1 }, pilih kalender dan pilih { $slot2 }

journal.window.import.guide.ics.line21 = klik tautan { $slot1 } untuk mengunduh

journal.window.import.guide.ics.line22 = unggah file { $slot1 } di sini

journal.window.import.guide.ics.line3 = buka [Pengaturan { $slot1 }]({ $slot2 })

journal.window.import.guide.ics.line4 = klik { $slot1 }. tindakan ini mengunduh file { $slot2 } berisi file { $slot3 } untuk setiap kalender

journal.window.import.guide.ics.line5 = unggah file { $slot1 } di sini

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = buka aplikasi { $slot1 } di Mac Anda

journal.window.import.guide.journal.archive.line1 = memindahkan jurnal

journal.window.import.guide.journal.archive.line3 = di jurnal yang ingin Anda pindahkan, buka layar impornya.

journal.window.import.guide.journal.archive.line4 = pilih { $slot1 } dan pilih { $slot2 }.

journal.window.import.guide.journal.archive.line5 = bawa file { $slot1 } yang diunduh ke jurnal ini.

journal.window.import.guide.journal.archive.line6 = unggah { $slot1 } di sini, pilih { $slot2 } untuk memeriksa hari yang dikandungnya, lalu pilih { $slot3 } untuk menggabungkannya.

journal.window.import.guide.journal.archive.line8 = jika jurnal lain ada di komputer lain, unduh { $slot1 } dari layar impor jurnal itu terlebih dahulu, lalu unggah di sini.

journal.window.import.guide.journal.archive.v2.heading = gabungkan ekspor jurnal lain

journal.window.import.guide.journal.archive.v2.intro = penggabungan menambahkan data ke jurnal ini; tidak dapat mengembalikan apa pun ke keadaan sebelumnya.

journal.window.import.guide.journal.archive.v2.note = file .zip tersebut adalah salinan jurnal Anda yang dapat dibaca. hapus dari unduhan Anda setelah penggabungan selesai.

journal.window.import.guide.journal.archive.v2.step1 = di jurnal yang lain, buka ekspor untuk menyiapkan salinan .zip lengkap.

journal.window.import.guide.journal.archive.v2.step2 = bawa file .zip tersebut ke komputer ini dan unggah di bawah.

journal.window.import.guide.journal.archive.v2.step3 = pilih pratinjau untuk memeriksa isinya, lalu konfirmasi untuk menggabungkannya ke jurnal ini.

journal.window.import.guide.linkedin.also = impor ini juga memasukkan artikel, rekomendasi, dan profil Anda, serta obrolan tempat Anda menulis.

journal.window.import.guide.linkedin.choose = pilih arsip data yang lebih besar, lalu ajukan permintaan. pilihan yang lebih kecil tidak menyertakan postingan, komentar, dan reaksi Anda.

journal.window.import.guide.linkedin.discard = jurnal Anda tidak menyimpan { $slot1 } setelah impor. file yang Anda unduh mungkin masih berisi pesan dan detail akun Anda, jadi hapus setelah Anda selesai.

journal.window.import.guide.linkedin.download = segera unduh { $slot1 } setelah menerima email itu. tautan berhenti bekerja setelah 72 jam.

journal.window.import.guide.linkedin.left = impor ini tidak memasukkan gambar atau video, atau file yang dikirim dalam pesan.

journal.window.import.guide.linkedin.open = di komputer, buka pengaturan privasi data di { $slot1 } dan cari opsi untuk mendapatkan salinan data Anda.

journal.window.import.guide.linkedin.wait = { $slot1 } dapat mengirim satu email dalam beberapa menit dan satu lagi hingga dua hari kemudian. tunggu email kedua, yang berisi semuanya.

journal.window.import.guide.mem.also = setiap catatan masuk ke hari saat Anda membuatnya di { $slot1 }, beserta nama koleksinya. gambarnya masuk ke hari yang sama. transkrip rapat masuk jika ada di dalam catatan, atau di file teks yang ditautkan catatan.

journal.window.import.guide.mem.choose = pilih "{ $slot1 }" dan mulai ekspor.

journal.window.import.guide.mem.discard = jurnal Anda menghapus salinan { $slot1 } miliknya setelah impor. simpan file yang Anda unduh. { $slot2 } tutup pada 15 Januari 2027, dan Anda tidak dapat mengekspor lagi setelah itu.

journal.window.import.guide.mem.download = saat sudah siap, unduh { $slot1 } dan masukkan apa adanya. jangan diekstrak.

journal.window.import.guide.mem.left = rekaman, PDF, dan file lainnya belum masuk. untuk menyimpan rekaman Anda, buat ekspor kedua dengan rekaman audio dipilih, dan simpan { $slot1 } tersebut.

journal.window.import.guide.mem.open = di { $slot1 } pada komputer, buka pengaturan, pilih "{ $slot2 }", lalu "{ $slot3 }".

journal.window.import.guide.step.number = langkah { $step_number }

journal.window.import.guide.strava.line1 = dapatkan unduhan { $slot1 } Anda

journal.window.import.guide.strava.line10 = unduhan dapat berukuran besar, karena berisi foto Anda dan lainnya. impor ini hanya membuka daftar olahraga Anda di dalamnya, { $slot1 }. jika Anda lebih memilih tidak mengunggah sisanya, ekstrak lalu unggah hanya file itu.

journal.window.import.guide.strava.line12 = sebelum mengimpor

journal.window.import.guide.strava.line14 = olahraga ini disimpan di folder jurnal Anda, sehingga ikut ke mana pun folder tersebut disalin, dan cadangan terenkripsi, jika Anda menggunakannya, menyertakannya. unduhan { $slot1 } Anda sendiri tidak disimpan setelah impor.

journal.window.import.guide.strava.line3 = masuk di strava.com dari komputer. { $slot1 } hanya menawarkan unduhan di situs webnya, bukan di aplikasinya

journal.window.import.guide.strava.line4 = arahkan kursor ke nama Anda di kanan atas dan pilih { $slot1 }

journal.window.import.guide.strava.line5 = pilih { $slot1 }, lalu { $slot2 } di bawah { $slot3 }

journal.window.import.guide.strava.line6 = pilih { $slot1 }

journal.window.import.guide.strava.line7 = { $slot1 } mengirim email berisi tautan kepada Anda. ini mungkin memakan waktu beberapa jam. unduh file { $slot2 }

journal.window.import.guide.strava.line8 = unggah di sini

journal.window.import.handoff.busy = aplikasi masih menambahkan file. coba lagi sebentar lagi.

journal.window.import.handoff.cancelled = tidak ada file yang dipilih

journal.window.import.handoff.date = pilih tanggal, atau kosongkan untuk membiarkan jurnal Anda memilih.

journal.window.import.handoff.delivered = { $name } sampai di jurnal Anda

journal.window.import.handoff.device = dari { $device }

journal.window.import.handoff.health.expiry = tinjau ekspor ini dalam satu jam, sebelum jurnal Anda menghapus salinan yang menunggu.

journal.window.import.handoff.health.review = tinjau impor Apple Health

journal.window.import.handoff.health.unavailable = tidak dapat membuka ekspor ini. pilih lagi untuk meninjaunya.

journal.window.import.handoff.notebook = nama buku catatan (opsional)

journal.window.import.handoff.origin.android = dari aplikasi solstone untuk android

journal.window.import.handoff.origin.browser = dari browser Anda

journal.window.import.handoff.origin.cli = dari baris perintah

journal.window.import.handoff.origin.desktop = dari komputer

journal.window.import.handoff.origin.ios = dari aplikasi solstone untuk iphone dan ipad

journal.window.import.handoff.origin.linux = dari aplikasi solstone untuk linux

journal.window.import.handoff.origin.macos = dari aplikasi solstone untuk mac

journal.window.import.handoff.origin.mobile = dari perangkat seluler

journal.window.import.handoff.origin.windows = dari aplikasi solstone untuk windows

journal.window.import.handoff.refused = aplikasi tidak dapat menambahkan file ini. coba lagi.

journal.window.import.handoff.sending = mengirim { $name }

journal.window.import.handoff.waiting = menunggu untuk mengirim { $name }

journal.window.import.history.archive.left.out = { $quantity ->
   *[other] { $count } file tidak disertakan
}

journal.window.import.history.archive.processing = { $quantity ->
   *[other] { $count } menunggu diproses
}

journal.window.import.history.archive.rejected = { $quantity ->
   *[other] { $count } bagian ditolak
}

journal.window.import.history.archive.remaining = { $quantity ->
   *[other] { $count } tersisa untuk disimpan
}

journal.window.import.history.archive.saved = { $quantity ->
   *[other] { $count } bagian tersimpan
}

journal.window.import.history.archive.unavailable = { $quantity ->
   *[other] { $count } tidak tersedia
}

journal.window.import.history.count.entries.unknown = { $import_quantity ->
   *[other] { $imports } impor, jumlah tidak tersedia.
}

journal.window.import.history.count.imports = { $import_quantity ->
   *[other] { $imports } impor
}

journal.window.import.history.count.summary = { $import_quantity ->
   *[other] { $entry_quantity ->
       *[other] { $imports } impor, { $entries } entri.
    }
}

journal.window.import.history.label.added = ditambahkan

journal.window.import.history.load.more.count = { $total_quantity ->
   *[other] { $shown_quantity ->
       *[other] muat lainnya ({ $shown_count } dari { $total_count } ditampilkan)
    }
}

journal.window.import.history.stalled.import = macet: tidak ada pembaruan selama 10 menit. ID impor: { $import_id }.

journal.window.import.import.delete.copy.back.back = kembali

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = data tubuh yang dimasukkannya

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = ini sedang dipindahkan atau dihapus permanen. muat ulang satu menit lagi untuk memeriksa.

journal.window.import.import.delete.copy.cancel.cancel = batal

journal.window.import.import.delete.copy.delete.delete = hapus

journal.window.import.import.delete.copy.done.done = selesai

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = ini tidak dihapus permanen karena masih diimpor. coba lagi setelah selesai.

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = ini tidak dihapus permanen. coba lagi.

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = hari yang Anda sembunyikan di tampilan data tubuh tetap tersembunyi saat Anda mengimpor atau menyinkronkannya lagi.

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = ini tidak dipindahkan karena masih diimpor. coba lagi setelah selesai.

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = mungkin sudah kembali di jurnal Anda. muat ulang untuk memeriksa.

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = mungkin sudah dihapus permanen. muat ulang untuk memeriksa.

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = mungkin sudah ada di tong sampah. muat ulang untuk memeriksa.

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = sudah kembali di jurnal Anda.

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = ada di tong sampah. Anda dapat mencoba lagi dari sana.

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = masih ada di tong sampah. Anda dapat mencoba lagi dari sana.

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = masih ada di jurnal Anda.

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = mungkin sudah kembali di jurnal Anda. muat ulang untuk memeriksa.

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = mungkin sudah dihapus permanen. muat ulang untuk memeriksa.

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = mungkin sudah ada di tong sampah. muat ulang untuk memeriksa.

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = sudah kembali di jurnal Anda.

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = masih ada di tong sampah. Anda dapat mencoba lagi dari sana.

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = segmen apa pun miliknya yang menunggu secara terpisah di tong sampah akan dihapus permanen bersamanya.

journal.window.import.import.delete.copy.opentrash.open.trash = buka tong sampah

journal.window.import.import.delete.copy.originals.go.many = media asli dari segmen impor tersebut yang berada di tong sampah akan dihapus permanen bersamanya.

journal.window.import.import.delete.copy.originals.go.one = media asli dari segmen impor itu yang berada di tong sampah akan dihapus permanen bersamanya.

journal.window.import.import.delete.copy.originals.stay.many = file asli yang rusak dari segmennya tetap berada di tong sampah sampai tanggal penghapusan permanennya. setelah impor tersebut dihapus permanen, Anda tidak dapat memulihkannya.

journal.window.import.import.delete.copy.originals.stay.one = file asli yang rusak dari segmennya tetap berada di tong sampah sampai tanggal penghapusan permanennya. setelah impor itu dihapus permanen, Anda tidak dapat memulihkannya.

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = file asli apa pun yang disimpannya

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = ini tidak dipindahkan. coba lagi.

journal.window.import.import.delete.copy.recover.recover = pulihkan

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = barisnya di riwayat impor Anda

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = segmen yang dimasukkannya

journal.window.import.import.delete.copy.select.select = pilih

journal.window.import.import.delete.copy.selectall.select.all = pilih semua

journal.window.import.import.delete.copy.shared.note = item ini dibiarkan karena catatan jurnal Anda tentang entri pukul { $time } pada { $day } rusak. entri tersebut, yang dibagikan dengan impor lain, mungkin merupakan satu-satunya salinan yang tersisa. hapus entri itu di tampilan kenangan, lalu coba lagi.

journal.window.import.import.delete.copy.title.couldn.t.erase.those = tidak dapat menghapus permanen item tersebut

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = tidak dapat memindahkannya ke tong sampah

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = tidak dapat memindahkan item tersebut ke tong sampah

journal.window.import.import.delete.copy.title.couldn.t.recover.those = tidak dapat memulihkan item tersebut

journal.window.import.import.delete.copy.title.moved.to.the.trash = dipindahkan ke tong sampah

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = jurnal Anda tidak menjawab

journal.window.import.import.delete.copy.waits.erase = item ini tidak dihapus permanen karena impor atau penghapusan lain masih berjalan. coba lagi setelah selesai.

journal.window.import.import.delete.copy.waits.move = item ini tidak dipindahkan karena impor atau penghapusan lain masih berjalan. coba lagi setelah selesai.

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = olahraga yang dimasukkannya

journal.window.import.import.source.names.audio.archive.audio.archive = koleksi audio

journal.window.import.import.source.names.audio.audio.folder = folder audio

journal.window.import.import.source.names.document.document = dokumen

journal.window.import.import.source.names.ics.calendar = kalender

journal.window.import.import.source.names.image.image = gambar

journal.window.import.import.source.names.journal.archive.journal = jurnal

journal.window.import.import.source.names.quick.quick.import = impor cepat

journal.window.import.import.source.names.recording.meeting.audio = audio rapat

journal.window.import.import.source.names.text.text = teks

journal.window.import.import.view.choose.the.time.zone.in.the = pilih zona waktu di nama file rekaman, atau masukkan nama file manifes.

journal.window.import.import.view.could.not.read.the.archive.size = tidak dapat membaca ukuran arsip

journal.window.import.import.view.could.not.read.the.import.size = tidak dapat membaca ukuran impor

journal.window.import.import.view.import.failed = impor gagal

journal.window.import.import.view.import.status.unavailable = status impor tidak tersedia

journal.window.import.import.view.import.unconfirmed = impor belum terkonfirmasi

journal.window.import.import.view.nothing.new = tidak ada yang baru

journal.window.import.import.view.path.not.found = Jalur tidak ditemukan

journal.window.import.import.view.please.enter.the.path.to.your = Silakan masukkan jalur folder Anda.

journal.window.import.import.view.please.select.a.file.to.import = Silakan pilih file untuk diimpor.

journal.window.import.import.view.recordings.saved = impor tersimpan

journal.window.import.import.view.recordings.saved.processing.continues = rekaman tersimpan; pemrosesan berlanjut

journal.window.import.import.view.validation.failed = Validasi gagal

journal.window.import.journal.archive.confirm.action = gabungkan ke jurnal

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
   *[other] menambahkan { $days } hari, orang, faset, dan impor ke jurnal ini. penggabungan ini tidak dapat diurungkan atau dihapus sebagai satu impor, dan pengaturan, koneksi, serta cadangan jurnal ini tetap seperti semula.
}

journal.window.import.journal.archive.confirm.body.generic = menambahkan hari, orang, faset, dan impor ke jurnal ini. penggabungan ini tidak dapat diurungkan atau dihapus sebagai satu impor, dan pengaturan, koneksi, serta cadangan jurnal ini tetap seperti semula.

journal.window.import.journal.archive.confirm.cancel = biarkan terpisah

journal.window.import.journal.archive.confirm.title = gabungkan ekspor ini ke jurnal Anda?

journal.window.import.journal.archive.start.merge = mulai penggabungan

journal.window.import.keep.description = masukkan catatan, daftar periksa, lampiran Google Keep, dan blog Blogger Anda dari ekspor Google Takeout

journal.window.import.keep.guide = di Google Takeout, pilih Keep, Blogger, atau keduanya lalu ekspor sebagai ZIP. pilih ZIP tersebut di sini untuk meninjau apa yang masuk. untuk catatan Keep, Anda juga dapat memilih apakah akan menyimpan salinan lampirannya.

journal.window.import.keep.name = Google Takeout

journal.window.import.keep.pick = pilih ZIP Google Takeout Anda

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.leave.file.question = file yang Anda pilih belum diimpor. jika Anda meninggalkan halaman ini sekarang, Anda perlu memilihnya lagi. tetap tinggalkan halaman ini?

journal.window.import.link.label.back.to.imports = ← kembali ke impor

journal.window.import.link.label.back.to.sources = ← kembali ke sumber

journal.window.import.link.label.browse.by.kind = telusuri menurut jenis

journal.window.import.link.label.browse.what.was.imported = telusuri yang sudah diimpor →

journal.window.import.link.label.choose.a.source = pilih sumber →

journal.window.import.link.label.download.this.journal = unduh jurnal ini

journal.window.import.link.label.import.another.source = impor sumber lain

journal.window.import.link.label.open.export = buka ekspor

journal.window.import.link.label.see.it.in.the.body.app = lihat di tampilan data tubuh →

journal.window.import.link.label.see.when.your.devices.last.added.something = lihat kapan perangkat Anda terakhir menambahkan data →

journal.window.import.link.label.view.import.details = lihat detail impor

journal.window.import.link.label.view.imported.content = lihat konten yang diimpor

journal.window.import.option.label.all.months = semua bulan

journal.window.import.option.label.all.sources = semua sumber

journal.window.import.option.label.choose.a.time.zone = pilih zona waktu

journal.window.import.owner.desc.import.from.any.source.above = impor dari sumber mana pun di atas.

journal.window.import.owner.heading.couldn.t.load.your.import.history = tidak dapat memuat riwayat impor Anda

journal.window.import.owner.heading.no.imports.match.this.filter = tidak ada impor yang cocok dengan filter ini

journal.window.import.owner.heading.no.imports.yet = belum ada impor

journal.window.import.owner.message.check.your.import.history.before.trying = periksa riwayat impor Anda sebelum mencoba lagi.

journal.window.import.owner.title.upload.interrupted = unggahan terputus

journal.window.import.ox.detail.add.zip.adding = menambahkan gambar dari { $slot1 } tersebut…

journal.window.import.ox.detail.add.zip.button = tambahkan { $slot1 } lain

journal.window.import.ox.detail.add.zip.done = Anda menambahkan satu { $slot1 } berisi gambar ke impor ini.

journal.window.import.ox.detail.add.zip.hint = { $slot2 } dapat membagi satu ekspor menjadi beberapa { $slot1 }. tambahkan yang hanya berisi gambar dan video di sini sebelum Anda memulai impor.

journal.window.import.ox.detail.back.to.imports = kembali ke impor

journal.window.import.ox.detail.checking = memeriksa isi { $name }…

journal.window.import.ox.detail.context.hint = catatan singkat tentang isi ini, agar lebih mudah ditemukan nanti

journal.window.import.ox.detail.context.label = konteks (opsional)

journal.window.import.ox.detail.discard.body = tindakan ini mengeluarkan file yang impornya belum dimulai dari jurnal Anda. belum ada yang diimpor.

journal.window.import.ox.detail.discard.button = buang salinan yang menunggu

journal.window.import.ox.detail.discard.cancel = batal

journal.window.import.ox.detail.discard.confirm = buang

journal.window.import.ox.detail.discard.title = buang salinan yang menunggu ini?

journal.window.import.ox.detail.expired.badge = kedaluwarsa

journal.window.import.ox.detail.expired.body = salinan yang menunggu ini dihapus setelah satu jam tanpa dimulai.

journal.window.import.ox.detail.expired.recovery = jika Anda menambahkannya dari aplikasi solstone, buka impor di sana untuk mengirimnya lagi, atau kembali ke impor untuk memilih file itu lagi.

journal.window.import.ox.detail.expiry.note = jika Anda pergi tanpa memulai, jurnal Anda menghapus salinan yang menunggu setelah satu jam.

journal.window.import.ox.detail.facet.label = ke faset mana item ini harus dimasukkan?

journal.window.import.ox.detail.found.heading = yang ditemukan jurnal Anda

journal.window.import.ox.detail.keep.originals.hint = berlaku untuk impor ini dan impor serupa berikutnya. jika nonaktif, salinan yang diunggah akan dihapus dari jurnal Anda setelah dibaca; impor sebelumnya tetap seperti adanya.

journal.window.import.ox.detail.no.facet = tanpa faset

journal.window.import.ox.detail.nothing.new = tidak ada yang baru untuk dimasukkan dari file ini.

journal.window.import.ox.detail.space.available = perlu sekitar { $need } · { $free } ruang kosong di tempat jurnal Anda disimpan

journal.window.import.ox.detail.space.insufficient = ruang kosong tidak cukup di tempat jurnal Anda disimpan untuk memasukkan ini. kosongkan ruang di sana dan coba lagi.

journal.window.import.ox.detail.try.preview.again = coba pratinjau lagi

journal.window.import.ox.discard.already.started = impor sudah dimulai atau diproses

journal.window.import.ox.discard.import.active = impor sedang aktif

journal.window.import.ox.discard.import.locked = impor terkunci

journal.window.import.ox.discard.journal.busy = jurnal sedang sibuk

journal.window.import.ox.discard.metadata.unverified = metadata impor tidak dapat diverifikasi

journal.window.import.ox.discard.not.waiting = impor tidak lagi menunggu untuk dimulai

journal.window.import.ox.history.review.link = tinjau dan konfirmasi

journal.window.import.ox.status.ready.to.review = siap ditinjau

journal.window.import.ox.tray.attention.badge = perlu perhatian

journal.window.import.ox.tray.attention.remove = buka impor di aplikasi solstone untuk mengeluarkannya.

journal.window.import.ox.tray.attention.retryable = buka impor di aplikasi solstone untuk mencoba lagi atau mengeluarkannya.

journal.window.import.ox.tray.completed.summary = selesai · { $summary }

journal.window.import.ox.tray.heading = dari perangkat ini

journal.window.import.ox.tray.in.journal = di jurnal Anda

journal.window.import.ox.tray.in.journal.stage = di jurnal Anda · { $stage }

journal.window.import.ox.tray.review.action = tinjau dan konfirmasi

journal.window.import.ox.tray.review.detail = disimpan di jurnal Anda. pratinjau dan konfirmasi untuk memulai.

journal.window.import.ox.tray.review.heading = menunggu tinjauan Anda

journal.window.import.ox.tray.sending.device = mengirim dari { $device } Anda…

journal.window.import.ox.tray.sending.generic = mengirim ke jurnal Anda…

journal.window.import.ox.tray.view.import = lihat impor

journal.window.import.ox.tray.waiting = menunggu di aplikasi solstone

journal.window.import.preview.apple.daily.totals = { $quantity ->
   *[other] { $count } total harian
}

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
   *[other] total harian
}

journal.window.import.preview.apple.left.out = { $quantity ->
   *[other] { $count } jenis lain tidak disertakan, disebutkan dalam ringkasan
}

journal.window.import.preview.apple.logged = { $quantity ->
   *[other] { $count } entri tercatat
}

journal.window.import.preview.apple.logged.label = { $quantity ->
   *[other] entri tercatat
}

journal.window.import.preview.apple.mindful = { $quantity ->
   *[other] { $count } sesi kesadaran
}

journal.window.import.preview.apple.mindful.label = { $quantity ->
   *[other] sesi kesadaran
}

journal.window.import.preview.apple.move.listed = { $quantity ->
   *[other] memilih ya dapat memindahkan hingga { $count } item yang sudah tercantum di tampilan aktivitas ke faset impor ini
}

journal.window.import.preview.apple.nights = { $quantity ->
   *[other] { $count } malam yang disusun dari tahap tidur
}

journal.window.import.preview.apple.nights.label = { $quantity ->
   *[other] malam yang disusun dari tahap tidur
}

journal.window.import.preview.apple.readings = { $quantity ->
   *[other] { $count } pengukuran
}

journal.window.import.preview.apple.readings.label = { $quantity ->
   *[other] pengukuran
}

journal.window.import.preview.apple.workouts = { $quantity ->
   *[other] { $count } olahraga
}

journal.window.import.preview.apple.workouts.label = { $quantity ->
   *[other] olahraga
}

journal.window.import.preview.archive.days = { $quantity ->
   *[other] { $count } hari
}

journal.window.import.preview.archive.left.out = { $quantity ->
   *[other] { $count } tidak disertakan
}

journal.window.import.preview.archive.recording.bytes = { $quantity ->
   *[other] { $count } byte rekaman
}

journal.window.import.preview.archive.saved = { $quantity ->
   *[other] { $count } bagian audio sudah tersimpan
}

journal.window.import.preview.archive.source.files = { $quantity ->
   *[other] { $count } file sumber
}

journal.window.import.preview.date.range = { $first_date } hingga { $last_date }

journal.window.import.preview.skipped = { $quantity ->
   *[other] { $count } dilewati
}

journal.window.import.preview.storage.available = perlu sekitar { $needed } ruang kosong, dan tersedia { $free }

journal.window.import.preview.workouts.move.listed = { $quantity ->
   *[other] { $count } olahraga yang sudah tercantum di tampilan aktivitas akan dipindahkan ke faset impor ini dari { $sources }
}

journal.window.import.progress.archive.left.out = { $quantity ->
   *[other] { $count } tidak disertakan
}

journal.window.import.progress.archive.processed = { $quantity ->
   *[other] { $count } diproses
}

journal.window.import.progress.archive.processing = { $quantity ->
   *[other] { $count } menunggu diproses
}

journal.window.import.progress.archive.remaining = { $quantity ->
   *[other] { $count } masih harus disimpan
}

journal.window.import.progress.archive.saved = { $quantity ->
   *[other] { $count } bagian audio tersimpan
}

journal.window.import.progress.body.days = hari { $days_done } dari { $days_total }

journal.window.import.progress.completed.pages = { $quantity ->
   *[other] diekstraksi sebagian ({ $count } halaman tidak tersedia)
}

journal.window.import.progress.completed.time = memakan waktu { $elapsed_time }

journal.window.import.progress.count.entities = { $quantity ->
   *[other] { $count } entitas
}

journal.window.import.progress.count.entities.found = { $quantity ->
   *[other] { $count } entitas ditemukan
}

journal.window.import.progress.count.entries = { $quantity ->
   *[other] { $count } entri
}

journal.window.import.progress.date.end = hingga { $last_date }

journal.window.import.progress.date.start = dari { $first_date }

journal.window.import.progress.items.ratio = { $total_quantity ->
   *[other] { $processed }/{ $total } item
}

journal.window.import.progress.reading.source = membaca { $source }…

journal.window.import.progress.repeat.document = impor dokumen lain

journal.window.import.progress.repeat.image = impor gambar lain

journal.window.import.progress.stage.saving = Menyimpan…

journal.window.import.progress.thinking.held = { $quantity ->
   *[other] { $count } ditahan · { $health_link_start }tinjau di Status{ $health_link_end }
}

journal.window.import.progress.thinking.held.status = { $quantity ->
   *[other] { $count } ditahan · { $health_link_start }tinjau di Status{ $health_link_end }
}

journal.window.import.progress.thinking.ready = { $total_quantity ->
   *[other] { $ready } dari { $total } segmen siap ditemukan
}

journal.window.import.progress.thinking.unreadable = { $quantity ->
   *[other] { $count } tidak dapat diperiksa
}

journal.window.import.progress.thinking.waiting = { $quantity ->
   *[other] { $count } menunggu
}

journal.window.import.progress.time.elapsed = { $elapsed_time } berlalu

journal.window.import.progress.time.hours.minutes = { $hours } j { $minutes } mnt

journal.window.import.progress.time.minutes.seconds = { $minutes } mnt { $seconds } dtk

journal.window.import.progress.time.seconds = { $seconds } dtk

journal.window.import.progress.time.stage.total = { $stage_time } ({ $total_time } total)

journal.window.import.removal.date.added = ditambahkan { $day }

journal.window.import.removal.date.imported = diimpor { $day }

journal.window.import.removal.items.body.day = data tubuh dari { $day }

journal.window.import.removal.items.body.span = data tubuh dari { $first_day } hingga { $last_day }

journal.window.import.removal.items.originals = { $quantity ->
   *[other] { $original_count } file asli yang disimpannya
}

journal.window.import.removal.items.segment.day = { $quantity ->
   *[other] { $segment_count } segmen dari { $day }
}

journal.window.import.removal.items.segment.span = { $quantity ->
   *[other] { $segment_count } segmen dari { $first_day } hingga { $last_day }
}

journal.window.import.removal.items.workout.day = { $quantity ->
   *[other] { $workout_count } olahraga dari { $day }
}

journal.window.import.removal.items.workout.span = { $quantity ->
   *[other] { $workout_count } olahraga dari { $first_day } hingga { $last_day }
}

journal.window.import.removal.receipt.erase.when.many = { $when ->
        [today] dihapus permanen hari ini kecuali Anda memulihkannya.
        [tomorrow] dihapus permanen besok kecuali Anda memulihkannya.
       *[date] dihapus permanen pada { $erase_day } kecuali Anda memulihkannya.
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
        [today] dihapus permanen hari ini kecuali Anda memulihkannya.
        [tomorrow] dihapus permanen besok kecuali Anda memulihkannya.
       *[date] dihapus permanen pada { $erase_day } kecuali Anda memulihkannya.
    }

journal.window.import.removal.receipt.erased.import = impor dihapus permanen dari jurnal Anda

journal.window.import.removal.receipt.erased.imports = { $quantity ->
   *[other] { $import_count } impor dihapus permanen dari jurnal Anda
}

journal.window.import.removal.receipt.gone.more = { $quantity ->
   *[other] { $no_longer_listed } lainnya tidak lagi tercantum.
}

journal.window.import.removal.receipt.import.erase.failed = tidak dapat menghapus permanen impor tersebut

journal.window.import.removal.receipt.import.recover.failed = tidak dapat memulihkan impor tersebut

journal.window.import.removal.receipt.marked = { $quantity ->
   *[other] { $marked_count } tidak dapat dipindahkan dan ditandai di bawah.
}

journal.window.import.removal.receipt.moved.imports = { $quantity ->
   *[other] { $import_count } impor dipindahkan ke tong sampah
}

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
   *[other] cari impor tersebut di bawah atau di tong sampah.
}

journal.window.import.removal.receipt.none.gone = { $quantity ->
   *[other] tidak lagi tercantum di sini.
}

journal.window.import.removal.receipt.none.still = { $quantity ->
   *[other] { $still_listed } masih ada di jurnal Anda, ditandai di bawah.
}

journal.window.import.removal.receipt.others.gone = { $quantity ->
   *[other] lainnya tidak lagi tercantum di sini.
}

journal.window.import.removal.receipt.part.erased.note = { $quantity ->
   *[other] lainnya tidak dihapus permanen. cari impor tersebut di bawah atau di tong sampah.
}

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
   *[other] lainnya masih ada di tong sampah. Anda dapat mencoba lagi dari sana.
}

journal.window.import.removal.receipt.partial.erase = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] { $completed_count } dari { $import_count } dihapus permanen
    }
}

journal.window.import.removal.receipt.partial.move = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] { $completed_count } dari { $import_count } dipindahkan ke tong sampah
    }
}

journal.window.import.removal.receipt.partial.recover = { $quantity ->
   *[other] { $completed_quantity ->
       *[other] { $completed_count } dari { $import_count } dipulihkan
    }
}

journal.window.import.removal.receipt.recovered.import = impor dipulihkan

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
   *[other] { $import_count } impor dipulihkan
}

journal.window.import.removal.receipt.still = { $quantity ->
   *[other] { $still_listed } tidak dapat dipindahkan dan masih ada di jurnal Anda, ditandai di bawah.
}

journal.window.import.removal.shared.erase = { $quantity ->
   *[other] pada { $shared_days } hari, sebagian yang dimasukkannya tetap ada dan tidak dihapus permanen, karena impor yang lebih awal di jurnal Anda memasukkannya lebih dulu. bagian tersebut ikut dengan impor itu.
}

journal.window.import.removal.shared.move = { $quantity ->
   *[other] pada { $shared_days } hari, sebagian yang dimasukkannya tetap ada, karena impor yang lebih awal di jurnal Anda memasukkannya lebih dulu. bagian tersebut ikut dengan impor itu.
}

journal.window.import.removal.waiting.many.imports = { $quantity ->
   *[other] { $waiting_segments } segmen dari impor tersebut yang menunggu secara terpisah di tong sampah akan dihapus permanen bersamanya.
}

journal.window.import.removal.waiting.one.import = { $quantity ->
   *[other] { $waiting_segments } segmen dari impor ini yang menunggu secara terpisah di tong sampah akan dihapus permanen bersamanya.
}

journal.window.import.response.apple.insufficient.space = impor ini perlu sekitar{ $slot1 }{ $need }{ $slot2 }ruang kosong, dan disk ini memiliki{ $slot3 }{ $free }{ $slot4 }ruang kosong, menurut laporan sistem. kosongkan sekitar{ $slot5 }{ $difference }, lalu mulai impor.

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
   *[other] { $count } foto HEIC tidak disertakan. impor folder melalui aplikasi solstone di iphone, ipad, atau mac Anda untuk menyertakan foto HEIC.
}

journal.window.import.response.error.a.required.field.is.missing = ada kolom wajib yang belum diisi.

journal.window.import.response.error.add.already.there = gambar di dalam { $slot1 } tersebut sudah ditambahkan.

journal.window.import.response.error.add.encrypted.chats = { $slot1 } tersebut adalah unduhan terpisah berisi obrolan terenkripsi Anda, yang belum dapat dimasukkan.

journal.window.import.response.error.add.holds.records = { $slot1 } tersebut berisi postingan, obrolan, atau aktivitas lain, sehingga harus dijadikan impor tersendiri. gambar di dalamnya yang terkait dengan impor ini tidak dapat ditambahkan.

journal.window.import.response.error.add.no.space = ruang kosong di komputer tempat jurnal Anda berjalan tidak cukup untuk menambahkan { $slot1 } tersebut. kosongkan sebagian ruang, lalu tambahkan file tersebut lagi.

journal.window.import.response.error.add.none.wanted = tidak ada gambar di { $slot1 } tersebut yang terkait dengan postingan dan obrolan yang Anda pilih untuk dimasukkan.

journal.window.import.response.error.add.not.waiting = { $slot1 } tersebut tidak ditambahkan, karena impor ini sudah dimulai, dibuang, atau diubah di tempat lain. kembali ke impor Anda untuk melihat apa yang ada di sana sekarang.

journal.window.import.response.error.add.several.folders = { $slot1 } tersebut berisi lebih dari satu unduhan, jadi tidak ada yang ditambahkan. tambahkan setiap { $slot1 } seperti yang diberikan { $slot2 } kepada Anda.

journal.window.import.response.error.add.too.large = dengan { $slot1 } tersebut, impor ini akan terlalu besar. pilih rentang tanggal yang lebih pendek di sini dan tambahkan { $slot1 } tersebut lagi, atau mulai dengan yang sudah ada di sini.

journal.window.import.response.error.add.unreadable = { $slot1 } tersebut, atau gambar yang diperlukan darinya, tidak dapat dibaca. unduh ulang file tersebut, lalu tambahkan lagi di sini.

journal.window.import.response.error.could.not.read.progress = tidak dapat membaca progres impor

journal.window.import.response.error.one.of.those.values.couldn.t = salah satu nilai itu tidak dapat dipakai.

journal.window.import.response.error.something.changed.so.choose.the.source = ada yang berubah, jadi pilih sumber lagi.

journal.window.import.response.error.that.action.isn.t.available.in = tindakan itu tidak tersedia dalam status saat ini.

journal.window.import.response.error.that.archive.couldn.t.be.previewed = arsip itu tidak dapat dipratinjau.

journal.window.import.response.error.that.delete.couldn.t.be.read = penghapusan itu tidak dapat dibaca, jadi tidak ada yang dihapus.

journal.window.import.response.error.that.file.is.too.large.to = file itu terlalu besar untuk dimasukkan.

journal.window.import.response.error.that.file.isn.t.available = file itu tidak tersedia.

journal.window.import.response.error.that.import.couldn.t.be.moved = impor itu tidak dapat dipindahkan, jadi tidak ada yang dihapus.

journal.window.import.response.error.that.import.couldn.t.be.started = impor itu tidak dapat dimulai karena sudah ada.

journal.window.import.response.error.that.import.isn.t.in.your = impor itu tidak ada di jurnal Anda.

journal.window.import.response.error.that.import.metadata.couldn.t.be = metadata impor itu tidak dapat diperbarui.

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = metadata impor itu tidak dapat dibaca.

journal.window.import.response.error.that.imported.content.couldn.t.be = konten yang diimpor itu tidak dapat dibaca.

journal.window.import.response.error.the.import.could.not.be.prepared = impor tidak dapat disiapkan.

journal.window.import.response.error.there.are.no.files.to.bring = tidak ada file untuk dimasukkan.

journal.window.import.response.error.there.is.nothing.new.in.this = tidak ada yang baru di sumber ini untuk diimpor.

journal.window.import.response.error.there.s.nothing.to.browse.for = tidak ada yang dapat ditelusuri untuk impor ini.

journal.window.import.response.error.this.export.is.over.gb.in = ekspor ini lebih dari 2 { $slot1 }. di { $slot2 }, ekspor lagi dalam bagian yang lebih kecil.

journal.window.import.response.error.this.import.can.t.be.deleted = impor ini tidak dapat dihapus di sini.

journal.window.import.response.error.this.import.has.already.started = impor ini sudah dimulai.

journal.window.import.response.error.this.import.or.its.source.wasn = impor ini atau sumbernya tidak ditemukan, jadi pilih sumber lagi.

journal.window.import.response.error.this.import.s.source.or.date = sumber atau tanggal impor ini tidak valid.

journal.window.import.response.error.this.journal.couldn.t.be.exported = jurnal ini tidak dapat diekspor.

journal.window.import.response.error.this.looks.like.a.strava.download = ini terlihat seperti unduhan { $slot1 }, jadi jurnal Anda tidak menyimpannya. gunakan kartu { $slot2 } agar hanya olahraga Anda yang dibaca.

journal.window.import.response.error.your.journal.can.t.open.heic = jurnal Anda tidak dapat membuka foto { $slot1 } atau { $slot2 } secara langsung. tambahkan foto itu melalui aplikasi solstone di ponsel atau komputer Anda, atau konversikan dulu ke { $slot3 }.

journal.window.import.response.error.your.journal.couldn.t.finish.that = jurnal Anda tidak dapat menyelesaikan penghapusan itu. muat ulang untuk memeriksa.

journal.window.import.response.error.your.journal.couldn.t.move.that = jurnal Anda tidak dapat memindahkannya ke tong sampah, jadi tidak ada yang dihapus.

journal.window.import.response.error.your.journal.s.background.service.isn = layanan latar belakang jurnal Anda tidak sedang berjalan. mulai layanan tersebut, lalu coba lagi.

journal.window.import.response.evernote.count.attachment = { $quantity ->
   *[other] { $count } lampiran
}

journal.window.import.response.evernote.count.note = { $quantity ->
   *[other] { $count } catatan
}

journal.window.import.response.evernote.empty = ekspor ini tidak berisi catatan.

journal.window.import.response.evernote.ended.empty = ekspor ini berakhir lebih awal. 0 catatan masuk.

journal.window.import.response.evernote.finish.already.in.journal = catatan ini sudah ada di jurnal Anda.

journal.window.import.response.evernote.finish.attachments = { $quantity ->
   *[other] { $count } lampiran ikut masuk.
}

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
   *[other] { $count } lampiran ikut masuk.
}

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
   *[other] { $count } catatan dimasukkan.
}

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
   *[other] perubahan pada { $count } catatan yang sudah ada di sini dimasukkan.
}

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
   *[other] { $count } catatan bertanggal setelah hari ini dan tidak disertakan.
}

journal.window.import.response.evernote.finish.ended.early = { $quantity ->
   *[other] ekspor ini berakhir lebih awal. { $count } catatan masuk.
}

journal.window.import.response.evernote.finish.no.date = { $quantity ->
   *[other] { $count } catatan tidak memiliki tanggal dan tidak disertakan.
}

journal.window.import.response.evernote.notebook = catatan yang berbagi nama ini tetap bersama.

journal.window.import.response.evernote.preview.dated = { $notes }, dari { $first } hingga { $last }. { $attachments }.

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
   *[other] { $count } catatan memiliki bagian terenkripsi yang tidak akan disertakan.
}

journal.window.import.response.evernote.preview.undated = { $notes }. { $attachments }.

journal.window.import.response.evernote.type = file ini bukan ekspor { $slot1 }.

journal.window.import.response.originals.read = tidak dapat memuat pilihan ini.

journal.window.import.response.originals.unknown.source = sumber impor tidak diketahui

journal.window.import.response.originals.write = tidak dapat menyimpan pilihan ini. coba lagi.

journal.window.import.response.preview.apple.go.ahead = menyimpan ekspor { $slot1 } perlu persetujuan Anda, jadi tidak ada yang dimasukkan.{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = item { $slot1 }

journal.window.import.response.preview.archive.other.files = file arsip lainnya

journal.window.import.response.preview.embedded.body = ekspor { $slot1 } dan data { $slot2 } dimasukkan oleh jurnal di komputer, jadi tidak ada yang dimasukkan.

journal.window.import.response.preview.force.day = pemberitahuan: file ini bertanggal{ $slot1 }{ $fileday }, dan impor sebelumnya menggunakan{ $slot2 }{ $previous }. impor { $slot3 } ini akan menggunakan{ $slot4 }{ $planned }. segmen yang sudah ada tidak dipindahkan.{ $slot5 }

journal.window.import.response.removal.set.failed = jurnal Anda tidak dapat memindahkannya ke tong sampah.

journal.window.import.response.removal.set.held = { $reason }.

journal.window.import.response.removal.set.not.allowed = impor ini tidak dapat dihapus di sini.

journal.window.import.response.removal.set.unreadable = sebagian impor ini tidak dapat dibaca, jadi tidak ada bagiannya yang dihapus

journal.window.import.scope.audio.video = audio atau video

journal.window.import.scope.blog.export = ekspor blog

journal.window.import.scope.calendar.file = file kalender

journal.window.import.scope.desktop.export.zip = ekspor ZIP · sebaiknya di komputer

journal.window.import.scope.document.file = dokumen

journal.window.import.scope.export.csv = ekspor CSV

journal.window.import.scope.export.zip = ekspor ZIP

journal.window.import.scope.export.zip.csv = ekspor ZIP atau CSV

journal.window.import.scope.export.zip.json = ekspor ZIP atau JSON

journal.window.import.scope.image.file = gambar

journal.window.import.scope.local.folder = folder lokal

journal.window.import.scope.notebook.file = file buku catatan

journal.window.import.scope.paste.text = teks yang ditempel

journal.window.import.section.heading.confirm.import.details = konfirmasi detail impor

journal.window.import.section.heading.import.history = riwayat impor

journal.window.import.section.heading.quick.import = impor cepat

journal.window.import.section.heading.sync.sources = sumber sinkronisasi

journal.window.import.selection.additional = { $quantity ->
   *[other] dan { $additional_count } lagi
}

journal.window.import.selection.count = { $quantity ->
   *[other] { $selected_count } dipilih
}

journal.window.import.selection.file.name = pilih { $file_name }

journal.window.import.source.apple.health.description = impor olahraga, tidur, dan pengukuran Anda dari ekspor { $slot1 }

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = unggah export.zip dari app Kesehatan di iphone Anda

journal.window.import.source.apple.journal.description = masukkan entri, foto, dan rekaman suara dari ekspor { $slot1 }

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = unggah { $slot1 } dari iphone, ipad, atau mac Anda

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = masukkan rekaman { $slot1 } dengan waktu rekaman aslinya

journal.window.import.source.audio.archive.name = koleksi audio

journal.window.import.source.audio.archive.upload.prompt = tempel jalur lengkap folder rekaman Anda

journal.window.import.source.blog.description = masukkan postingan dan komentar dari blog lama ke jurnal Anda

journal.window.import.source.blog.name = blog lama

journal.window.import.source.blog.upload.prompt = pilih ekspor blog Anda

journal.window.import.source.chatgpt.description = impor riwayat percakapan Anda dari { $slot1 }

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = unggah file { $slot2 } ekspor { $slot1 } Anda

journal.window.import.source.claude.description = impor riwayat percakapan Anda dari { $slot1 }

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = unggah file { $slot2 } ekspor { $slot1 } Anda

journal.window.import.source.day.one.description = entri dan lampiran dari jurnal { $slot1 }

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = pilih { $slot3 } dari ekspor { $slot2 } { $slot1 }

journal.window.import.source.daylio.choose = pilih file { $slot2 } { $slot1 } Anda

journal.window.import.source.daylio.description = masukkan suasana hati, aktivitas, dan catatan yang Anda simpan di { $slot1 }

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = impor dokumen { $slot1 }

journal.window.import.source.document.name = dokumen

journal.window.import.source.document.upload.prompt = unggah file { $slot1 }

journal.window.import.source.evernote.description = masukkan catatan dari ekspor { $slot1 }

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = unggah ekspor { $slot1 }

journal.window.import.source.facebook.description = postingan, komentar, acara, dan obrolan dari ekspor { $slot1 }

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = pilih { $slot2 } dari ekspor { $slot1 } Anda

journal.window.import.source.gemini.description = impor riwayat aktivitas Anda dari Google { $slot1 }

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = unggah file { $slot2 } { $slot1 } Anda

journal.window.import.source.ics.description = impor acara dari { $slot1 }, { $slot2 }, atau { $slot3 }

journal.window.import.source.ics.name = kalender

journal.window.import.source.ics.upload.prompt = unggah file { $slot1 } atau ekspor { $slot2 } Anda

journal.window.import.source.image.description = tambahkan foto atau tangkapan layar dan biarkan model menjelaskan isinya

journal.window.import.source.image.name = gambar

journal.window.import.source.image.upload.prompt = unggah gambar ({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = impor ekspor jurnal lengkap dari jurnal lain

journal.window.import.source.journal.archive.name = jurnal

journal.window.import.source.journal.archive.upload.prompt = unggah file { $slot1 } ekspor jurnal Anda

journal.window.import.source.linkedin.description = postingan, komentar, koneksi, acara, dan pesan dari ekspor { $slot1 }

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = pilih { $slot1 } dari ekspor { $slot2 } Anda

journal.window.import.source.mem.description = catatan dan gambar dari ekspor { $slot1 }

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.upload.prompt = pilih { $slot1 } dari ekspor { $slot2 } Anda

journal.window.import.source.quick.description = tempel teks atau lepaskan file apa pun untuk impor cepat

journal.window.import.source.quick.name = impor cepat

journal.window.import.source.quick.upload.prompt = tempel teks atau seret dan lepaskan file

journal.window.import.source.recording.description = impor audio dari rapat atau percakapan

journal.window.import.source.recording.name = audio rapat

journal.window.import.source.recording.upload.prompt = unggah file audio, video, atau gambar

journal.window.import.source.strava.description = impor olahraga Anda dari unduhan { $slot1 }

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = unggah unduhan { $slot1 } { $slot2 } Anda, atau hanya { $slot3 } dari dalamnya

journal.window.import.stage.names.audio.segmenting.splitting.audio = membagi audio…

journal.window.import.stage.names.cleanup.finishing.up = menyelesaikan…

journal.window.import.stage.names.detection.detecting.content.type = mendeteksi jenis konten…

journal.window.import.stage.names.entities.merging.entities = menggabungkan entitas…

journal.window.import.stage.names.execution.reading.the.import = membaca impor…

journal.window.import.stage.names.facets.merging.facets = menggabungkan faset…

journal.window.import.stage.names.importing.reading.the.import = membaca impor…

journal.window.import.stage.names.imports.copying.prior.imports = menyalin impor sebelumnya…

journal.window.import.stage.names.indexing.building.search.index = membangun indeks pencarian…

journal.window.import.stage.names.initialization.preparing = menyiapkan…

journal.window.import.stage.names.processing.processing.entries = memproses entri…

journal.window.import.stage.names.segmenting.preparing.segments = menyiapkan segmen…

journal.window.import.stage.names.segments.merging.segments = menggabungkan segmen…

journal.window.import.stage.names.transcribing.transcribing.audio = mentranskripsi audio…

journal.window.import.stage.names.transcription.transcribing.audio = mentranskripsi audio…

journal.window.import.stage.names.writing.writing.to.journal = menulis ke jurnal…

journal.window.import.status.completed = selesai

journal.window.import.status.conflict.already.imported = Anda sudah mengimpor file ini. jika Anda menghapus sebagiannya, pulihkan bagian itu dari tong sampah, atau hapus seluruh impor dan impor file ini lagi.

journal.window.import.status.conflict.already.started = impor ini sudah dimulai. periksa progresnya di impor Anda.

journal.window.import.status.conflict.changed = impor ini telah berubah. muat ulang halaman dan coba lagi.

journal.window.import.status.error.failed = impor gagal

journal.window.import.status.error.never.completed = Impor tidak pernah selesai

journal.window.import.status.error.unavailable = status impor tidak tersedia

journal.window.import.status.error.unconfirmed = impor ini tidak dapat dipastikan selesai.

journal.window.import.status.error.with.stage = { $error } ({ $stage })

journal.window.import.status.failed = gagal

journal.window.import.status.failed.line.detect = gagal saat memeriksa file

journal.window.import.status.failed.line.execution = gagal saat memproses file

journal.window.import.status.failed.line.publication = gagal saat menyimpan ke jurnal Anda

journal.window.import.status.failed.line.timeout = waktu habis sebelum selesai

journal.window.import.status.pending = tertunda

journal.window.import.status.running = berjalan

journal.window.import.status.stage.detect = memeriksa file

journal.window.import.status.stage.execution = memproses file

journal.window.import.status.stage.finalization = menyelesaikan

journal.window.import.status.stage.interrupted = terputus

journal.window.import.status.stage.publication = menyimpan ke jurnal Anda

journal.window.import.status.stage.storage = memeriksa status yang tersimpan

journal.window.import.status.stage.timeout = waktu habis

journal.window.import.status.stage.unknown = memproses

journal.window.import.status.status.unavailable = status tidak tersedia

journal.window.import.status.stopped = berhenti

journal.window.import.status.text.any.supported.file = file apa pun yang didukung

journal.window.import.status.text.failed = gagal

journal.window.import.status.text.paste.the.full.path.to.your = tempel jalur lengkap folder Anda

journal.window.import.status.text.please.provide.a.file.or.paste = Silakan masukkan file atau tempel teks

journal.window.import.status.text.select.a.file.to.import = pilih file untuk diimpor

journal.window.import.status.text.the.date.is.required.before.starting = tanggal wajib diisi sebelum memulai impor.

journal.window.import.status.text.unknown.error = kesalahan tidak diketahui

journal.window.import.status.text.validation.failed = Validasi gagal

journal.window.import.status.unavailable.line.storage = tidak dapat memeriksa status yang tersimpan

journal.window.import.status.unconfirmed = belum terkonfirmasi

journal.window.import.status.unconfirmed.line.finalization = tidak dapat memastikan sudah selesai

journal.window.import.status.unconfirmed.line.interrupted = terputus sebelum selesai

journal.window.import.status.unconfirmed.line.publication = tidak dapat memastikan tersimpan di jurnal Anda

journal.window.import.status.unconfirmed.line.timeout = waktu habis tanpa konfirmasi

journal.window.import.strings.activities.activities = aktivitas

journal.window.import.strings.artifact.paths.artifact.paths = jalur artefak

journal.window.import.strings.body.didnt.start.didn.t.start = tidak dimulai

journal.window.import.strings.body.failed.not.brought.in = tidak dimasukkan

journal.window.import.strings.body.partly.saved.partly.saved = sebagian tersimpan

journal.window.import.strings.body.stopped.stopped = berhenti

journal.window.import.strings.check.status.check.status = periksa status

journal.window.import.strings.checking.status.checking.status = memeriksa status…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = identitas pemilik berbeda antarjurnal

journal.window.import.strings.completed.at.completed.at = selesai pada

journal.window.import.strings.completed.completed = selesai

journal.window.import.strings.created.files.created.files = file yang dibuat

journal.window.import.strings.date.range.date.range = rentang tanggal

journal.window.import.strings.date.source.date.source = sumber tanggal

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = waktu impor (tidak ada tanggal di foto)

journal.window.import.strings.date.source.owner.chosen.by.you = dipilih oleh Anda

journal.window.import.strings.date.source.photo.from.photo = dari foto

journal.window.import.strings.decisions.decisions = keputusan

journal.window.import.strings.delete.import.delete.this.import = hapus impor ini

journal.window.import.strings.detected.time.detected.time = waktu terdeteksi

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = perender laci tidak tersedia

journal.window.import.strings.entities.entities = entitas

journal.window.import.strings.entries.entries = entri

journal.window.import.strings.error.error = kesalahan

journal.window.import.strings.facets.facets = faset

journal.window.import.strings.failed.at.failed.at = gagal pada

journal.window.import.strings.failed.failed = gagal

journal.window.import.strings.failed.line.failed.while.processing = gagal saat memproses

journal.window.import.strings.failed.stage.failed.stage = tahap gagal

journal.window.import.strings.file.file = file

journal.window.import.strings.file.size.file.size = ukuran file

journal.window.import.strings.files.created.files.created = file yang dibuat

journal.window.import.strings.files.files = file

journal.window.import.strings.has.gaps.contains.gaps = memiliki bagian yang kosong

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = gambar disimpan tanpa deskripsi visual

journal.window.import.strings.import.time.import.time = waktu impor

journal.window.import.strings.imports.imports = impor

journal.window.import.strings.merge.highlights.merge.highlights = sorotan penggabungan

journal.window.import.strings.merge.summary.merge.summary = ringkasan penggabungan

journal.window.import.strings.mime.type.mime.type = jenis MIME

journal.window.import.strings.not.started.not.started = belum dimulai

journal.window.import.strings.nothing.to.import.nothing.to.import = tidak ada yang dapat diimpor

journal.window.import.strings.original.file.original.file = file asli

journal.window.import.strings.pending.pending = tertunda

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = tidak ada tanggal di foto · ditempatkan pada waktu impor

journal.window.import.strings.preparing.preview.preparing.preview = menyiapkan pratinjau…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = tidak dapat menyiapkan pratinjau. coba lagi.

journal.window.import.strings.preview.import.preview.import = pratinjau impor

journal.window.import.strings.processing.facts.processing.facts = fakta pemrosesan

journal.window.import.strings.processing.processing = memproses…

journal.window.import.strings.profile.link.review.profile.settings = tinjau pengaturan profil

journal.window.import.strings.raw.payload.raw.payload = muatan mentah

journal.window.import.strings.running.running = berjalan

journal.window.import.strings.saved.saved = tersimpan

journal.window.import.strings.segments.segments = segmen

journal.window.import.strings.setting.setting = pengaturan

journal.window.import.strings.source.source = sumber

journal.window.import.strings.stage.stage = tahap

journal.window.import.strings.staged.entities.staged.entities = entitas yang ditahan, tidak ditambahkan

journal.window.import.strings.staging.staging = penyiapan

journal.window.import.strings.start.import.start.import = mulai impor

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = tidak dapat memastikan apakah impor dimulai. periksa status sebelum melakukan hal lain.

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = file ini disimpan, tetapi riwayatnya tidak memastikan apakah impor dimulai.

journal.window.import.strings.start.unknown.start.status.unknown = status mulai tidak diketahui

journal.window.import.strings.starting.starting = memulai…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = tidak dapat memuat status impor. periksa lagi.

journal.window.import.strings.status.unavailable.import.status.unavailable = status impor tidak tersedia

journal.window.import.strings.summary.errors.summary.errors = kesalahan ringkasan

journal.window.import.strings.target.day.target.day = hari target

journal.window.import.strings.unavailable.pages.unavailable.pages = halaman tidak tersedia

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = impor ini tidak dapat dipastikan selesai.

journal.window.import.strings.unconfirmed.import.unconfirmed = impor belum terkonfirmasi

journal.window.import.strings.untimed.transcript = tidak ditemukan waktu giliran bicara di file ini, jadi masuk sebagai satu segmen pada waktu mulai impor, dengan setiap baris apa adanya. jika transkrip Anda menandai waktu dengan cara yang belum dibaca jurnal, { $ask_start }minta kami menambahkannya{ $ask_end }.

journal.window.import.strings.upload.facts.upload.facts = fakta unggahan

journal.window.import.strings.uploaded.at.uploaded.at = diunggah pada

journal.window.import.strings.view.day.view.that.day = lihat hari itu

journal.window.import.switcher.lede = file dan ekspor yang Anda pilih untuk dimasukkan.

journal.window.import.switcher.review.sr = ({ $count } siap ditinjau)

journal.window.import.takeoutphotos.action.cancel = batalkan impor

journal.window.import.takeoutphotos.action.confirm = { $quantity ->
   *[other] masukkan { $display } foto
}

journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
   *[other] masukkan { $display } foto yang tersisa
}

journal.window.import.takeoutphotos.action.finish = selesaikan impor

journal.window.import.takeoutphotos.action.tryagain = coba lagi

journal.window.import.takeoutphotos.action.viewimport = lihat impor ini

journal.window.import.takeoutphotos.back = kembali ke impor

journal.window.import.takeoutphotos.cancelled.heading = impor dibatalkan

journal.window.import.takeoutphotos.cancelled.nomore = tidak ada lagi foto yang akan masuk. ekspor Anda tetap di tempatnya.

journal.window.import.takeoutphotos.cancelled.none = tidak ada yang ditambahkan ke jurnal Anda. ekspor Anda tetap di tempatnya.

journal.window.import.takeoutphotos.checked = { $quantity ->
   *[other] { $display } foto diperiksa di tempatnya.
}

journal.window.import.takeoutphotos.confirmed.body = dikonfirmasi. aplikasi solstone di komputer Anda sekarang dapat memasukkan foto pilihan Anda. kembali ke aplikasi solstone untuk mengikuti progres. ekspor Anda tetap di tempatnya sebagai salinan utama.

journal.window.import.takeoutphotos.confirmed.bodydevice = dikonfirmasi. aplikasi solstone di { $device } sekarang dapat memasukkan foto pilihan Anda. kembali ke aplikasi solstone untuk mengikuti progres. ekspor Anda tetap di tempatnya sebagai salinan utama.

journal.window.import.takeoutphotos.confirmed.heading = memasukkan foto Google Takeout Anda

journal.window.import.takeoutphotos.confirmed.waitingclaim = menunggu aplikasi solstone mulai memasukkannya.

journal.window.import.takeoutphotos.fromdevice = dari { $device }

journal.window.import.takeoutphotos.heading = tinjau foto Google Takeout

journal.window.import.takeoutphotos.heading.finish = selesaikan impor foto Google Takeout

journal.window.import.takeoutphotos.heading.resuming = konfirmasi sisa foto Google Takeout

journal.window.import.takeoutphotos.idle.body = mulai pemindaian dari impor di aplikasi solstone di komputer Anda, lalu buka tautan tinjauan dari sana.

journal.window.import.takeoutphotos.idle.heading = tidak ada foto Google Takeout yang menunggu ditinjau

journal.window.import.takeoutphotos.leftout.ambiguous = tanggal atau kecocokan tidak jelas

journal.window.import.takeoutphotos.leftout.busymoments = bidikan tambahan pada momen ramai

journal.window.import.takeoutphotos.leftout.footer = tidak ada konten foto yang disimpan untuk apa pun yang tidak disertakan. ekspor Anda tidak tersentuh.

journal.window.import.takeoutphotos.leftout.localdups = salinan duplikat dalam ekspor ini

journal.window.import.takeoutphotos.leftout.localdupsnote = salinan tambahan di dalam ekspor digabung secara lokal

journal.window.import.takeoutphotos.leftout.neardups = foto yang nyaris sama

journal.window.import.takeoutphotos.leftout.noise = foto lain yang tidak disertakan

journal.window.import.takeoutphotos.leftout.other = item lain yang tidak disertakan

journal.window.import.takeoutphotos.leftout.outsiderange = di luar rentang tanggal yang dipilih

journal.window.import.takeoutphotos.leftout.rejected = di tong sampah atau dikecualikan

journal.window.import.takeoutphotos.leftout.screenshots = tangkapan layar

journal.window.import.takeoutphotos.leftout.shared = foto yang dibagikan

journal.window.import.takeoutphotos.leftout.sharednote = foto yang dibagikan atau foto dari pasangan berbagi yang tidak Anda jadikan favorit

journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
   *[other] { $display } item tidak disertakan
}

journal.window.import.takeoutphotos.leftout.uncertain = asal atau detail tidak pasti

journal.window.import.takeoutphotos.leftout.undated = tanpa tanggal pengambilan

journal.window.import.takeoutphotos.leftout.undatednote = item tanpa tanggal pengambilan yang pasti tidak disertakan

journal.window.import.takeoutphotos.leftout.unreadable = item yang tidak dapat dibaca

journal.window.import.takeoutphotos.leftout.unsupportedformat = foto dalam format yang tidak didukung

journal.window.import.takeoutphotos.leftout.unsupportedformatnote = format selain JPEG dan PNG, seperti HEIC

journal.window.import.takeoutphotos.leftout.videos = video

journal.window.import.takeoutphotos.localdups = { $quantity ->
   *[other] { $display } salinan duplikat dalam ekspor ini digabung secara lokal.
}

journal.window.import.takeoutphotos.pinnedrange = rentang tanggal dipertahankan dari pilihan Anda sebelumnya: { $range }.

journal.window.import.takeoutphotos.range.all = semuanya

journal.window.import.takeoutphotos.range.allsince = semuanya (sejak { $earliest })

journal.window.import.takeoutphotos.range.empty = tidak ada foto pilihan dalam rentang tanggal ini. pilih rentang yang lebih luas untuk memasukkan foto.

journal.window.import.takeoutphotos.range.heading = tanggal mana yang akan dimasukkan

journal.window.import.takeoutphotos.range.oneyear = setahun terakhir

journal.window.import.takeoutphotos.range.sixmonths = 6 bulan terakhir

journal.window.import.takeoutphotos.range.thirtydays = 30 hari terakhir

journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
   *[other] { $display } foto pilihan pernah tidak disertakan di jurnal Anda dan tetap tidak disertakan.
}

journal.window.import.takeoutphotos.recap.matched = { $quantity ->
   *[other] { $display } foto pilihan cocok dengan foto yang sudah ada di jurnal Anda dan tetap terkait.
}

journal.window.import.takeoutphotos.recap.received = { $quantity ->
   *[other] { $display } foto sudah masuk ke jurnal Anda dan tetap di sana.
}

journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
   *[other] { $display } foto pilihan pernah dikeluarkan dari jurnal Anda dan tetap tidak disertakan.
}

journal.window.import.takeoutphotos.resuming.lostack = semua foto pilihan sudah dicatat di jurnal Anda. konfirmasi untuk menyelesaikan impor ini tanpa mengirim foto lagi.

journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
   *[other] { $display } foto tersisa untuk dimasukkan.
}

journal.window.import.takeoutphotos.stale.body = tinjauan ini mungkin sudah selesai, dibatalkan, atau kedaluwarsa. mulai pemindaian atau pindai ulang dari impor di aplikasi solstone di komputer Anda.

journal.window.import.takeoutphotos.stale.heading = tautan tinjauan ini tidak lagi aktif

journal.window.import.takeoutphotos.stalenotice = tinjauan ini berubah, jadi jumlah terbaru ditampilkan di bawah.

journal.window.import.takeoutphotos.summary.plain = { $quantity ->
   *[other] jurnal Anda memilih { $display } foto berkesan.
}

journal.window.import.takeoutphotos.summary.single = { $quantity ->
   *[other] jurnal Anda memilih { $display } foto berkesan ({ $date }).
}

journal.window.import.takeoutphotos.summary.span = jurnal Anda memilih { $display } foto berkesan ({ $earliest } hingga { $latest }).

journal.window.import.takeoutphotos.tgznote = arsip TGZ perlu pembacaan lokal kedua di komputer Anda setelah Anda mengonfirmasi.

journal.window.import.takeoutphotos.thinkingnotsetup = pemikiran belum disiapkan. foto-foto ini tetap dapat masuk sekarang dan menunggu untuk dijelaskan.

journal.window.import.takeoutphotos.unavailable.body = jurnal Anda belum mendukung tinjauan foto Google Takeout. perbarui jurnal Anda, lalu mulai pemindaian dari impor di aplikasi solstone di komputer Anda.

journal.window.import.takeoutphotos.unavailable.heading = perbarui jurnal Anda untuk meninjau foto Google Takeout

journal.window.import.takeoutphotos.units.days = { $quantity ->
   *[other] { $display } hari
}

journal.window.import.takeoutphotos.units.gloss = setiap foto baru dijelaskan sekali agar Anda dapat mencarinya. saat jurnal Anda menemukan salinan yang persis sama yang sudah ada, jurnal mengaitkannya saat tiba tanpa menambahkan salinan lain. hari-hari sebelumnya diproses mulai dari yang paling baru, setelah hari-hari terakhir. ekspor Anda tetap di tempatnya sebagai salinan utama.

journal.window.import.takeoutphotos.units.heading = yang akan diproses impor ini

journal.window.import.takeoutphotos.units.photos = { $quantity ->
   *[other] { $display } foto
}

journal.window.import.takeoutphotos.units.segments = { $quantity ->
   *[other] ~{ $display } segmen
}

journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
   *[other] ~{ $display } pemikiran
}

journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
   *[other] { $display } item tidak dapat dibaca saat pemindaian dan dilewati.
}

journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
   *[other] { $display } foto dalam format yang tidak didukung dilewati saat pemindaian.
}

journal.window.import.takeoutphotos.updateerror = tidak dapat terhubung ke jurnal Anda untuk memperbarui tinjauan ini. coba lagi.

journal.window.import.transfer.action.cancel = batal

journal.window.import.transfer.browser.note = tetap buka halaman ini sampai selesai. jika berhenti, memilih file yang sama lagi di browser ini akan melanjutkannya dari bagian terakhir.

journal.window.import.transfer.checking = { $filename } · memeriksa file lengkap

journal.window.import.transfer.detail.progress = { $filename } · { $sent } dari { $total } ({ $percent }%)

journal.window.import.transfer.discard.action = buang unggahan

journal.window.import.transfer.discard.body.device = membuang { $sent } yang sudah diunggah ke jurnal Anda sejauh ini, sehingga Anda perlu memulai unggahan lagi. tidak ada yang berubah di { $device } Anda.

journal.window.import.transfer.discard.body.empty = menghentikan unggahan ini, sehingga Anda perlu memulainya lagi. tidak ada yang berubah di perangkat Anda.

journal.window.import.transfer.discard.body.generic = membuang { $sent } yang sudah diunggah ke jurnal Anda sejauh ini, sehingga Anda perlu memulai unggahan lagi. tidak ada yang berubah di perangkat Anda.

journal.window.import.transfer.discard.keep.paused = pertahankan unggahan yang dijeda

journal.window.import.transfer.discard.keep.uploading = lanjutkan mengunggah

journal.window.import.transfer.discard.title = buang unggahan ini?

journal.window.import.transfer.error.expired = impor yang belum selesai ini tidak lagi terbuka. coba lagi untuk memulai dari awal.

journal.window.import.transfer.error.integrity = file tidak sampai dalam keadaan utuh. coba kirim lagi.

journal.window.import.transfer.error.no.space = ruang tidak cukup untuk file { $total } ini saat ini. kosongkan ruang di tempat jurnal Anda disimpan atau batalkan impor yang belum selesai, lalu coba lagi.

journal.window.import.transfer.paused.device.detail = { $filename } · { $sent } dari { $total } · akan berlanjut dari sini saat pengiriman dilanjutkan dari { $device } Anda

journal.window.import.transfer.paused.device.heading = dijeda · dari { $device } Anda

journal.window.import.transfer.paused.generic.detail = { $filename } · { $sent } dari { $total } · akan berlanjut dari sini saat pengiriman dilanjutkan

journal.window.import.transfer.paused.generic.heading = dijeda · dari perangkat yang dipasangkan

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $sent } dari { $total } · pilih file yang sama lagi di browser itu untuk melanjutkan dari sini

journal.window.import.transfer.paused.other.browser.heading = dijeda · dari browser

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $sent } dari { $total } · akan terus mencoba selama halaman ini tetap terbuka

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $sent } dari { $total } · pilih file yang sama lagi di browser ini untuk melanjutkan dari sini

journal.window.import.transfer.paused.this.browser.heading = dijeda · dari browser ini

journal.window.import.transfer.receiving.browser = menerima dari browser

journal.window.import.transfer.receiving.device = menerima dari { $device } Anda

journal.window.import.transfer.receiving.generic = menerima dari perangkat yang dipasangkan

journal.window.import.transfer.sending.this.browser = mengirim dari browser ini

journal.window.import.unit.record = item

journal.window.import.unit.records = item

journal.window.import.upload.accepted.formats = menerima { $formats }

journal.window.import.upload.duplicate.running = impor ini sedang berlangsung.

journal.window.import.upload.duplicate.running.named = impor ini sedang berlangsung sebagai { $import_id }.

journal.window.import.upload.duplicate.saved = file ini sudah disiapkan sebelumnya.

journal.window.import.upload.duplicate.saved.named = file ini sudah disiapkan sebelumnya sebagai { $import_id }.

journal.window.import.upload.saved.named = { $name }: disimpan

journal.window.import.upload.saved.setup.unconfirmed = { $name }: disimpan, tetapi penyiapan impor tidak dapat dipastikan. periksa impor Anda sebelum memilihnya lagi.

journal.window.import.visible.text.a.short.note.about.what.this = catatan singkat tentang isi ini, agar lebih mudah ditemukan nanti

journal.window.import.visible.text.checking.import = memeriksa impor…

journal.window.import.visible.text.completed = selesai

journal.window.import.visible.text.configure.and.start = opsi

journal.window.import.visible.text.contains.gaps = memiliki bagian yang kosong

journal.window.import.visible.text.content = konten

journal.window.import.visible.text.couldn.t.check.status.reload.to = tidak dapat memeriksa status. muat ulang untuk mencoba lagi.

journal.window.import.visible.text.couldn.t.load.import.details = tidak dapat memuat detail impor.

journal.window.import.visible.text.couldn.t.load.more.imports = tidak dapat memuat lebih banyak impor.

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = tidak dapat memuat pilihan ini. buka ulang impor untuk mencoba lagi.

journal.window.import.visible.text.couldn.t.save.this.choice.try = tidak dapat menyimpan pilihan ini. coba lagi.

journal.window.import.visible.text.date.range = rentang tanggal:

journal.window.import.visible.text.drop.a.file.here.or.choose = lepaskan file di sini atau pilih file

journal.window.import.visible.text.duration = durasi:

journal.window.import.visible.text.entities.seeded = entitas yang dibuat:

journal.window.import.visible.text.entries.written = entri yang ditulis:

journal.window.import.visible.text.error = kesalahan:

journal.window.import.visible.text.error.loading.content = kesalahan saat memuat konten

journal.window.import.visible.text.error.loading.content.variant2 = Kesalahan saat memuat konten

journal.window.import.visible.text.folder.saved.but.import.setup.could = folder disimpan, tetapi penyiapan impor tidak dapat dipastikan. periksa impor Anda sebelum memilihnya lagi.

journal.window.import.visible.text.import.id = ID impor:

journal.window.import.visible.text.leave.this.empty.to.use.recording = kosongkan ini untuk memakai nama file rekaman. manifes dan rekamannya harus berada bersama di folder yang dipilih. manifes dapat menyebutkan waktunya sendiri.

journal.window.import.visible.text.loading = memuat…

journal.window.import.visible.text.loading.content = memuat konten…

journal.window.import.visible.text.loading.imports = memuat impor…

journal.window.import.visible.text.no.content.available = Tidak ada konten yang tersedia

journal.window.import.visible.text.no.creation.date.was.found.in = tidak ada tanggal pembuatan yang ditemukan di file ini. pilih tanggalnya, atau pertahankan tanggal unggahan.

journal.window.import.visible.text.no.items.found = tidak ada item yang ditemukan

journal.window.import.visible.text.optional = (opsional)

journal.window.import.visible.text.original.saved.description.unavailable = file asli disimpan (deskripsi tidak tersedia)

journal.window.import.visible.text.overview = ikhtisar

journal.window.import.visible.text.overview.unavailable = ikhtisar tidak tersedia

journal.window.import.visible.text.paste.text.or.drop.a.file = tempel teks atau lepaskan file. Anda akan mengonfirmasi tanggal sebelum dimasukkan.

journal.window.import.visible.text.preparing.preview = menyiapkan pratinjau…

journal.window.import.visible.text.preview.import = pratinjau impor

journal.window.import.visible.text.preview.then.merge.your.archive = pratinjau, lalu gabungkan arsip Anda

journal.window.import.visible.text.preview.your.recordings = pratinjau rekaman Anda

journal.window.import.visible.text.progress = progres

journal.window.import.visible.text.ready.to.sync.recordings.into.your = siap menyinkronkan rekaman ke jurnal Anda.

journal.window.import.visible.text.saving.folder.this.can.take.a = menyimpan folder… ini dapat memakan waktu cukup lama untuk folder besar.

journal.window.import.visible.text.select.this.tab.to.browse.imported = pilih tab ini untuk menelusuri konten yang diimpor

journal.window.import.visible.text.stalled = macet

journal.window.import.visible.text.stalled.no.updates.in.minutes = macet: tidak ada pembaruan selama 10 menit.

journal.window.import.visible.text.start.import = mulai impor

journal.window.import.visible.text.starting = memulai

journal.window.import.visible.text.status.unavailable = status tidak tersedia

journal.window.import.visible.text.still.working = masih diproses…

journal.window.import.visible.text.the.zip.includes.your.settings.and = ZIP tersebut mencakup pengaturan dan kredensial Anda. log pemrosesan, indeks dan cache yang dapat dibangun ulang, file pengunci, dan file sementara tidak disertakan. penggabungan mempertahankan pengaturan dan koneksi jurnal penerima.

journal.window.import.visible.text.this.import.could.not.be.confirmed = impor ini tidak dapat dipastikan. periksa impor Anda sebelum memilihnya lagi.

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = impor ini tidak dapat dipastikan selesai.

journal.window.import.visible.text.this.pdf.uses.its.own.dates = { $slot1 } ini menggunakan tanggalnya sendiri. Anda dapat memilih tanggal untuk file ini.

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = untuk mengambil salinan keluar dari jurnal ini, siapkan salinannya di halaman ekspor.

journal.window.import.visible.text.turn.this.on.if.you.want = berlaku untuk impor ini dan impor serupa berikutnya. jika nonaktif, salinan yang diunggah akan dihapus dari jurnal Anda setelah dibaca; impor sebelumnya tetap seperti adanya.

journal.window.import.visible.text.unconfirmed = belum terkonfirmasi

journal.window.import.visible.text.unknown.import.source = sumber impor tidak diketahui

journal.window.import.visible.text.upload.your.file = unggah file Anda

journal.window.import.visible.text.uploading.your.file.keep.this.page = mengunggah file Anda… tetap buka halaman ini sampai selesai.

journal.window.import.visible.text.validate = validasi

journal.window.import.visible.text.validating = memvalidasi

journal.window.import.waiting.heading = menunggu tinjauan Anda

journal.window.import.waiting.review = tinjau

journal.window.import.window.explanation.could.not.preview.this.import = tidak dapat mempratinjau impor ini

journal.window.import.window.explanation.failed.to.save.import = Gagal menyimpan impor

journal.window.import.window.explanation.failed.to.save.import.settings = Gagal menyimpan pengaturan impor

journal.window.import.window.explanation.failed.to.start.import = Gagal memulai impor

journal.window.import.window.explanation.malformed.import.history.response = Respons riwayat impor berformat salah

journal.window.import.window.explanation.stalled.no.updates.in.minutes = macet: tidak ada pembaruan selama 10 menit

journal.window.import.window.explanation.thinking.progress.is.unavailable = progres pemikiran tidak tersedia

journal.window.ingest.notice.app.newer = aplikasi solstone di perangkat itu lebih baru daripada jurnal Anda. perbarui jurnal Anda.

journal.window.ingest.notice.app.older = aplikasi solstone di perangkat itu terlalu usang untuk jurnal Anda. perbarui aplikasi solstone di perangkat itu.

journal.window.ingest.notice.cleared.named = jurnal Anda kembali menerima unggahan dari { $device_name }

journal.window.ingest.notice.cleared.unnamed = jurnal Anda kembali menerima unggahan dari salah satu perangkat Anda

journal.window.ingest.notice.raised.named = jurnal Anda menolak unggahan dari { $device_name }

journal.window.ingest.notice.raised.unnamed = jurnal Anda menolak unggahan dari salah satu perangkat Anda

journal.window.ingest.notice.tmux.newer = solstone for tmux di perangkat itu lebih baru daripada jurnal Anda. perbarui jurnal Anda.

journal.window.ingest.notice.tmux.older = solstone for tmux di perangkat itu terlalu usang untuk jurnal Anda. perbarui solstone for tmux.

journal.window.loading.activities = memuat aktivitas…

journal.window.loading.agents = memuat agen…

journal.window.loading.backup = memuat cadangan…

journal.window.loading.day = memuat hari…

journal.window.loading.entities = memuat entitas…

journal.window.loading.facets = memuat faset…

journal.window.loading.health = memuat kesehatan sistem…

journal.window.loading.home = memuat hari Anda…

journal.window.loading.import = memuat impor…

journal.window.loading.map = memuat peta…

journal.window.loading.memories = memuat kenangan…

journal.window.loading.more = memuat lainnya…

journal.window.loading.network = memuat perangkat…

journal.window.loading.profile = memuat profil…

journal.window.loading.records = memuat item…

journal.window.loading.search = memuat pencarian…

journal.window.loading.settings = memuat pengaturan…

journal.window.loading.sources = memuat sumber…

journal.window.loading.speakers = memuat pembicara…

journal.window.loading.stats = memuat statistik…

journal.window.loading.status = memuat status…

journal.window.loading.support = memuat dukungan…

journal.window.loading.thinking = memuat pengaturan pemikiran…

journal.window.loading.threads = memuat benang merah…

journal.window.loading.transcripts = memuat transkrip…

journal.window.loading.year = memuat tahun…

journal.window.local.access.consent.needed = membuka akses lokal memungkinkan akun mana pun di komputer jurnal Anda, dan program apa pun yang berjalan di sana, membuka jurnal Anda tanpa bertanya. konfirmasi untuk mengaktifkannya.

journal.window.local.access.heading = buka jurnal Anda

journal.window.local.access.instruction.other = buka jurnal Anda dari aplikasi jurnal di mac, atau jalankan { $open_command } di terminal.

journal.window.local.access.instruction.windows = jika jurnal ini milik Anda, buka jurnal tersebut dari aplikasi jurnal, atau jalankan { $open_command } di terminal.

journal.window.local.access.invalid.open = tentukan apakah akses lokal terbuka: { $slot1 } atau { $slot2 }.

journal.window.local.access.link.expired = tautan ini sudah digunakan atau telah kedaluwarsa.

journal.window.local.access.save.failed = pilihan Anda tidak dapat disimpan. silakan coba lagi.

journal.window.local.access.unavailable = pilihan ini perlu koneksi pribadi jurnal Anda, yang saat ini tidak berjalan di komputer jurnal Anda. akses lokal tetap terbuka sampai koneksi itu berjalan.

journal.window.not.found.detail = URL yang diminta tidak ditemukan di server. Jika Anda memasukkan URL secara manual, periksa ejaannya dan coba lagi.

journal.window.not.found.heading = Tidak Ditemukan

journal.window.not.found.title = 404 Tidak Ditemukan

journal.window.notifications.back = notifikasi

journal.window.notifications.device.mac.update.named.body = buka aplikasi solstone di { $device_name } untuk memeriksanya. mungkin masih perlu diunduh.

journal.window.notifications.device.mac.update.named.title = pembaruan solstone tersedia di { $device_name }

journal.window.notifications.device.mac.update.unnamed.body = buka aplikasi solstone di mac tersebut untuk memeriksanya. mungkin masih perlu diunduh.

journal.window.notifications.device.mac.update.unnamed.title = pembaruan solstone tersedia di salah satu Mac Anda

journal.window.notifications.device.windows.offline.named.body = jurnal Anda tidak dapat dijangkau dari { $device_name }. item tetap tersimpan di PC tersebut selama jurnal tidak dapat dijangkau. buka aplikasi solstone di { $device_name } untuk memeriksa koneksi.

journal.window.notifications.device.windows.offline.named.title = jurnal Anda tidak dapat dijangkau dari { $device_name }

journal.window.notifications.device.windows.offline.resolved.named.body = jurnal Anda tidak dapat dijangkau dari { $device_name }, dan kemudian kembali dapat dijangkau. buka aplikasi solstone di { $device_name } jika Anda ingin memeriksa koneksinya.

journal.window.notifications.device.windows.offline.resolved.unnamed.body = jurnal Anda tidak dapat dijangkau dari PC tersebut, dan kemudian kembali dapat dijangkau. buka aplikasi solstone di sana jika Anda ingin memeriksa koneksinya.

journal.window.notifications.device.windows.offline.unnamed.body = jurnal Anda tidak dapat dijangkau dari PC tersebut. item tetap tersimpan di PC tersebut selama jurnal tidak dapat dijangkau. buka aplikasi solstone di sana untuk memeriksa koneksi.

journal.window.notifications.device.windows.offline.unnamed.title = salah satu PC windows Anda tidak dapat menjangkau jurnal Anda

journal.window.notifications.device.windows.permission.named.body = sumber di { $device_name } perlu izin di windows. buka aplikasi solstone di { $device_name } untuk memeriksa sumbernya.

journal.window.notifications.device.windows.permission.named.title = sumber di { $device_name } perlu izin Anda

journal.window.notifications.device.windows.permission.resolved.named.body = sumber di { $device_name } perlu izin di windows, dan hal itu kemudian teratasi. buka aplikasi solstone di { $device_name } jika Anda ingin memeriksa sumbernya.

journal.window.notifications.device.windows.permission.resolved.unnamed.body = sumber di PC tersebut perlu izin di windows, dan hal itu kemudian teratasi. buka aplikasi solstone di PC tersebut jika Anda ingin memeriksa sumbernya.

journal.window.notifications.device.windows.permission.unnamed.body = sumber di PC tersebut perlu izin di windows. buka aplikasi solstone di PC tersebut untuk memeriksa sumbernya.

journal.window.notifications.device.windows.permission.unnamed.title = sumber di salah satu PC windows Anda perlu izin Anda

journal.window.notifications.device.windows.stopped.named.body = penerimaan di { $device_name } mengalami masalah. buka aplikasi solstone di { $device_name } untuk memeriksa apa yang terjadi.

journal.window.notifications.device.windows.stopped.named.title = penerimaan mengalami masalah di { $device_name }

journal.window.notifications.device.windows.stopped.resolved.named.body = penerimaan di { $device_name } mengalami masalah, dan hal itu kemudian teratasi. buka aplikasi solstone di { $device_name } jika Anda ingin memeriksanya.

journal.window.notifications.device.windows.stopped.resolved.unnamed.body = penerimaan di PC tersebut mengalami masalah, dan hal itu kemudian teratasi. buka aplikasi solstone di PC tersebut jika Anda ingin memeriksanya.

journal.window.notifications.device.windows.stopped.unnamed.body = penerimaan di PC tersebut mengalami masalah. buka aplikasi solstone di PC tersebut untuk memeriksa apa yang terjadi.

journal.window.notifications.device.windows.stopped.unnamed.title = penerimaan mengalami masalah di salah satu PC windows Anda

journal.window.notifications.devices.empty = tidak ada perangkat yang mengaktifkan peringatan

journal.window.notifications.devices.failed = tidak dapat memuat daftar perangkat ini

journal.window.notifications.door.count = { $count ->
   *[other] { $count } belum dibaca di jurnal Anda
}

journal.window.notifications.door.cta = buka notifikasi

journal.window.notifications.door.unknown = notifikasi terbaru

journal.window.notifications.door.zero = semua sudah terkini

journal.window.notifications.empty = belum ada notifikasi

journal.window.notifications.failed = tidak dapat membuka notifikasi ini

journal.window.notifications.filter.all = semua

journal.window.notifications.filter.unread = { $count ->
   *[other] belum dibaca ({ $count })
}

journal.window.notifications.group.earlier = sebelumnya

journal.window.notifications.group.today = hari ini

journal.window.notifications.group.yesterday = kemarin

journal.window.notifications.kind.security = keamanan

journal.window.notifications.loading = memuat notifikasi...

journal.window.notifications.locked = jurnal ini terkunci

journal.window.notifications.mark.all = { $count ->
   *[other] tandai semua sebagai dibaca ({ $count })
}

journal.window.notifications.mark.read = tandai dibaca

journal.window.notifications.mark.shown = { $count ->
   *[other] tandai yang ditampilkan di sini sebagai dibaca ({ $count })
}

journal.window.notifications.mark.unread = tandai belum dibaca

journal.window.notifications.more = muat notifikasi yang lebih lama

journal.window.notifications.notice.unread = belum dibaca

journal.window.notifications.offline = tidak dapat terhubung ke jurnal Anda saat ini

journal.window.notifications.old = jurnal ini belum menyimpan riwayat notifikasi

journal.window.notifications.open = buka

journal.window.notifications.open.agents = buka agen

journal.window.notifications.open.backup = buka cadangan

journal.window.notifications.open.device = periksa perangkat ini

journal.window.notifications.open.network = buka jaringan

journal.window.notifications.open.status = buka status

journal.window.notifications.open.storage = buka pengaturan penyimpanan

journal.window.notifications.open.thinking = buka pemikiran

journal.window.notifications.page.lede = disimpan di jurnal Anda. membaca salah satunya di sini menutup peringatannya di browser Anda.

journal.window.notifications.page.title = notifikasi

journal.window.notifications.permission.allow = izinkan peringatan

journal.window.notifications.permission.allowed = peringatan diizinkan

journal.window.notifications.permission.blocked = peringatan diblokir

journal.window.notifications.placeholder.body = Anda juga dapat menandai notifikasi sebagai dibaca tanpa membukanya.

journal.window.notifications.placeholder.title = pilih notifikasi

journal.window.notifications.read = dibaca

journal.window.notifications.registration = perangkat ini dapat menampilkan peringatan. notifikasi tetap ada di daftar ini apa pun keadaannya.

journal.window.notifications.rejected = jurnal Anda tidak menyimpan perubahan itu

journal.window.notifications.remote.sync = diperbarui dari perangkat lain.

journal.window.notifications.remove = keluarkan

journal.window.notifications.remove.confirm.body = ini mengeluarkannya dari riwayat notifikasi Anda di semua perangkat.

journal.window.notifications.remove.confirm.cancel = batal

journal.window.notifications.remove.confirm.ok = keluarkan

journal.window.notifications.remove.confirm.title = keluarkan notifikasi ini dari daftar Anda?

journal.window.notifications.remove.note = ini hanya mengeluarkannya dari daftar ini. ini tidak menyelesaikan masalahnya.

journal.window.notifications.remove.short = keluarkan

journal.window.notifications.remove.warning = ini hanya mengeluarkan notifikasi dari daftar Anda. peringatan itu sendiri tetap aktif sampai diperbaiki.

journal.window.notifications.retry = coba lagi

journal.window.notifications.settings.browser.default = tampilkan spanduk sistem selama tab jurnal terbuka di browser ini.

journal.window.notifications.settings.browser.denied = browser ini memblokir notifikasi untuk alamat ini. izinkan notifikasi untuk situs ini di pengaturan browser Anda, lalu muat ulang tampilan ini.

journal.window.notifications.settings.browser.embedded = saat jurnal Anda dibuka di dalam aplikasi solstone, aplikasi tersebut menangani peringatan untuk perangkat ini.

journal.window.notifications.settings.browser.granted = peringatan aktif di browser ini.

journal.window.notifications.settings.browser.test = kirim peringatan uji

journal.window.notifications.settings.browser.test.failed = jurnal tidak mengonfirmasi pengujian.

journal.window.notifications.settings.browser.test.saved = disimpan di riwayat notifikasi.

journal.window.notifications.settings.browser.title = peringatan di browser ini

journal.window.notifications.settings.browser.turn.on = aktifkan peringatan browser

journal.window.notifications.settings.browser.unsupported = browser ini tidak mendukung spanduk notifikasi sistem. Anda tetap dapat membaca semuanya di riwayat notifikasi.

journal.window.notifications.settings.devices.ambiguous = tidak dapat dijeda dari sini

journal.window.notifications.settings.devices.ambiguous.note = pendaftaran peringatan ini tidak dapat dicocokkan dengan satu perangkat di sini. ubah peringatan di perangkat tersebut sebagai gantinya.

journal.window.notifications.settings.devices.empty = belum ada perangkat yang dipasangkan yang terdaftar untuk peringatan. aktifkan peringatan di aplikasi solstone di ponsel atau komputer Anda.

journal.window.notifications.settings.devices.failed = tidak dapat memuat daftar perangkat yang dipasangkan.

journal.window.notifications.settings.devices.lede = terakhir kali setiap perangkat terdaftar untuk peringatan. menjeda akan menghentikan peringatan baru di perangkat itu tanpa melepaskan pemasangannya.

journal.window.notifications.settings.devices.network = buka jaringan

journal.window.notifications.settings.devices.pause = jeda peringatan

journal.window.notifications.settings.devices.paused = peringatan dijeda

journal.window.notifications.settings.devices.paused.note = melanjutkan hanya mengaktifkan lagi peringatan dari jurnal Anda. peringatan tetap harus aktif di pengaturan perangkat tersebut.

journal.window.notifications.settings.devices.registered = terakhir terdaftar { $time }

journal.window.notifications.settings.devices.resume = lanjutkan peringatan

journal.window.notifications.settings.devices.this = perangkat ini

journal.window.notifications.settings.devices.title = perangkat yang menerima peringatan

journal.window.notifications.settings.devices.unpair = untuk melepaskan pemasangan perangkat dari jurnal Anda, buka jaringan.

journal.window.notifications.settings.history.body = baca setiap notifikasi yang disimpan di jurnal Anda, bahkan saat peringatan dinonaktifkan.

journal.window.notifications.settings.history.title = riwayat notifikasi

journal.window.notifications.settled = tidak ada lagi yang perlu dilakukan di sini.

journal.window.notifications.settled.day = tidak ada lagi yang perlu dilakukan di sini. ini terselesaikan { $day }.

journal.window.notifications.stale = jumlah mungkin sudah usang

journal.window.notifications.stale.saved = menampilkan notifikasi tersimpan dari { $time }. jumlah yang belum dibaca mungkin sudah usang.

journal.window.notifications.state.resolved = terselesaikan

journal.window.notifications.state.withdrawn = ditarik

journal.window.notifications.today = buka hari ini

journal.window.notifications.today.count = { $count ->
   *[other] notifikasi · { $count }
}

journal.window.notifications.today.stale = notifikasi · jumlah mungkin sudah usang

journal.window.notifications.today.unknown = notifikasi

journal.window.notifications.today.zero = notifikasi

journal.window.notifications.undo.action = urungkan

journal.window.notifications.undo.text = { $count ->
   *[other] { $count } ditandai dibaca. notifikasi yang masuk sesudahnya tetap belum dibaca.
}

journal.window.notifications.unread = belum dibaca

journal.window.notifications.unread.count = { $count ->
   *[other] { $count } belum dibaca
}

journal.window.notifications.unread.empty = tidak ada yang belum dibaca

journal.window.notifications.week.deleted.body = refleksi mingguan tersebut sudah dihapus, jadi ringkasannya dikeluarkan dari notifikasi ini.

journal.window.notifications.week.deleted.title = minggu tersebut tidak lagi ada di jurnal Anda

journal.window.notifications.week.failed.body = notifikasi ini tetap belum dibaca sampai minggu tersebut dimuat di layar.

journal.window.notifications.week.failed.title = tidak dapat memuat minggu tersebut

journal.window.notifications.week.loading = memuat minggu tersebut dari jurnal Anda...

journal.window.notifications.week.open = buka halaman minggu tersebut

journal.window.security.notice.device.body = aplikasi solstone di sana belum memiliki perbaikan keamanan. perbarui aplikasi itu ke { $version } atau lebih baru.

journal.window.security.notice.device.named.title = pembaruan keamanan tersedia untuk aplikasi solstone di "{ $device_name }"

journal.window.security.notice.device.unnamed.title = pembaruan keamanan tersedia untuk aplikasi solstone di salah satu perangkat Anda

journal.window.security.notice.journal.title = pembaruan keamanan tersedia untuk jurnal Anda

journal.window.security.notice.restart.title = mulai ulang untuk menyelesaikan pembaruan keamanan

journal.window.body.hide.copy.check = periksa

journal.window.body.hide.copy.no.answer.hide.day = data tubuh dari { $day } mungkin sudah disembunyikan.

journal.window.body.hide.copy.no.answer.unhide.day = data tubuh dari { $day } mungkin sudah ditampilkan lagi.

journal.window.body.hide.data.not.hidden = data tubuh dari { $day } tidak disembunyikan.

journal.setup.request.failed = tidak dapat menyelesaikan langkah itu. coba lagi.

journal.setup.request.unanswered = tidak ada respons

journal.window.notifications.security.original = pemberitahuan asli: { $title }

journal.window.notifications.security.resolved = pemberitahuan pembaruan keamanan terselesaikan

journal.window.notifications.security.withdrawn = pemberitahuan pembaruan keamanan ditarik kembali

journal.window.import.ox.detail.document.choice = file ini bukan ekspor yang dikenali jurnal Anda. Anda tetap dapat memasukkannya sebagai dokumen untuk dibaca dan dicari.

journal.window.notifications.security.resolved.device = pemberitahuan pembaruan keamanan untuk "{ $device_name }" terselesaikan

journal.window.notifications.security.withdrawn.device = pemberitahuan pembaruan keamanan untuk "{ $device_name }" ditarik kembali

journal.window.import.detail.merge.choices.hidden = tempat atau nama yang Anda sembunyikan di arsip disembunyikan di sini juga.
