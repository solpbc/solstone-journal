journal.cli.backfill.committed = đã ghi xong

journal.cli.backfill.day.missing = không tìm thấy ngày { $day } trong nhật ký

journal.cli.backfill.days = không liệt kê được các ngày trong chronicle: { $error }

journal.cli.backfill.flags.conflict = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: lỗi: đối số { $flag }: không được dùng cùng đối số { $previous }

journal.cli.backfill.flags.missing = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: lỗi: đối số { $day_flag }: cần một đối số

journal.cli.backfill.flags.unknown = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: lỗi: đối số không nhận diện được: { $argument }

journal.cli.backfill.help = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }xử lý bù: thêm bản ghi xử lý trống vào các đầu ra gốc bị kẹt chỉ có header{ $line_break }của { $handlers }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }ngày theo định dạng { $date_format }; mặc định là mọi ngày{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }viết lại các header { $jsonl_format } đủ điều kiện với bản ghi xử lý trống{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }xem trước các đầu ra đủ điều kiện mà không ghi thay đổi{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }bật đầu ra chi tiết{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }bật log gỡ lỗi

journal.cli.backfill.identity.ambiguous = thư mục luồng dữ liệu có tên "{ $default_stream }" không biểu diễn được thành mã định danh bản ghi: { $path }

journal.cli.backfill.identity.duplicate = nhiều đoạn dùng chung luồng dữ liệu { $stream } khóa { $key }

journal.cli.backfill.identity.encoding = đường dẫn đoạn không biểu diễn được bằng { $encoding }: { $path }

journal.cli.backfill.invalid.day = cần ngày theo định dạng { $date_format }

journal.cli.backfill.marker = đã đóng dấu { $path }, nhưng không đánh dấu được ngày { $day } là đã cập nhật: { $error }

journal.cli.backfill.preview = chạy thử (không ghi thay đổi)

journal.cli.backfill.segment.directory = không liệt kê được thư mục đoạn { $path }: { $error }

journal.cli.backfill.segments = không liệt kê được các đoạn của ngày { $day }: { $error }

journal.cli.backfill.stamp.changed = không đóng dấu được { $path }: tệp đã thay đổi sau khi phân loại

journal.cli.backfill.stamp.read = không đóng dấu được { $path }: không đọc lại được tệp: { $error }

journal.cli.backfill.stamp.write = không đóng dấu được { $path }: không ghi được: { $error }

journal.cli.backfill.stream.directory = không liệt kê được thư mục luồng dữ liệu { $path }: không phải thư mục

journal.cli.backfill.stream.encoding = luồng dữ liệu của đoạn không biểu diễn được bằng { $encoding }: { $path }

journal.cli.maintenance.backup.erase = xóa hẳn khỏi bản sao lưu: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = xóa hẳn khỏi bản sao lưu: lỗi { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = xóa hẳn khỏi bản sao lưu: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = sao lưu: lỗi { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = sao lưu: lỗi { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = sao lưu: ok { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = sao lưu: đã bỏ qua. sao lưu đang tạm dừng nên không chạy. chạy `{ $resume }` để bắt đầu lại.

journal.cli.maintenance.backup.prune.error = dọn bớt bản sao lưu: lỗi { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = dọn bớt bản sao lưu: lỗi { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = dọn bớt bản sao lưu: ok

journal.cli.maintenance.backup.prune.paused = dọn bớt bản sao lưu: đã bỏ qua. sao lưu đang tạm dừng nên không chạy. chạy `{ $resume }` để bắt đầu lại.

journal.cli.maintenance.backup.prune.skipped = dọn bớt bản sao lưu: đã bỏ qua

journal.cli.maintenance.backup.prune.skipped.reason = dọn bớt bản sao lưu: đã bỏ qua { $reason_field }{ $reason }

journal.cli.maintenance.backup.skipped = sao lưu: đã bỏ qua

journal.cli.maintenance.backup.taken.over = sao lưu: một bản sao khác của nhật ký đã tiếp quản sao lưu được mã hóa, nên tính năng này đang tắt ở đây. nhận trợ giúp trước khi thiết lập lại sao lưu: { $support_link }

journal.cli.maintenance.backup.unavailable = dịch vụ bảo trì sao lưu không có sẵn.

journal.cli.maintenance.backup.usage.offload = cách dùng: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: lỗi: đối số không nhận diện được: { $args }

journal.cli.maintenance.backup.usage.routine = cách dùng: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: lỗi: đối số không nhận diện được: { $args }

journal.cli.maintenance.backup.verify.error = xác minh bản sao lưu: lỗi { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = xác minh bản sao lưu: lỗi { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = xác minh bản sao lưu: ok { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = xác minh bản sao lưu: đã bỏ qua. sao lưu đang tạm dừng nên không chạy. chạy `{ $resume }` để bắt đầu lại.

journal.cli.maintenance.backup.verify.skipped = xác minh bản sao lưu: đã bỏ qua

journal.cli.maintenance.description.backup.erase = gỡ cả khỏi bản sao lưu những gì bạn đã xóa hẳn, nếu bạn đã chọn như vậy.

journal.cli.maintenance.description.backup.offload = chuyển tệp phương tiện gốc đã xác minh sang bản sao lưu sau khi sao lưu.

journal.cli.maintenance.description.backup.prune = áp dụng quy tắc thời gian giữ cho bản sao lưu được mã hóa.

journal.cli.maintenance.description.backup.run = chạy sao lưu được mã hóa.

journal.cli.maintenance.description.backup.verify = xác minh việc đọc lại bản sao lưu được mã hóa.

journal.cli.maintenance.description.faces.backfill = làm mới đề xuất ảnh hồ sơ từ cuộc họp, gồm cả cuộc họp trước đó.

journal.cli.maintenance.description.health.mark.raw = liệt kê tệp phương tiện gốc đã sẵn sàng để gỡ.

journal.cli.maintenance.description.health.prune.logs = dọn bớt log vận hành cũ.

journal.cli.maintenance.description.retention.owner.voice.originals = hoàn tất xóa âm thanh gốc của các bản ghi âm gần đây đã xử lý khi bật "bỏ qua giọng nói của người khác".

journal.cli.maintenance.description.speakers.backfill.labels = đặt tên người nói, không dùng mô hình, trong âm thanh chưa có nhãn người nói.

journal.cli.maintenance.description.speakers.backfill.pool = cập nhật danh sách giọng nói từ âm thanh đã chép lời, rồi tìm giọng nói của bạn.

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = tìm các cặp giọng nói có thể là cùng một người, cho màn hình đề xuất.

journal.cli.maintenance.description.speakers.consolidate.pool = gộp các giọng nói chưa đặt tên nghe giống cùng một người.

journal.cli.maintenance.description.speakers.discover.voices = làm mới bộ nhớ đệm tìm giọng nói lặp lại.

journal.cli.maintenance.description.speakers.name.variants = tìm các biến thể tên người nói cho màn hình đề xuất.

journal.cli.maintenance.description.trash.erase = hoàn tất các bước trong thùng rác bị gián đoạn do dừng và xóa hẳn những mục đã hết số ngày chờ.

journal.cli.maintenance.face.generation = đợt xử lý bù khuôn mặt không được cho chạy

journal.cli.maintenance.face.log.cache = không lưu được bộ nhớ đệm quét xử lý bù khuôn mặt: { $detail }

journal.cli.maintenance.face.log.deferred = đã để bước khôi phục sự tham gia của khuôn mặt lại sau: { $detail }

journal.cli.maintenance.face.log.failed = không xử lý bù được khuôn mặt: { $detail }

journal.cli.maintenance.face.priority = mức ưu tiên lịch sử khuôn mặt không có sẵn: { $error }

journal.cli.maintenance.face.reconciliation = đối chiếu khuôn mặt: { $error }

journal.cli.maintenance.health.config.days = { $field } phải là số nguyên dương

journal.cli.maintenance.health.config.enabled = { $field } phải là boolean

journal.cli.maintenance.health.keep = { $routine }: cài đặt thời gian giữ của bạn giữ lại mọi tệp phương tiện gốc.

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: không liệt kê được một số mục:

journal.cli.maintenance.health.mark.summary = { $routine }: mục mới: { $new }.{ $line_break }  tổng hiện tại: { $total }.

journal.cli.maintenance.health.mark.unavailable = { $routine }: không lập được danh sách: { $error }

journal.cli.maintenance.health.prune.args.integer = cách dùng: { $command } { $syntax }{ $line_break }{ $command }: lỗi: đối số { $flag }: giá trị số nguyên không hợp lệ: "{ $value }"

journal.cli.maintenance.health.prune.args.missing = cách dùng: { $command } { $syntax }{ $line_break }{ $command }: lỗi: đối số { $flag }: cần một đối số

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag } phải là số nguyên dương

journal.cli.maintenance.health.prune.args.unexpected = cách dùng: { $command } { $syntax }{ $line_break }{ $command }: lỗi: đối số không nhận diện được: { $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $indent }{ $class }: { $files } tệp, { $dirs } thư mục bộ nhớ đệm, { $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine }: đã tắt

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = thư mục nhật ký không có sẵn

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: sẽ dọn bớt { $files } tệp log vận hành, { $dirs } thư mục bộ nhớ đệm, { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.queue = đã gỡ một log, nhưng không xếp hàng cập nhật tìm kiếm được: { $error }

journal.cli.maintenance.health.prune.refused = { $routine }: không dọn bớt được một số log: { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: không dọn bớt được một số log: công cụ thời gian giữ từ chối mà không nêu tên mục nào.

journal.cli.maintenance.health.prune.result = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: đã dọn bớt { $files } tệp log vận hành, { $dirs } thư mục bộ nhớ đệm, { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.unavailable = { $routine }: không dọn bớt log được: { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }lỗi: không xác định được ngày giữ lại của mục này

journal.cli.maintenance.health.prune.unreadable = { $indent }lỗi: { $detail }

journal.cli.maintenance.health.unavailable = dịch vụ bảo trì của nhật ký không có sẵn.

journal.cli.maintenance.health.usage = cách dùng: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: lỗi: đối số không nhận diện được: { $args }

journal.cli.maintenance.help.list = cách dùng: { $syntax }

journal.cli.maintenance.help.root = cách dùng: { $syntax }

journal.cli.maintenance.help.run = cách dùng: { $syntax }

journal.cli.maintenance.help.sync = cách dùng: { $syntax }

journal.cli.maintenance.list.empty = không tìm thấy tác vụ bảo trì nào.

journal.cli.maintenance.list.heading.description = mô tả

journal.cli.maintenance.list.heading.every = nhịp

journal.cli.maintenance.list.heading.id = id

journal.cli.maintenance.list.heading.runtime = chạy tối đa

journal.cli.maintenance.list.heading.status = trạng thái

journal.cli.maintenance.list.status.divergent = khác biệt

journal.cli.maintenance.list.status.missing = thiếu

journal.cli.maintenance.list.status.nothere = —

journal.cli.maintenance.list.status.synced = đã đồng bộ

journal.cli.maintenance.missing.root = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: thiếu đối số bắt buộc: { $argument }

journal.cli.maintenance.missing.run = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: thiếu đối số bắt buộc: { $argument }

journal.cli.maintenance.retention.import.owed = dọn dẹp âm thanh đã nhập chưa xong: { $error }

journal.cli.maintenance.retention.owed = dọn dẹp bản gốc giọng nói của bạn chưa xong: { $error }

journal.cli.maintenance.retention.summary = { $routine }: đã xóa { $deleted }, đã xóa không có bản ghi { $deleted_unrecorded }, đã không còn { $gone }, còn phải làm { $owed }, giữ lại vĩnh viễn { $refused }, không chứng minh được { $not_provable }, không còn gì phải làm { $not_owed }, bỏ qua khi đang bận { $skipped }, sự kiện không đọc được { $unknown }

journal.cli.maintenance.retention.usage = cách dùng: { $id } không nhận đối số.

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
   *[other] tác vụ bảo trì { $id } chưa được hỗ trợ ({ $count } đối số chuyển tiếp).
}

journal.cli.maintenance.routine.unknown = không rõ tác vụ bảo trì: { $id }. chạy `{ $command }` để xem các tác vụ có sẵn.

journal.cli.maintenance.schedule.error = lỗi đọc/cập nhật { $path }: { $error } (nguyên nhân: { $error })

journal.cli.maintenance.schedule.io = lỗi i/o lịch chạy: { $detail }

journal.cli.maintenance.schedule.malformed = cấu hình lịch chạy sai định dạng tại { $path }

journal.cli.maintenance.schedule.metadata = khóa siêu dữ liệu lịch chạy không rõ: { $keys }

journal.cli.maintenance.schedule.shape = { $path }: cấu hình lịch chạy phải là đối tượng JSON

journal.cli.maintenance.schedule.state.shape = trạng thái lịch chạy tại { $path } phải là đối tượng JSON

journal.cli.maintenance.speakers.discovery.helper = trình trợ giúp tìm giọng nói gặp lỗi ở { $stage }: { $reason }

journal.cli.maintenance.speakers.discovery.input = lỗi khi tìm giọng nói: { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = lỗi khi tìm giọng nói của bạn: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = không gộp được đề xuất người nói: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = không làm mới được cặp đề xuất người nói: { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = không xử lý bù được nhãn người nói: { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = không làm mới được biến thể tên người nói: { $error }

journal.cli.maintenance.speakers.not.admitted = đợt tìm giọng nói không được cho chạy khi bắt đầu bảo trì

journal.cli.maintenance.speakers.usage.backfill.labels = cách dùng: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = cách dùng: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = cách dùng: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = cách dùng: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = cách dùng: { $command }

journal.cli.maintenance.speakers.usage.name.variants = cách dùng: { $command }

journal.cli.maintenance.sync.added = đã thêm: { $count }: { $ids }

journal.cli.maintenance.sync.added.empty = đã thêm: 0

journal.cli.maintenance.sync.disabled = đã tắt: { $count }: { $ids }

journal.cli.maintenance.sync.disabled.empty = đã tắt: 0

journal.cli.maintenance.sync.divergent = khác biệt: { $count }: { $ids }

journal.cli.maintenance.sync.divergent.empty = khác biệt: 0

journal.cli.maintenance.sync.removed = đã gỡ: { $count }: { $ids }

journal.cli.maintenance.sync.removed.empty = đã gỡ: 0

journal.cli.maintenance.sync.synced = đã đồng bộ: { $count }: { $ids }

journal.cli.maintenance.sync.synced.empty = đã đồng bộ: 0

journal.cli.maintenance.sync.warning.disabled = cảnh báo: lịch chạy { $id } đã tắt; giữ nguyên trạng thái đã tắt

journal.cli.maintenance.sync.warning.divergent = cảnh báo: lịch chạy { $id } khác biệt; giữ nguyên không đổi

journal.cli.maintenance.trash.erased = thùng rác: đã xóa hẳn { $erased }, đã xong { $finished }, đang chờ { $waiting }, thất bại { $failed }

journal.cli.maintenance.trash.error = thùng rác: { $failure }

journal.cli.maintenance.trash.usage = cách dùng: { $id } không nhận đối số.

journal.cli.maintenance.usage.face = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: đối số không nhận diện được: đối số đối chiếu khuôn mặt không mong đợi

journal.cli.maintenance.usage.unknown = cách dùng: { $syntax }{ $line_break }{ $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.reprocess.empty.range = không có dữ liệu cho các ngày { $day } đến { $through }

journal.cli.reprocess.facet.classification = { $path }: phân loại khía cạnh không hợp lệ

journal.cli.reprocess.facet.utf8 = khía cạnh không phải { $encoding }

journal.cli.reprocess.help = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }gửi một ngày đã qua trong nhật ký để xử lý lại{ $line_break }{ $line_break }đối số theo vị trí:{ $line_break }{ $day_column }ngày đã qua theo định dạng { $date_format }{ $line_break }{ $line_break }tùy chọn:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }hiện thông báo trợ giúp này rồi thoát{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }ngày kết thúc gồm cả ngày đó, theo định dạng { $date_format }{ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }yêu cầu thử lại một bước xử lý theo ngày bị lỗi{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }khía cạnh của bước đó; bắt buộc khi bước đó có khía cạnh{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }buộc chạy lại cả ngày từ đầu, giữ nguyên tệp đánh dấu (không{ $line_break }                     đánh dấu ngày là đã cập nhật){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }đánh dấu ngày có dữ liệu gốc mới để xử lý theo ngày xếp{ $line_break }                     hàng lại, rồi thúc đẩy xả hết hàng chờ{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }liệt kê các đầu ra theo ngày còn phải làm trong ngày hoặc khoảng{ $line_break }                     ngày và lý do, mà không gửi gì{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }dùng cùng { $owed_flag }, báo từng ngày dưới dạng trạng thái và số lượng:{ $line_break }                     tệp đánh dấu, phạm vi dữ liệu, số đầu ra theo ngày hiện có và{ $line_break }                     số đầu ra còn phải làm theo nguyên nhân{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }bật đầu ra chi tiết{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }bật log gỡ lỗi

journal.cli.reprocess.input.day = ngày không hợp lệ: { $day }

journal.cli.reprocess.intent.busy = ngày đã chọn đang thuộc một trình thực thi khác

journal.cli.reprocess.intent.invalid.day = ngày của công việc không hợp lệ

journal.cli.reprocess.intent.uncertain = chưa chắc đã đặt được dự định công việc vào vị trí: { $outcome }

journal.cli.reprocess.intent.unrecognized = dự định công việc không rõ

journal.cli.reprocess.native.arguments = không chạy được { $binary } { $verb } gốc: đối số không hợp lệ theo { $encoding }

journal.cli.reprocess.no.data = không có dữ liệu cho ngày { $day }

journal.cli.reprocess.no.engine = chưa chọn mô hình. chọn mô hình trên trang suy nghĩ, rồi thử lại

journal.cli.reprocess.owed.internal = { $flag } chỉ báo cáo; dùng { $function }

journal.cli.reprocess.owed.only = { $owed_flag } chỉ báo cáo; chưa gửi gì

journal.cli.reprocess.owed.summary = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] { $owed } đầu ra còn phải làm trong { $days } ngày đã qua; { $unreadable } ngày không đọc được
        }
    }
}

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] { $owed } đầu ra còn phải làm trong { $days } ngày đã qua: { $summary }; { $unreadable } ngày không đọc được
        }
    }
}

journal.cli.reprocess.past.only = xử lý lại chỉ áp dụng cho ngày đã qua (không xử lý lại được hôm nay hoặc ngày sắp tới)

journal.cli.reprocess.path.utf8 = đường dẫn nguồn không phải { $encoding }

journal.cli.reprocess.range.plan = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] kế hoạch xử lý lại từ đầu:{ $break }sẽ xếp hàng { $days } ngày có dữ liệu ({ $segments } đoạn). có thể xem tiến độ trong { $top } hoặc { $health }. yêu cầu vẫn giữ qua lần khởi động lại trình canh tiến trình; ngày không xong được từ đầu sẽ xong như lần xử lý lại bình thường.{ $break }việc này có thể mất nhiều giờ; việc hôm nay được ưu tiên trước giữa các tác vụ.{ $break }chạy lại với { $yes } để tiếp tục
    }
}

journal.cli.reprocess.range.saved = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] đã lưu yêu cầu xử lý lại từ đầu cho { $days } ngày ({ $segments } đoạn){ $break }xem tiến độ trong trạng thái; việc hôm nay được ưu tiên trước
    }
}

journal.cli.reprocess.record.invalid = bản ghi mục theo ngày sai định dạng: mã định danh mục theo ngày không hợp lệ

journal.cli.reprocess.record.io = lỗi i/o: { $cause }

journal.cli.reprocess.record.mismatch = bản ghi mục theo ngày sai định dạng: mã định danh không khớp trong bản ghi tại { $path }: cần { $expected }, tìm thấy { $found }

journal.cli.reprocess.retry.accepted = đầu ra theo ngày này đã được chấp nhận

journal.cli.reprocess.retry.disabled = mô-đun xử lý theo ngày không còn bật

journal.cli.reprocess.retry.invalid.day = ngày thử lại không hợp lệ

journal.cli.reprocess.retry.invalid.unit = mục thử lại không hợp lệ

journal.cli.reprocess.retry.missing = thiếu mục theo ngày

journal.cli.reprocess.retry.missing.evidence = thiếu bằng chứng đang giữ

journal.cli.reprocess.retry.no.longer.held = mục không còn được giữ

journal.cli.reprocess.retry.not.daily = không phải việc hàng ngày

journal.cli.reprocess.retry.state = không thử lại được mục theo ngày này khi chưa giải quyết trạng thái hiện tại

journal.cli.reprocess.schedule.lookback = khoảng lùi lại của lịch chạy theo ngày nằm ngoài { $range }

journal.cli.reprocess.schema.missing = thiếu đường dẫn câu lệnh lược đồ

journal.cli.reprocess.schema.name = lược đồ phải là tên tệp

journal.cli.reprocess.shape.invalid = dạng thức không hợp lệ cho { $path }

journal.cli.reprocess.shape.object = tệp đi kèm dạng thức không phải đối tượng

journal.cli.reprocess.shape.written = dạng thức nguồn đã ghi không hợp lệ: { $path }

journal.cli.reprocess.source.json.object = { $path } không phải đối tượng { $encoding }

journal.cli.reprocess.source.line.error = { $path } dòng { $line }: { $error }

journal.cli.reprocess.source.line.object = { $path } dòng { $line } không phải đối tượng

journal.cli.reprocess.source.symlink = đường dẫn nguồn theo ngày là liên kết tượng trưng: { $path }

journal.cli.reprocess.source.utf8 = đường dẫn nguồn theo ngày không phải { $encoding }

journal.cli.reprocess.submitted.from.scratch = đã gửi yêu cầu xử lý lại (làm lại từ đầu) cho { $day }

journal.cli.reprocess.submitted.mark.updated = đã gửi yêu cầu xử lý lại (đánh dấu có dữ liệu mới) cho { $day }

journal.cli.reprocess.submitted.process.now = đã gửi yêu cầu xử lý lại (xử lý ngay) cho { $day }

journal.cli.reprocess.talent.overrides = không đọc được ghi đè mô-đun xử lý từ { $path }

journal.cli.reprocess.template.utf8 = tên câu lệnh mẫu không phải { $encoding }

journal.cli.reprocess.through.order = { $through_flag } phải sau hoặc bằng ngày bắt đầu

journal.cli.reprocess.through.required = { $through_flag } cần { $from_scratch_flag }

journal.cli.reprocess.unit.failed = không xử lý lại được mục: { $error }

journal.cli.reprocess.unit.saved = đã lưu yêu cầu thử lại cho { $unit } của ngày { $day }

journal.cli.reprocess.unreadable = { $day }  (không đọc được: { $error })

journal.cli.reprocess.usage.conflict = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: lỗi: đối số { $option }: không được dùng cùng đối số { $previous }

journal.cli.reprocess.usage.missing.day = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: lỗi: thiếu đối số bắt buộc: { $positional }

journal.cli.reprocess.usage.missing.value = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: lỗi: đối số { $option }: cần một đối số

journal.cli.reprocess.usage.requires = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: lỗi: đối số { $option }: cần { $required }

journal.cli.reprocess.usage.unknown = cách dùng: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: lỗi: đối số không nhận diện được: { $arguments }

journal.cli.reprocess.waiting = yêu cầu đã lưu; khởi động dịch vụ nền bằng { $start_command } để xử lý

journal.cli.schedule.cell.disabled = đã tắt

journal.cli.schedule.cell.invalid = không hợp lệ

journal.cli.schedule.cell.midnight = nửa đêm

journal.cli.schedule.cell.never = chưa bao giờ

journal.cli.schedule.cell.now = bây giờ

journal.cli.schedule.config = cấu hình: { $path }

journal.cli.schedule.empty = chưa cấu hình lịch chạy nào.{ $line_break }{ $line_break }thêm lịch chạy vào: { $path }

journal.cli.schedule.error.cmd.invalid = lịch chạy "{ $name }" có cmd không hợp lệ

journal.cli.schedule.error.config.malformed = cấu hình lịch chạy sai định dạng tại { $path }

journal.cli.schedule.error.config.not.object = cấu hình lịch chạy tại { $path } phải là đối tượng JSON

journal.cli.schedule.error.config.unreadable = cấu hình lịch chạy tại { $path } không đọc được

journal.cli.schedule.error.entry.invalid = lịch chạy "{ $name }" không phải mục hợp lệ

journal.cli.schedule.error.state.malformed = trạng thái lịch chạy tại { $path } sai định dạng

journal.cli.schedule.error.state.not.object = trạng thái lịch chạy tại { $path } phải là đối tượng JSON

journal.cli.schedule.error.state.unreadable = trạng thái lịch chạy tại { $path } không đọc được

journal.cli.schedule.header.cmd = lệnh

journal.cli.schedule.header.every = nhịp

journal.cli.schedule.header.last.run = lần chạy cuối

journal.cli.schedule.header.name = tên

journal.cli.schedule.header.next.due = hạn tiếp theo

journal.cli.schedule.tag.disabled = [đã tắt]

journal.cli.schedule.weekly.friday = thứ sáu { $time }

journal.cli.schedule.weekly.monday = thứ hai { $time }

journal.cli.schedule.weekly.saturday = thứ bảy { $time }

journal.cli.schedule.weekly.sunday = chủ nhật { $time }

journal.cli.schedule.weekly.thursday = thứ năm { $time }

journal.cli.schedule.weekly.tuesday = thứ ba { $time }

journal.cli.schedule.weekly.wednesday = thứ tư { $time }
