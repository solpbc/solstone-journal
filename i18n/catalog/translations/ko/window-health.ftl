journal.setup.doctor.blocked = doctor 차단 항목 실패

journal.setup.doctor.failed.status = doctor 완료, 상태: { $status }

journal.setup.doctor.incomplete = doctor JSONL 스트림이 { $event } 없이 끝남

journal.setup.doctor.silent = doctor가 { $seconds }초 동안 진행 상황을 보고하지 않음

journal.setup.doctor.timeout = doctor가 { $seconds }초 후 시간 초과됨

journal.setup.doctor.unreadable = doctor JSON 구문 분석 실패

journal.setup.mark.error = 내 저널 표식을 불러오지 못했습니다. 다시 시도하세요.

journal.setup.mark.help = 내 저널의 고유한 표식입니다. 페어링하는 휴대전화나 다른 컴퓨터에도 같은 표식이 표시되어 확인할 수 있습니다.

journal.setup.mark.permanence = 계속하면 이 표식이 영원히 내 저널의 표식이 됩니다.

journal.setup.mark.title = 내 저널 표식

journal.setup.mark.try.another = 다른 표식 보기

journal.window.calendar.note.added = 캘린더 일정 추가됨

journal.window.calendar.note.added.titled = 캘린더 일정 추가됨: { $title }

journal.window.calendar.note.attendee.owner = { $name }, 나

journal.window.calendar.note.attendee.pair = { $attendees }; { $attendee }

journal.window.calendar.note.attendee.status = { $name } ({ $status })

journal.window.calendar.note.calendar = 캘린더: { $calendar }

journal.window.calendar.note.calendar.account = 캘린더: { $calendar } ({ $account })

journal.window.calendar.note.changed = 캘린더 일정 변경됨

journal.window.calendar.note.changed.titled = 캘린더 일정 변경됨: { $title }

journal.window.calendar.note.date = { $year }년 { $month } { $day }일 { $weekday }

journal.window.calendar.note.invited = 초대됨: { $attendees }

journal.window.calendar.note.invited.more = { $remaining ->
    *[other] 초대됨: { $attendees } 외 { $remaining }명
}

journal.window.calendar.note.notes = 메모: { $notes }

journal.window.calendar.note.recorded = 저장 시각: { $date }, { $time } ({ $offset })

journal.window.calendar.note.removed = 캘린더 일정 삭제됨

journal.window.calendar.note.removed.titled = 캘린더 일정 삭제됨: { $title }

journal.window.calendar.note.repeats = 반복: { $repeats }

journal.window.calendar.note.when.across.days = 일시: { $start_date }, { $start_time }~{ $end_date }, { $end_time }

journal.window.calendar.note.when.across.days.zoned = 일시: { $start_date }, { $start_time }~{ $end_date }, { $end_time } ({ $zone })

journal.window.calendar.note.when.all.day = 일시: { $date }, 종일

journal.window.calendar.note.when.all.days = 일시: { $start_date }~{ $end_date }, 종일

journal.window.calendar.note.when.same.day = 일시: { $date }, { $start_time }~{ $end_time }

journal.window.calendar.note.when.same.day.zoned = 일시: { $date }, { $start_time }~{ $end_time } ({ $zone })

journal.window.calendar.note.when.time = 일시: { $date }, { $time }

journal.window.calendar.note.when.time.zoned = 일시: { $date }, { $time } ({ $zone })

journal.window.calendar.note.where = 장소: { $location }

journal.window.day.speech.waits = { $count ->
   *[other] 항목 { $count }개에 { $language } 전사를 기다리는 녹음 파일이 있습니다. 녹음 파일이 전사되면 말한 내용이 이날에 추가됩니다.
}

journal.window.export.action.prepare.full = 전체 사본 준비

journal.window.export.action.prepare.light = 처리된 미디어 제외 사본 준비

journal.window.export.breakdown.always.excluded = 처리 로그, 다시 만들 수 있는 검색 색인, 캐시, 잠금 파일, 임시 파일은 제외됩니다.

journal.window.export.breakdown.col.category = 항목

journal.window.export.breakdown.col.size = 크기

journal.window.export.breakdown.col.status = 이 사본 포함 여부

journal.window.export.breakdown.counting = 계산 중…

journal.window.export.breakdown.external.note = 원본을 보관하지 않기로 선택한 소스에는 내 저널이 추출한 내용과 참조가 포함됩니다.

journal.window.export.breakdown.intro = 녹음·녹화 파일은 내 저널에 그 파일의 전사문이나 설명이 있거나, 파일이 비어 있음을 내 저널이 확인한 뒤에만 제외될 수 있습니다.

journal.window.export.breakdown.offloaded.amount = { $size } · { $days }

journal.window.export.breakdown.offloaded.note = 이 저널에 저장되지 않음; 공간 비우기 기록과 백업 설정은 ZIP에 남습니다

journal.window.export.breakdown.offloaded.title = 이미 백업에만 있음

journal.window.export.breakdown.processed.note = { $files }, 가져온 오디오 포함 · 전사문과 설명은 남습니다

journal.window.export.breakdown.processed.title = 처리된 오디오·동영상

journal.window.export.breakdown.rest.note = { $files } · 전사문, 요약, 사진, 내가 보관한 가져오기 원본, 설정 및 자격 증명

journal.window.export.breakdown.rest.title = 그 외 모든 항목

journal.window.export.breakdown.status.backup = 백업에만 있음

journal.window.export.breakdown.status.included = 포함됨

journal.window.export.breakdown.status.none = 없음

journal.window.export.breakdown.status.omitted = 제외됨

journal.window.export.breakdown.status.unreadable = 기록을 읽지 못함

journal.window.export.breakdown.summary = 포함 항목 및 제외 항목

journal.window.export.breakdown.unknown = 알 수 없음

journal.window.export.breakdown.unprocessed.note = { $files } · 아직 처리되지 않았거나 실패했거나 내 저널의 검사에 따라 보관됨

journal.window.export.breakdown.unprocessed.title = 그 밖의 오디오·동영상

journal.window.export.browser.hint = 이 사본을 저장하는 곳에 약 { $size }의 남은 공간이 필요합니다.

journal.window.export.browser.started.body = 파일 저장 위치와 완료 시점은 브라우저나 앱이 처리합니다. 중단되면 거기에서 재개하거나 이 사본이 준비된 동안 사본 다운로드를 다시 선택하세요.

journal.window.export.browser.started.title = 다운로드 시작됨

journal.window.export.busy.other = 다른 기기가 현재 내 저널의 사본을 준비하거나 다운로드하고 있습니다. 끝나면 다시 시도하세요.

journal.window.export.cancelled.body = 미완료 사본이 삭제되었고 { $drive } 공간이 확보되었습니다.

journal.window.export.cancelled.title = 준비 취소됨

journal.window.export.check.again = 다시 확인

journal.window.export.days.count = { $count ->
    *[other] { $count }일
}

journal.window.export.days.formatted = { $quantity ->
    *[other] { $count }일
}

journal.window.export.disambig.backup = 백업: 예약에 따라 정기적으로 만드는 암호화된 사본입니다. 백업 페이지에서 설정하거나 복원하세요.

journal.window.export.disambig.export = 내보내기: 설정과 자격 증명을 포함해 이 저널을 담아 일회성으로 만드는 이동 가능한 ZIP입니다.

journal.window.export.disambig.merge = 합치기: 이 저널의 설정과 연결을 바꾸지 않고 다른 저널의 날짜, 개체, 패싯, 가져오기 항목을 이 저널에 합칩니다. 가져오기 화면에서 시작하세요.

journal.window.export.disambig.summary = 내보내기, 백업, 합치기 중 어떤 작업입니까?

journal.window.export.drive.journal = 내 저널 드라이브

journal.window.export.drive.label.journal = 저널 드라이브

journal.window.export.drive.label.temp = 저널 임시 드라이브

journal.window.export.drive.temp = 내 저널 임시 드라이브

journal.window.export.err.busy.body = 다른 사본을 이미 준비하거나 다운로드하고 있습니다. 끝나면 다시 시도하세요.

journal.window.export.err.busy.title = 다른 사본 작업 진행 중

journal.window.export.err.checksum.action = 다시 저장

journal.window.export.err.checksum.body = 다운로드한 파일이 검증을 통과하지 못해 해당 위치의 기존 파일은 그대로 두었습니다. 다시 저장해 보세요.

journal.window.export.err.checksum.title = 저장된 파일이 내 저널과 일치하지 않습니다

journal.window.export.err.copy.unconfirmed.action = 현재 사본 확인

journal.window.export.err.copy.unconfirmed.body = 준비된 사본이 여전히 같은 사본인지 확인하지 못해 미완료 저장을 지웠고 해당 위치의 기존 파일은 그대로 두었습니다. 다시 저장하기 전에 현재 사본을 확인하세요.

journal.window.export.err.copy.unconfirmed.title = 이 준비된 사본을 확인하지 못했습니다

journal.window.export.err.dest.write.body = 드라이브 연결이 끊겼거나 쓰기를 거부했습니다. 진행 상황을 거기에 저장하지 못했습니다. 드라이브를 다시 연결하거나 다른 위치를 선택하세요.

journal.window.export.err.dest.write.title = 선택한 드라이브에 쓰기를 마치지 못했습니다

journal.window.export.err.download.body = 준비된 ZIP이 없거나 읽을 수 없습니다. 새 사본을 준비하고, 계속 발생하면 도움을 받으세요.

journal.window.export.err.download.title = 이 사본을 다운로드하지 못했습니다

journal.window.export.err.erased.body = 휴지통에서 항목이 영구 삭제되어 앞서 준비된 사본이 삭제되었습니다. 준비되면 새 사본을 만드세요.

journal.window.export.err.erased.title = 휴지통 영구 삭제 후 준비된 사본이 삭제됨

journal.window.export.err.expired.action = 새 사본 준비

journal.window.export.err.expired.body = 이 사본은 24시간 동안 사용되지 않아 공간 확보를 위해 삭제되었습니다. 준비되면 새 사본을 만드세요.

journal.window.export.err.expired.title = 준비된 사본 만료됨

journal.window.export.err.generic.body = 준비가 중단되어 미완료 ZIP은 보관하지 않았습니다. 다시 시도하고, 계속 중단되면 도움을 받으세요.

journal.window.export.err.generic.title = 이 사본을 준비하지 못했습니다

journal.window.export.err.no.space.action = 처리된 미디어 제외 선택

journal.window.export.err.no.space.macos = 미완료 사본이 삭제되었고 공간이 확보되었습니다. 처리된 미디어 제외 사본을 시도하거나, mac의 저널 앱 관리자 터미널에서 외장 드라이브로 직접 내보내세요.

journal.window.export.err.no.space.macos.light = 미완료 사본이 삭제되었고 공간이 확보되었습니다. { $drive } 공간을 확보하거나 mac의 저널 앱 관리자 터미널에서 외장 드라이브로 직접 내보내세요.

journal.window.export.err.no.space.other = 미완료 사본이 삭제되었고 공간이 확보되었습니다. 처리된 미디어 제외 사본을 시도하거나, 내 저널이 있는 컴퓨터의 터미널에서 외장 드라이브로 직접 내보내세요.

journal.window.export.err.no.space.other.light = 미완료 사본이 삭제되었고 공간이 확보되었습니다. { $drive } 공간을 확보하거나 내 저널이 있는 컴퓨터의 터미널에서 외장 드라이브로 직접 내보내세요.

journal.window.export.err.no.space.title = { $drive } 공간 부족

journal.window.export.err.revoked.body = 내 저널이 이 기기를 더 이상 허용하지 않아 전송이 중지되었고 준비된 사본이 삭제되었습니다. 이 기기를 다시 페어링한 뒤 새 사본을 준비하세요.

journal.window.export.err.revoked.title = 이 기기가 내 저널에 연결할 수 없습니다

journal.window.export.err.source.changed.action = 다시 준비

journal.window.export.err.source.changed.body = ZIP으로 묶는 작업이 끝나기 전에 내 저널의 내용이 변경되어 미완료 ZIP은 보관하지 않았습니다. 다시 준비해 보세요.

journal.window.export.err.source.changed.title = ZIP으로 묶는 동안 내 저널이 변경되었습니다

journal.window.export.files.count = { $count ->
    *[other] 파일 { $count }개
}

journal.window.export.files.formatted = { $quantity ->
    *[other] 파일 { $count }개
}

journal.window.export.measuring.initial = 내 저널 크기를 계산 중입니다. 저널이 크면 시간이 걸릴 수 있습니다.

journal.window.export.mode.full.label = 전체 사본

journal.window.export.mode.full.restore = 이 사본을 복원하면 이 저널의 녹음·녹화 파일 재생과 재처리를 포함해 현재 상태로 내 저널을 되돌립니다.

journal.window.export.mode.full.summary = 현재 이 저널에 있는 모든 내용: 날짜, 요약, 개체, 패싯, 전사문, 원본 오디오·동영상, 사진, 가져오기 항목, 설정 및 자격 증명.

journal.window.export.mode.group.label = 사본 모드

journal.window.export.mode.light.label = 처리된 미디어 제외

journal.window.export.mode.light.restore = 백업에도 해당 파일이 없으면 제외된 오디오·동영상은 재생하거나 다시 처리할 수 없습니다.

journal.window.export.mode.light.summary = 내 저널이 이미 처리한 오디오·동영상을 제외합니다. 설정 및 자격 증명을 포함해 나머지는 모두 남습니다.

journal.window.export.mode.needs.space = 공간 부족

journal.window.export.mode.savings = 처리된 오디오·동영상 { $size } 제외

journal.window.export.move.step1 = 이 사본을 저장하거나 다운로드하고 완료되었는지 확인하세요(최신 solstone 앱은 사본 저장을 사용할 때 검증하며, 그렇지 않으면 SHA-256 체크섬을 확인하세요).

journal.window.export.move.step2 = 새 저널을 시작하기 전에 이전 저널을 중지하세요. 두 저널을 동시에 실행하지 마세요.

journal.window.export.move.step3 = 새 컴퓨터에서 ZIP 압축을 풀고 저널 설정 시 해당 폴더를 선택한 뒤, 최근 며칠과 네트워크 및 백업 상태를 확인하세요.

journal.window.export.move.step4 = 새 저널이 정상적으로 실행되면 임시 ZIP을 삭제하고 이전 사본 사용을 종료하세요.

journal.window.export.move.summary = 내 저널을 새 컴퓨터로 옮기려면

journal.window.export.offload.degraded.body = 일부 이전 녹음·녹화 파일은 백업에만 있고 이 ZIP에는 없을 수 있습니다. 이 저널 사용을 종료하기 전에 백업을 보관하고 도움을 받으세요.

journal.window.export.offload.degraded.title = 미디어 공간 비우기로 옮긴 항목의 전체 기록을 읽지 못했습니다

journal.window.export.offload.healthy.body = 공간을 비운 녹음·녹화 파일 { $size } 분량은 이 저널에 없으며 이 ZIP에 포함되지 않습니다. 백업 설정과 공간 비우기 기록은 포함되므로 백업과 복구 키가 있으면 복원한 저널에서 해당 날짜를 다시 가져올 수 있습니다.

journal.window.export.offload.healthy.link = 먼저 백업에서 날짜 복원

journal.window.export.offload.healthy.title = 백업에 이전 녹음·녹화 파일({ $days })의 유일한 사본이 있습니다

journal.window.export.offload.paused.body = 공간을 비운 녹음·녹화 파일 { $size } 분량은 이 저널에 없으며 이 ZIP에 포함되지 않습니다. 지금 백업이 일시 중지되어 있으므로 이 저널 사용을 종료하기 전에 백업을 재개하거나 확인하세요.

journal.window.export.offload.paused.title = 일시 중지된 백업에 이전 녹음·녹화 파일({ $days })의 유일한 사본이 있습니다

journal.window.export.offload.unconfirmed.body = 공간을 비운 녹음·녹화 파일 { $size } 분량은 이 저널에 없으며 이 ZIP에 포함되지 않습니다. 내 저널이 백업에서 해당 파일을 복원할 수 있는지 확인하지 못했습니다. 이 저널 사용을 종료하기 전에 백업을 열어 복원을 시도하세요.

journal.window.export.offload.unconfirmed.title = 이전 녹음·녹화 파일({ $days })의 복원 가능 여부를 확인하지 못했습니다

journal.window.export.offload.unreachable.body = 공간을 비운 녹음·녹화 파일 { $size } 분량은 이 저널에 없으며 이 ZIP에 포함되지 않습니다. 지금 백업에 연결할 수 없으므로 이 저널 사용을 종료하기 전에 백업을 확인하세요.

journal.window.export.offload.unreachable.title = 연결할 수 없는 백업에 이전 녹음·녹화 파일({ $days })의 유일한 사본이 있습니다

journal.window.export.open.backup = 백업 열기

journal.window.export.preparing.background = 내 저널이 백그라운드에서 준비합니다. 이 창을 닫거나 이 페이지를 떠났다가 준비되면 돌아와도 됩니다.

journal.window.export.preparing.cancel = 준비 취소

journal.window.export.preparing.cancelling = 취소하고 공간 비우는 중…

journal.window.export.preparing.full = 전체 사본 준비 중

journal.window.export.preparing.light = 처리된 미디어 제외 사본 준비 중

journal.window.export.preparing.progress = ZIP으로 묶는 중: { $total } 중 { $done } · { $files_total } 중 { $files_done }

journal.window.export.preparing.scanning = ZIP으로 묶기 전에 내 저널 확인 중…

journal.window.export.preparing.verifying = 준비된 사본 확인 중…

journal.window.export.ready.changed.body = 이 사본을 그대로 다운로드하거나, 버리고 새 사본을 준비할 수 있습니다.

journal.window.export.ready.changed.title = 이 사본을 준비한 뒤 내 저널이 변경되었습니다

journal.window.export.ready.checksum.copied = 복사됨

journal.window.export.ready.checksum.copy = 체크섬 복사

journal.window.export.ready.contents.full = 포함 항목: { $days }, { $files }, 이 저널의 원본 오디오·동영상, 사진, 보관된 가져오기 항목, 설정 및 자격 증명.

journal.window.export.ready.contents.light = 포함 항목: { $days }, { $files }, 전사문, 요약, 사진, 보관된 가져오기 항목, 처리되지 않은 미디어, 설정 및 자격 증명. 제외 항목: 처리된 오디오·동영상 { $omitted_size }({ $omitted_files }).

journal.window.export.ready.contents.summary = 이 사본에 든 내용 확인

journal.window.export.ready.credentials = 이 사본에는 설정과 자격 증명이 포함됩니다. 저장한 파일을 개인 키처럼 다루고, 저장한 뒤에는 준비된 사본을 버리세요. 사용하지 않은 사본은 24시간 동안 활동이 없으면 자동으로 삭제됩니다.

journal.window.export.ready.discard = 사본 버리기

journal.window.export.ready.discard.active = 현재 다운로드가 진행 중입니다. 버리기 전에 먼저 전송을 중지하거나 끝날 때까지 기다리세요.

journal.window.export.ready.discard.keep = 유지

journal.window.export.ready.discard.prompt = 이 준비된 사본을 버리고 { $drive }에서 { $size } 공간을 확보하시겠습니까?

journal.window.export.ready.discarded.body = { $drive }에서 { $size } 공간이 확보되었습니다.

journal.window.export.ready.discarded.title = 준비된 사본을 버렸습니다

journal.window.export.ready.download = 사본 다운로드

journal.window.export.ready.meta = { $mode } · { $size } · 준비 시각: { $when }

journal.window.export.ready.meta.dated = { $mode } · { $size } · 준비 시각: { $day } { $time }

journal.window.export.ready.save = 사본 저장…

journal.window.export.ready.title = 사본 준비됨

journal.window.export.sized.counting.again = { $measured_at } 계산됨 · { $days } · { $files }. 지금 다시 계산 중입니다.

journal.window.export.sized.on.date = { $measured_at } 계산됨 · { $days } · { $files }

journal.window.export.space.both.macos = { $drive }의 남은 공간은 { $free }입니다. 더 작은 사본을 준비하는 데도 약 { $light } 공간이 필요합니다. { $drive }의 공간을 확보하거나 mac의 저널 앱 관리자 터미널에서 외장 드라이브로 직접 내보내세요.

journal.window.export.space.both.other = { $drive }의 남은 공간은 { $free }입니다. 더 작은 사본을 준비하는 데도 약 { $light } 공간이 필요합니다. { $drive }의 공간을 확보하거나 내 저널이 있는 컴퓨터의 터미널에서 외장 드라이브로 직접 내보내세요.

journal.window.export.space.both.title = { $drive }에 남은 공간이 부족합니다

journal.window.export.space.choose.another = 다른 위치 선택

journal.window.export.space.cli.macos = 내 저널을 실행하는 mac의 저널 앱 journal 메뉴에서 관리자 터미널 열기를 선택하고 실행하세요(내 저널이 있는 컴퓨터에 두 번째 사본을 준비하지 않고 외장 드라이브에 바로 씁니다):

journal.window.export.space.cli.other = 내 저널을 실행하는 컴퓨터의 터미널에서 실행하세요(내 저널이 있는 컴퓨터에 두 번째 사본을 준비하지 않고 외장 드라이브에 바로 씁니다):

journal.window.export.space.cli.summary = 외장 드라이브로 직접 내보내기

journal.window.export.space.device.desktop.body = 이 사본 크기: { $needed }, 해당 드라이브의 남은 공간: { $free }. 다른 드라이브를 선택하거나 처리된 미디어 제외 사본({ $light })을 준비하세요.

journal.window.export.space.device.desktop.body.light = 이 사본 크기: { $needed }, 해당 드라이브의 남은 공간: { $free }. 남은 공간이 더 많은 드라이브를 선택하세요.

journal.window.export.space.device.desktop.title = 선택한 드라이브에 남은 공간이 부족합니다

journal.window.export.space.device.mobile.body = 이 사본 크기: { $needed }, 이 기기의 남은 공간: { $free }. 처리된 미디어 제외 사본({ $light })을 선택하거나, 외장 드라이브에 저장하거나, 컴퓨터에서 다운로드하세요.

journal.window.export.space.device.mobile.body.light = 이 사본 크기: { $needed }, 이 기기의 남은 공간: { $free }. 공간을 확보하거나, 외장 드라이브에 저장하거나, 컴퓨터에서 다운로드하세요.

journal.window.export.space.device.mobile.title = 이 기기에 남은 공간이 부족합니다

journal.window.export.space.ok = { $drive }: 남은 공간 { $free } · 이 사본을 준비하는 데 약 { $needed } 필요

journal.window.export.space.switch.light = 처리된 미디어 제외로 전환

journal.window.export.space.tight.macos = { $drive }에서 전체 사본을 준비하려면 약 { $needed } 공간이 필요하며 남은 공간은 { $free }입니다. 여기에서 처리된 미디어 제외 사본({ $light })을 준비하거나 mac의 저널 앱 관리자 터미널에서 외장 드라이브로 직접 전체 사본을 쓸 수 있습니다.

journal.window.export.space.tight.other = { $drive }에서 전체 사본을 준비하려면 약 { $needed } 공간이 필요하며 남은 공간은 { $free }입니다. 여기에서 처리된 미디어 제외 사본({ $light })을 준비하거나 내 저널이 있는 컴퓨터의 터미널에서 외장 드라이브로 직접 전체 사본을 쓸 수 있습니다.

journal.window.export.space.tight.title = { $drive }에 전체 사본용 남은 공간이 부족합니다

journal.window.export.subtitle = 다른 컴퓨터로 옮기거나 보관할 수 있도록 내 저널을 이동 가능한 ZIP으로 준비합니다.

journal.window.export.title = 내보내기

journal.window.export.transfer.awake = 저장하는 동안 이 컴퓨터가 잠자지 않도록 유지합니다.

journal.window.export.transfer.cancel = 저장 취소

journal.window.export.transfer.cleanup.body = 저장된 사본이 검증되었습니다. 준비된 사본을 삭제하면 디스크 공간이 확보되고 자격 증명의 추가 사본이 삭제됩니다.

journal.window.export.transfer.cleanup.discard = 준비된 사본 버리기

journal.window.export.transfer.cleanup.keep = 24시간 동안 유지

journal.window.export.transfer.cleanup.title = 지금 { $drive }의 { $size } 공간을 확보하시겠습니까?

journal.window.export.transfer.destination = 저장 위치: { $dest }

journal.window.export.transfer.handed.body = 파일 앱에서 저장이 끝났는지 확인한 뒤, 준비된 사본은 여기에서 버려 공간을 확보하세요.

journal.window.export.transfer.handed.provider.body = 해당 위치에서 저장이 끝났는지 확인한 뒤, 준비된 사본은 여기에서 버려 공간을 확보하세요.

journal.window.export.transfer.handed.provider.title = 선택한 위치에 사본 전달됨

journal.window.export.transfer.handed.title = 사본을 파일 앱에 전달함

journal.window.export.transfer.mobile.keep.open = 대용량 전송 중에는 solstone 앱을 열어 두거나, 일시 중지했다가 나중에 재개하세요.

journal.window.export.transfer.pause = 일시 중지

journal.window.export.transfer.paused.body = { $total } 중 { $done } 저장됨. 진행 상황은 이 기기에 보관되며 중단된 곳부터 이어서 진행됩니다.

journal.window.export.transfer.paused.disconnected = 내 저널 연결이 끊어졌습니다. 다시 연결되면 "전송 재개"를 선택하세요.

journal.window.export.transfer.paused.relay = 릴레이로 전환되었습니다. 로컬 네트워크 밖에서는 대용량 전송에 시간이 더 걸립니다.

journal.window.export.transfer.paused.title = 전송 일시 중지됨

journal.window.export.transfer.progress.lan = { $total } 중 { $done } · { $rate } · 로컬 네트워크를 통해

journal.window.export.transfer.progress.plain = { $total } 중 { $done }

journal.window.export.transfer.progress.relay = { $total } 중 { $done } · { $rate } · 릴레이를 통해

journal.window.export.transfer.resume = 전송 재개

journal.window.export.transfer.reveal.explorer = 파일 탐색기에서 보기

journal.window.export.transfer.reveal.files = 파일 앱에서 보기

journal.window.export.transfer.reveal.finder = Finder에서 보기

journal.window.export.transfer.rolling = 전송이 진행되는 동안 이 사본은 준비된 상태로 유지됩니다.

journal.window.export.transfer.saved.body = { $size } 저장 및 내 저널 체크섬 검증 완료.

journal.window.export.transfer.saved.title = 사본 저장 및 검증 완료

journal.window.export.transfer.saving.computer = 이 컴퓨터에 저장 중

journal.window.export.transfer.saving.device = 이 기기에 저장 중

journal.window.export.transfer.saving.mac = 이 mac에 저장 중

journal.window.export.transfer.verifying = 저장된 파일 확인 중…

journal.window.health.accessible.label.active = 활성

journal.window.health.accessible.label.none = 없음

journal.window.health.accessible.label.services.all.running = 서비스: 모두 실행 중

journal.window.health.accessible.label.services.need.attention = 서비스: 확인 필요

journal.window.health.accessible.label.services.status.unavailable = 서비스: 상태 사용 불가

journal.window.health.accessible.label.services.warning = 서비스: 경고

journal.window.health.accessible.label.stale = 오래됨

journal.window.health.accessible.label.stale.not.responding = 오래됨, 응답 없음

journal.window.health.accessible.name.health.loading = 시스템 상태: 불러오는 중

journal.window.health.accessible.name.health.summary.metrics = 시스템 상태 요약 지표

journal.window.health.accessible.name.queues.loading = 대기열: 불러오는 중

journal.window.health.accessible.name.schedules.loading = 예약: 불러오는 중

journal.window.health.accessible.name.services.loading = 서비스: 불러오는 중

journal.window.health.accessible.name.set.aside.work.pages = 따로 둔 작업 페이지

journal.window.health.accessible.name.status.loading = 상태: 불러오는 중

journal.window.health.accessible.name.status.summary.metrics = 상태 요약 지표

journal.window.health.accessible.name.tasks.loading = 작업: 불러오는 중

journal.window.health.accessible.name.thinking.loading = 생각: 불러오는 중

journal.window.health.action.a.required.field.is.missing = 필수 입력란이 비어 있습니다.

journal.window.health.action.import.retry.from.stage.stage.will.be.available.in = 가져오기를{ $slot1 }{ $stage } 단계부터{ $slot2 }재시도하는 기능은 추후 업데이트에서 사용할 수 있습니다

journal.window.health.action.import.retry.will.be.available.in.a.future.update = 가져오기 재시도는 추후 업데이트에서 사용할 수 있습니다

journal.window.health.action.missing.day = { $slot1 } 없음

journal.window.health.action.missing.import.id = { $slot1 } 없음

journal.window.health.action.missing.unit = { $slot1 } 없음

journal.window.health.action.no.model.is.chosen.yet.choose.one.in.thinking = 아직 선택한 모델이 없습니다. 생각 페이지에서 하나를 선택한 뒤 다시 시도하세요.

journal.window.health.action.one.of.those.values.couldn.t.be.used = 그 값 중 하나를 사용하지 못했습니다.

journal.window.health.action.pause.backfill.save.failed = 지금은 그 설정을 저장하지 못했습니다.

journal.window.health.action.reprocess.failed.cause = 재처리 실패:{ $slot1 }{ $cause }

journal.window.health.action.retry.identity.invalid = 잘못된 재시도 식별자

journal.window.health.action.retry.record.unrecognized = 인식할 수 없는 재시도 항목

journal.window.health.action.saved.request.could.not.be.read = 저장된 요청을 읽지 못했습니다

journal.window.health.action.that.day.couldn.t.be.used = 그 날짜를 사용하지 못했습니다.

journal.window.health.action.that.work.has.changed.since.this.list.was.checked = 이 목록을 확인한 뒤 해당 작업이 변경되었습니다. 상태를 새로 고치는 중입니다.

journal.window.health.action.that.work.is.no.longer.set.aside = 해당 작업은 더 이상 따로 둔 작업이 아닙니다

journal.window.health.action.the.background.service.could.not.be.reached.the.safety = 백그라운드 서비스에 연결하지 못했습니다. 안전을 위한 보류가 아직 유지되고 있습니다.

journal.window.health.action.the.retry.could.not.be.checked = 재시도를 확인하지 못했습니다.

journal.window.health.action.the.safety.hold.is.still.in.place.checking.the = 안전을 위한 보류가 아직 유지되고 있습니다. 저널 상태를 다시 확인하고 있습니다.

journal.window.health.action.the.source.still.cannot.be.read.as.usable.media = 원본 소스를 아직 사용 가능한 미디어로 읽을 수 없습니다. 교체한 뒤 다시 시도하세요

journal.window.health.action.this.work.is.still.held.after.checking.its.source = 원본을 확인한 뒤에도 이 작업은 아직 보류 중입니다

journal.window.health.action.unknown.reprocess.flavor = 알 수 없는 재처리 유형

journal.window.health.action.you.can.only.reprocess.past.days.today.and.future = 지난 날짜만 다시 처리할 수 있습니다. 오늘과 이후 날짜는 아직 준비되지 않았습니다.

journal.window.health.action.your.request.is.saved.it.will.run.when.your = 요청이 저장되었습니다. 내 저널의 백그라운드 서비스가 시작되면 실행됩니다.

journal.window.health.action.your.retry.request.is.saved.the.journal.will.check = 재시도 요청이 저장되었습니다. 저널이 다시 시도하기 전에 이 작업을 확인합니다.

journal.window.health.agent.errors.many = 오늘 오류

journal.window.health.agent.errors.one = 오늘 오류

journal.window.health.backlog.action.process.now = 이 날짜 먼저 처리

journal.window.health.backlog.action.redo.scratch = 정리 글 다시 작성

journal.window.health.backlog.bucket.description = 어떤 날은 자동으로 다시 시도하고, 어떤 날은 도움이 필요합니다. 날마다 현재 상태가 표시됩니다.

journal.window.health.backlog.bucket.heading = 확인이 필요한 날짜

journal.window.health.backlog.catching.up.day = { $day }: 아직 밀린 작업 처리 중 →

journal.window.health.backlog.confirm.redo.scratch = 이날 전체를 처음부터 다시 처리하시겠습니까? 이미 끝난 부분도 다시 처리하므로 시간이 더 걸립니다.

journal.window.health.backlog.day.badge = 멈춤

journal.window.health.backlog.media.error = 지금은 대기 중인 미디어를 확인하지 못했습니다.

journal.window.health.backlog.media.segments = { $quantity ->
    *[other] 미디어 처리를 기다리는 구간 { $count }개
}

journal.window.health.backlog.queued.feedback = 요청 저장됨; 오늘 작업이 먼저 처리됩니다

journal.window.health.backlog.scope = 최근 날짜

journal.window.health.backlog.search.edges.failed = 검색용 연관성 업데이트를 여러 번 시도했지만 끝내지 못했습니다.

journal.window.health.backlog.search.prune.guarded = { $quantity ->
    *[other] 색인된 날짜 { $indexed }일 중 { $gone }일이 현재 내 저널에 없지만, 검색에는 해당 항목이 아직 남아 있습니다.
}

journal.window.health.backlog.search.prune.guarded.generic = 현재 내 저널에 없는 날짜의 항목이 검색에는 아직 남아 있습니다.

journal.window.health.backlog.search.review.integrity = 저널 무결성에서 검토

journal.window.health.backlog.verdict.scoped = { $scope }: { $verdict }

journal.window.health.backlog.verdict.with.waiting.link = { $verdict } { $waiting_link_start }대기 중인 작업 보기 →{ $waiting_link_end }

journal.window.health.brain.brain.record.unavailable = 두뇌 항목을 사용할 수 없음

journal.window.health.brain.check.again = 다시 확인

journal.window.health.brain.thinking.status.unavailable = 생각 상태를 확인할 수 없음

journal.window.health.brain.unknown = 알 수 없음

journal.window.health.button.label.allow.older.work = 이전 작업 허용

journal.window.health.button.label.back.to.dashboard = ← 대시보드로 돌아가기

journal.window.health.button.label.check.again = 다시 확인

journal.window.health.button.label.clear = 지우기

journal.window.health.button.label.export = 내보내기

journal.window.health.button.label.follow = 따라가기

journal.window.health.button.label.next = 다음

journal.window.health.button.label.previous = 이전

journal.window.health.button.label.try.again = 다시 시도

journal.window.health.capture.audio.quiet = 조용함

journal.window.health.capture.audio.sounds = { $quantity ->
    *[other] 소리 { $count }개 감지됨
}

journal.window.health.capture.audio.sounds.saving = { $quantity ->
    *[other] 소리 { $count }개 감지됨 · 저장 중
}

journal.window.health.capture.screen.displays = { $quantity ->
    *[other] 디스플레이 { $count }개 받는 중, 약 { $minute_quantity ->
        *[other] { $minutes }분
    }
}

journal.window.health.capture.terminal.snapshots = { $quantity ->
    *[other] 스냅샷 { $count }개 추가 중, 약 { $minute_quantity ->
        *[other] { $minutes }분
    }
}

journal.window.health.device.activity.last.added = 마지막 추가: { $age }

journal.window.health.device.activity.last.reported = 마지막 보고: { $age }

journal.window.health.device.activity.paired = 페어링: { $age }

journal.window.health.device.capture.idle = { $seconds_quantity ->
    *[other] 활동 없음: { $seconds }초
}

journal.window.health.device.capture.offline.adding = { $device } 기기에서 내 저널에 추가하고 있습니다.

journal.window.health.device.capture.offline.last.added = { $device } 기기가 내 저널에 마지막으로 추가한 시점: { $age }.

journal.window.health.device.delivery.last.known = 마지막 확인 상태: { $status }

journal.window.health.device.delivery.unavailable = 전달 상태를 확인하지 못했습니다.

journal.window.health.device.delivery.unavailable.checked = 전달 상태를 확인하지 못했습니다. 마지막 성공 확인: { $checked_at }.

journal.window.health.device.delivery.unavailable.checked.rows = 전달 상태를 확인하지 못했습니다. 마지막 성공 확인: { $checked_at }. 아래 행은 그 마지막 확인 결과입니다.

journal.window.health.device.delivery.unavailable.rows = 전달 상태를 확인하지 못했습니다. 아래 행은 그 마지막 확인 결과입니다.

journal.window.health.device.processing.queued = { $queue_quantity ->
    *[other] 대기열에 있음: { $queued }
}

journal.window.health.device.processing.running.and.queued = { $running_quantity ->
    *[other] 실행 중 ({ $running }, 대기열 +{ $queue_quantity ->
        *[other] { $queued }
    })
}

journal.window.health.device.processing.running.count = { $running_quantity ->
    *[other] 실행 중 ({ $running })
}

journal.window.health.device.processing.running.with.queue = { $queue_quantity ->
    *[other] 실행 중 (대기열 +{ $queued })
}

journal.window.health.device.source.technical.details = 기술 세부 정보: { $source }

journal.window.health.device.upload.count = { $quantity ->
    *[other] 거부된 업로드 { $count }건
}

journal.window.health.device.upload.count.since = { $quantity ->
    *[other] { $day }부터 거부된 업로드 { $count }건
}

journal.window.health.device.upload.count.source = { $quantity ->
    *[other] { $source }: 거부된 업로드 { $count }건
}

journal.window.health.device.upload.count.source.since = { $quantity ->
    *[other] { $source }: { $day }부터 거부된 업로드 { $count }건
}

journal.window.health.device.upload.reason.code = 사유 코드: { $code }

journal.window.health.device.upload.unknown = 업로드가 거부됨

journal.window.health.device.upload.unknown.since = { $day }부터 업로드가 거부됨

journal.window.health.device.upload.unknown.source = { $source }: 업로드가 거부됨

journal.window.health.device.upload.unknown.source.since = { $source }: { $day }부터 업로드가 거부됨

journal.window.health.devices.recently.quiet = 최근 추가된 항목 없음

journal.window.health.disclosure.label.inspection.details = 점검 세부 정보

journal.window.health.disclosure.label.review.items.on.hold = 따로 둔 항목 검토

journal.window.health.errors.advice.import = 가져오기에 실패했습니다. 원본 파일을 확인하고 다시 시도하거나 { $log_link_start }파일 가져오기 도구 로그{ $log_link_end }를 확인하세요.

journal.window.health.errors.advice.import.stage = { $stage } 단계에서 가져오기에 실패했습니다. 원본 파일을 확인하고 다시 시도하거나 { $log_link_start }파일 가져오기 도구 로그{ $log_link_end }를 확인하세요.

journal.window.health.errors.advice.service = 서비스 오류가 감지되었습니다. 자세한 내용은 { $log_link_start }시스템 관리자 로그 보기{ $log_link_end }에서 확인하세요.

journal.window.health.errors.advice.thinking = 생각 오류는 보통 다음 실행에서 해결됩니다. 자세한 내용은 { $log_link_start }모델 런타임 로그 보기{ $log_link_end }에서 확인하세요.

journal.window.health.errors.filter.day = { $day } 오류 표시 중

journal.window.health.errors.filter.day.talent = { $day } { $talent } 처리 모듈 오류 표시 중

journal.window.health.errors.filter.today = 오늘 오류 표시 중

journal.window.health.errors.filter.today.talent = 오늘 { $talent } 처리 모듈 오류 표시 중

journal.window.health.glance.catching.up = { $quantity ->
    *[other] 백그라운드에서 밀린 작업 { $count }건을 처리하고 있습니다. 마지막 업데이트: { $age }.
}

journal.window.health.glance.checkin.stale = { $run } 저널 실행에서 내 저널로 오는 연락이 끊겼습니다.

journal.window.health.glance.checkins.stale = { $quantity ->
    *[other] 저널 실행 { $count }건에서 내 저널로 오는 연락이 끊겼습니다: { $runs }.
}

journal.window.health.glance.device.failing = 내 저널이 { $device } 기기에서 온 업로드를 받지 못했습니다.

journal.window.health.glance.device.security = { $device } 기기의 solstone 앱에 보안 업데이트가 필요합니다.

journal.window.health.glance.device.silent = { $device } 기기가 { $age } 동안 내 저널에 추가하지 않았습니다.

journal.window.health.glance.device.silent.no.age = { $device } 기기가 최근에 내 저널에 추가하지 않았습니다.

journal.window.health.glance.devices.count.many = { $quantity ->
    *[other] 기기 { $count }대가 내 저널에 추가하고 있습니다.
}

journal.window.health.glance.devices.empty.no.devices.are.paired.yet = 아직 페어링된 기기가 없습니다.

journal.window.health.glance.devices.failing = { $quantity ->
    *[other] 내 저널이 기기 { $count }대에서 온 업로드를 받지 못했습니다: { $devices }.
}

journal.window.health.glance.devices.inspect = 기기 살펴보기

journal.window.health.glance.devices.manage.manage.in.network = 네트워크에서 관리 →

journal.window.health.glance.devices.not.adding.recently = 확인 필요

journal.window.health.glance.devices.pair.pair.a.device = 기기 페어링 →

journal.window.health.glance.devices.security = { $quantity ->
    *[other] 기기 { $count }대의 solstone 앱에 보안 업데이트가 필요합니다: { $devices }.
}

journal.window.health.glance.devices.see.see.your.devices.in.network = 네트워크에서 내 기기 보기 →

journal.window.health.glance.devices.silent = { $quantity ->
    *[other] 기기 { $count }대가 최근에 내 저널에 추가하지 않았습니다: { $devices }.
}

journal.window.health.glance.glance.checking.checking.where.your.journal.stands = 내 저널의 상태를 확인하는 중…

journal.window.health.glance.glance.client.one.of.your.devices.hasn.t = 내 기기 중 한 대가 최근에 내 저널에 연결되지 않았습니다.

journal.window.health.glance.glance.devices.delivery.from.some.of.your.devices = 일부 기기의 전달 여부를 지금은 알 수 없습니다.

journal.window.health.glance.glance.devices.your.devices.delivery.status.is.unavailable = 내 기기의 전달 상태를 지금은 확인할 수 없습니다.

journal.window.health.glance.glance.services.the.journal.s.services.couldn.t = 저널의 서비스에 연결하지 못했습니다. 내 저널이 실행 중인지 확인하세요.

journal.window.health.glance.glance.work.queued.work.status.is.unavailable.right = 대기 중인 작업 상태를 지금은 확인할 수 없습니다.

journal.window.health.glance.glance.work.some.queued.work.is.on.hold = 대기 중인 작업 일부가 안전 확인을 위해 보류 중입니다.

journal.window.health.glance.integrity.action = 무결성 검토

journal.window.health.glance.integrity.attention = { $quantity ->
    *[other] 확인이 필요한 저널 무결성 문제 { $count }건.
}

journal.window.health.glance.integrity.incomplete = 최근 저널 무결성 검사가 끝나지 않았습니다.

journal.window.health.glance.integrity.unavailable = 최근 저널 무결성 검사를 읽지 못했습니다.

journal.window.health.glance.observe.local.your.journal.s.computer.isn.t = 내 저널이 있는 컴퓨터가 아직 보고하지 않고 있습니다.

journal.window.health.glance.observe.unknown.can.t.identify.your.journal.s = 아직 내 저널이 있는 컴퓨터를 확인할 수 없습니다.

journal.window.health.glance.service.attention = 서비스 1개 확인 필요: { $services }.

journal.window.health.glance.services.attention = { $quantity ->
    *[other] 서비스 { $count }개 확인 필요: { $services }.
}

journal.window.health.glance.work.retry = { $quantity ->
    *[other] 따로 둔 항목 { $count }개를 다시 시도할 수 있습니다.
}

journal.window.health.heading.checking.device.activity = 기기 활동 확인 중…

journal.window.health.heading.device.activity.is.unavailable.right.now = 지금은 기기 활동을 사용할 수 없습니다.

journal.window.health.heading.health.state.couldn.t.be.loaded = 시스템 상태 정보를 불러오지 못했습니다

journal.window.health.heading.no.device.is.reporting.live.activity = 실시간 활동을 보고하는 기기가 없습니다.

journal.window.health.heading.no.devices.are.linked.to.your = 아직 내 저널에 연결된 기기가 없습니다.

journal.window.health.heading.status.state.couldn.t.be.loaded = 상태를 불러오지 못했습니다

journal.window.health.history.caught.up.since = 이전 내역: { $day }부터 밀린 항목 없음

journal.window.health.history.cost.consent = 이전 구간 { $recordings }개, 일일 결과물 { $day_outputs }개, 활동 { $activities }개를 마무리하면 선택한 모델을 사용하므로 제공업체 요금이 추가될 수 있습니다. 오늘 작업이 먼저 처리됩니다.

journal.window.health.history.left.excluded = 이 개수에는 가져오기 항목, 따로 둔 항목, 지난 7일이 포함되지 않습니다.

journal.window.health.history.left.outputs = { $quantity ->
    *[other] 일일 결과물 { $count }개 남음
}

journal.window.health.history.left.segments = { $quantity ->
    *[other] 구간 { $count }개 남음
}

journal.window.health.history.rate.hourly = 시간당 약 { $rate }

journal.window.health.history.summary.current = { $through_day }까지의 날짜: { $metrics }.

journal.window.health.history.summary.stale = 마지막 확인 기준 { $through_day }까지의 날짜: { $metrics }.

journal.window.health.importer.open.import = 가져오기 열기

journal.window.health.integrity.action.check.from.start = 처음부터 검사

journal.window.health.integrity.action.check.now = 지금 확인

journal.window.health.integrity.action.checking = 검사 중…

journal.window.health.integrity.action.failed = 지금은 해당 작업을 끝내지 못했습니다. 다시 시도하세요.

journal.window.health.integrity.action.finish.check = 검사 마무리

journal.window.health.integrity.action.run.check.now = 지금 검사 실행

journal.window.health.integrity.action.verify.originals = 원본 파일 검증

journal.window.health.integrity.action.verifying.originals = 원본 파일 검증 중…

journal.window.health.integrity.action.working = 작업 중…

journal.window.health.integrity.badge.incomplete = 미완료

journal.window.health.integrity.badge.maintenance = 유지 관리

journal.window.health.integrity.badge.needs.attention = 확인 필요

journal.window.health.integrity.badge.not.checked = 아직 검사하지 않음

journal.window.health.integrity.badge.ok = 정상

journal.window.health.integrity.badge.unavailable = 사용할 수 없음

journal.window.health.integrity.check.failed = 지금은 무결성 검사를 실행하지 못했습니다. 다시 시도하세요.

journal.window.health.integrity.coverage.body = 설정, 더 이상 쓰지 않는 개체·패싯 항목, 패싯 정의, 저장된 전사문·로그 파일의 각 줄, 검색 색인 상태, 따로 둔 수신 파일, 디스크 공간, 그리고 예상되는 원본 파일이 있고 비어 있지 않은지를 검사합니다. 디스크의 저장된 체크섬을 확인하려면 "원본 파일 검증"을 실행하세요.

journal.window.health.integrity.coverage.trigger = 이 검사의 범위

journal.window.health.integrity.details.trigger = 세부 정보

journal.window.health.integrity.facets.activities = { $quantity ->
    *[other] 활동 { $count }개
}

journal.window.health.integrity.facets.body = 패싯을 추가하면 화면에 다시 나타납니다. 휴지통으로 옮기면 안에 저장된 모든 내용도 함께 옮겨지며, 영구 삭제일 전까지 휴지통에서 복원할 수 있습니다.

journal.window.health.integrity.facets.files = { $quantity ->
    *[other] 파일 { $count }개
}

journal.window.health.integrity.facets.fold = { $quantity ->
    *[other] 남은 패싯 폴더 { $count }개
}

journal.window.health.integrity.facets.leftover.body = { $quantity ->
    *[other] 내 저널이 활동을 어떤 패싯에도 정리하지 못했을 때 만들었습니다. 그대로 두어도 됩니다. 휴지통으로 옮기면 안에 든 모든 내용도 함께 옮겨지며, 영구 삭제일 전까지 휴지통에서 복원할 수 있습니다.
}

journal.window.health.integrity.facets.leftover.confirm.body = "{ $facet }" 폴더와 안에 든 모든 내용을 휴지통으로 옮깁니다. 일일 전사문과 원본 파일은 그대로 남으며, 영구 삭제일 전까지 폴더를 복원할 수 있습니다.

journal.window.health.integrity.facets.leftover.move.all = { $quantity ->
    *[other] 활동 { $count }개 모두
}

journal.window.health.integrity.facets.leftover.move.changed = "{ $facet }" 패싯이 변경되거나 일시 중지되어 아무것도 옮기지 않았습니다. 패싯을 다시 선택하세요.

journal.window.health.integrity.facets.leftover.move.confirm.action = "{ $facet }" 패싯으로 옮기기

journal.window.health.integrity.facets.leftover.move.confirm.body = 폴더와 다른 파일은 제자리에 남습니다. "{ $facet }" 패싯을 읽을 수 있는 에이전트는 옮겨진 항목도 읽을 수 있습니다. 에이전트가 전사문에 새로 접근할 수 있게 되지는 않습니다. 이 활동은 나중에 다른 패싯으로 옮길 수 없습니다.

journal.window.health.integrity.facets.leftover.move.confirm.cancel = 그대로 두기

journal.window.health.integrity.facets.leftover.move.confirm.title = { $quantity ->
    *[other] 활동 { $count }개를 "{ $facet }" 패싯으로 옮기시겠습니까?
}

journal.window.health.integrity.facets.leftover.move.conflicts = { $quantity ->
    *[other] 활동 { $count }개가 폴더에 남았습니다. 보통 "{ $facet }" 패싯에 같은 시각의 같은 종류 활동이 이미 있기 때문입니다. 그대로 두어도 됩니다.
}

journal.window.health.integrity.facets.leftover.move.done = { $quantity ->
    *[other] 활동 { $count }개를 "{ $facet }" 패싯으로 옮겼습니다. 폴더와 다른 파일은 그대로 있습니다.
}

journal.window.health.integrity.facets.leftover.move.facet.choose = 패싯 선택

journal.window.health.integrity.facets.leftover.move.facet.label = 옮길 패싯:

journal.window.health.integrity.facets.leftover.move.facet.missing = 먼저 패싯을 선택하세요.

journal.window.health.integrity.facets.leftover.move.facet.none = 활동을 받을 수 있는 패싯이 없습니다. 설정에서 패싯을 추가하거나 일시 중지를 해제하세요.

journal.window.health.integrity.facets.leftover.move.gone = 마지막 확인 뒤 이 폴더가 변경되었습니다. 지금 안에 무엇이 있는지 다시 확인하세요.

journal.window.health.integrity.facets.leftover.move.hidden = { $day } · 숨겨짐

journal.window.health.integrity.facets.leftover.move.like = "{ $facet }" 패싯으로 활동 옮기기

journal.window.health.integrity.facets.leftover.move.load.failed = 이 폴더의 활동 목록을 불러오지 못했습니다. 다시 시도하고, 계속 발생하면 도움을 받으세요.

journal.window.health.integrity.facets.leftover.move.none.chosen = 먼저 활동을 하나 이상 선택하세요.

journal.window.health.integrity.facets.leftover.move.none.left = 이 폴더에 남은 활동이 없습니다.

journal.window.health.integrity.facets.leftover.move.open = 활동을 패싯으로 옮기기

journal.window.health.integrity.facets.leftover.move.submit = 활동 옮기기

journal.window.health.integrity.facets.leftover.move.unfinished = 옮기기를 끝내지 못했으며 일부 활동이 두 곳에 모두 있을 수 있습니다. 남은 항목을 "{ $facet }" 패싯으로 다시 옮기세요. 계속 발생하면 도움을 받으세요.

journal.window.health.integrity.facets.leftover.move.unread = { $quantity ->
    *[other] 이 폴더에는 손상된 항목이 있는 날이 { $count }일 있어 그날의 활동을 옮길 수 없습니다.
}

journal.window.health.integrity.facets.leftover.name = 폴더 "{ $folder }"

journal.window.health.integrity.facets.leftover.title = { $quantity ->
    *[other] 내 저널이 만든 폴더 { $count }개
}

journal.window.health.integrity.facets.like = 내 패싯 "{ $facet }" 이름과 비슷함

journal.window.health.integrity.facets.like.muted = 일시 중지된 내 패싯 "{ $facet }" 이름과 비슷함

journal.window.health.integrity.facets.newest = 가장 최근: { $day }

journal.window.health.integrity.facets.title = { $quantity ->
    *[other] 내 저널의 패싯 { $count }개가 설정에 없습니다
}

journal.window.health.integrity.finding.checksum.mismatch.body.import = 보존된 이 가져오기 파일은 도착 당시 저장한 체크섬과 더 이상 일치하지 않습니다. 백업 사본을 복원하거나 원본 파일을 다시 가져오세요.

journal.window.health.integrity.finding.checksum.mismatch.body.segment = 이 원본 파일은 도착 당시 저장한 체크섬과 더 이상 일치하지 않습니다. 백업 사본이 있으면 복원하거나, 저장된 전사문·텍스트는 그대로 둔 채 변경된 파일을 휴지통으로 옮기세요.

journal.window.health.integrity.finding.checksum.mismatch.title = 디스크의 원본 파일이 변경됨

journal.window.health.integrity.finding.damaged.core.body.config = 내 저널의 주 설정 파일을 정상적으로 읽지 못했습니다. 백업이 있으면 백업에서 복원하세요.

journal.window.health.integrity.finding.damaged.core.body.entities.retired = 합쳐지거나 삭제된 개체 기록을 정상적으로 읽지 못했습니다. 백업이 있으면 백업에서 복원하세요.

journal.window.health.integrity.finding.damaged.core.body.facet = 패싯 정의 파일을 정상적으로 읽지 못했습니다. 백업에서 복원하거나 설정에서 패싯을 검토하세요.

journal.window.health.integrity.finding.damaged.core.body.facets.retired = 합쳐지거나 이름이 바뀐 패싯 기록을 정상적으로 읽지 못했습니다. 백업이 있으면 백업에서 복원하세요.

journal.window.health.integrity.finding.damaged.core.body.other = 저널 항목을 정상적으로 읽지 못했습니다. 백업이 있으면 백업에서 복원하세요.

journal.window.health.integrity.finding.damaged.core.title = 저널 항목 파일을 읽지 못함

journal.window.health.integrity.finding.damaged.transcript.action = { $quantity ->
    *[other] 손상된 줄 따로 두기
}

journal.window.health.integrity.finding.damaged.transcript.body.kept = { $valid_quantity ->
    *[other] 읽을 수 있는 줄 { $valid }줄이 그대로 남아 있습니다.
}

journal.window.health.integrity.finding.damaged.transcript.body.kept.tail = { $valid_quantity ->
    *[other] 파일 끝부분이 손상되었습니다. 읽을 수 있는 줄 { $valid }줄이 그대로 남아 있습니다.
}

journal.window.health.integrity.finding.damaged.transcript.body.none = 이 파일에서 읽을 수 있는 줄을 찾지 못했습니다.

journal.window.health.integrity.finding.damaged.transcript.confirm.action = 따로 두기

journal.window.health.integrity.finding.damaged.transcript.confirm.body = { $quantity ->
    *[other] 내 저널이 손상된 줄을 같은 폴더의 딸린 파일로 옮기고 유효한 줄은 모두 보관합니다. 아무것도 삭제되지 않습니다.
}

journal.window.health.integrity.finding.damaged.transcript.confirm.title = { $quantity ->
    *[other] 손상된 줄 { $count }줄을 따로 두시겠습니까?
}

journal.window.health.integrity.finding.damaged.transcript.detail = { $path } · 손상 { $damaged }줄 · 정상 { $valid }줄

journal.window.health.integrity.finding.damaged.transcript.done = { $quantity ->
    *[other] 손상된 줄을 딸린 파일로 옮겼습니다.
}

journal.window.health.integrity.finding.damaged.transcript.title = { $quantity ->
    *[other] 저장된 전사문 또는 로그 파일의 손상된 줄 { $count }줄
}

journal.window.health.integrity.finding.heal.recurrence.body = 복구가 반복되면 내 저널이 있는 드라이브에 문제가 있거나 다른 프로그램이 같은 폴더를 동기화 중일 수 있습니다. 드라이브 오류를 확인하고 저널 폴더가 클라우드 동기화 폴더 안에 있지 않은지 확인하세요.

journal.window.health.integrity.finding.heal.recurrence.title = 이번 주에 내 저널이 두 번 이상 스스로 복구해야 했습니다

journal.window.health.integrity.finding.low.disk.body = 남은 공간 { $free } ({ $used }% 사용 중). 드라이브가 가득 차면 새 녹음·녹화 파일 처리와 검색 업데이트가 멈출 수 있습니다.

journal.window.health.integrity.finding.low.disk.body.short = 드라이브가 가득 차면 새 녹음·녹화 파일 처리와 검색 업데이트가 멈출 수 있습니다.

journal.window.health.integrity.finding.low.disk.title = 내 저널이 있는 드라이브의 남은 공간이 부족합니다

journal.window.health.integrity.finding.missing.original.action = 없는 것으로 기록

journal.window.health.integrity.finding.missing.original.body = 이 원본 파일이 디스크에 없으며 제거 기록도 없습니다. 저장된 전사문이나 텍스트는 그대로 남습니다.

journal.window.health.integrity.finding.missing.original.confirm.action = 없는 것으로 기록

journal.window.health.integrity.finding.missing.original.confirm.body = 이 항목의 알림을 닫고 디스크에 원본 파일이 없는 것으로 기록합니다. 저장된 전사문이나 텍스트는 그대로 남으며, 저장 공간에서는 계속 삭제 기록 없이 없는 파일로 집계됩니다.

journal.window.health.integrity.finding.missing.original.confirm.title = 이 원본을 없는 것으로 기록하시겠습니까?

journal.window.health.integrity.finding.missing.original.done = 원본을 없는 것으로 기록했습니다.

journal.window.health.integrity.finding.missing.original.title = 삭제 기록 없이 원본 파일이 없음

journal.window.health.integrity.finding.quarantined.ingest.body = 자동으로 배치하지 못해 내 저널이 이 수신 파일을 따로 두었습니다. 사본을 다운로드해 살펴보거나 휴지통으로 옮기세요.

journal.window.health.integrity.finding.quarantined.ingest.confirm.body = { $file } 항목을 휴지통으로 옮깁니다. 영구 삭제일 전까지 휴지통에서 복원할 수 있습니다.

journal.window.health.integrity.finding.quarantined.ingest.confirm.title = 따로 둔 파일을 휴지통으로 옮기시겠습니까?

journal.window.health.integrity.finding.quarantined.ingest.done = 따로 둔 파일을 휴지통으로 옮겼습니다.

journal.window.health.integrity.finding.quarantined.ingest.download = 사본 다운로드

journal.window.health.integrity.finding.quarantined.ingest.title = 따로 둔 수신 파일

journal.window.health.integrity.finding.quarantined.ingest.trash = 휴지통으로 옮기기

journal.window.health.integrity.finding.search.action.clear.removed = 제거된 검색 항목 지우기

journal.window.health.integrity.finding.search.action.rebuild = 검색 다시 만들기

journal.window.health.integrity.finding.search.action.update = 지금 검색 업데이트

journal.window.health.integrity.finding.search.body.check.overdue = 최근 변경 사항과 제거 항목이 최신 상태로 유지되도록 검색 업데이트를 실행하세요.

journal.window.health.integrity.finding.search.body.edges.failed = 전체 텍스트 검색은 계속 작동하지만 연관성 업데이트가 반복해서 실패했습니다.

journal.window.health.integrity.finding.search.body.newer.generation = 검색이 이 색인을 계속 업데이트할 수 있도록 내 저널을 업데이트하세요.

journal.window.health.integrity.finding.search.body.prune.guarded = 많은 날짜가 한꺼번에 사라져 드라이브 연결이 끊긴 경우를 대비해 검색에 항목을 남겨 두었습니다. 해당 날짜를 의도적으로 삭제한 것이 확실하면 지우세요.

journal.window.health.integrity.finding.search.body.rebuild = 내 저널에서 백그라운드로 검색을 다시 만듭니다. 끝날 때까지 검색이 불완전하지만 내 저널의 내용은 아무것도 바뀌지 않습니다.

journal.window.health.integrity.finding.search.body.repeated.rebuild = 다시 만들기가 반복되면 내 저널이 있는 드라이브에 문제가 있거나 다른 프로그램이 같은 폴더를 동기화 중일 수 있습니다. 드라이브 오류를 확인하고 저널 폴더가 클라우드 동기화 폴더 안에 있지 않은지 확인하세요.

journal.window.health.integrity.finding.search.queued = 검색 업데이트가 백그라운드 대기열에 추가되었습니다. 이 화면을 떠나도 됩니다.

journal.window.health.integrity.finding.search.running = 검색 업데이트가 이미 실행 중입니다.

journal.window.health.integrity.finding.search.title.check.overdue = 일일 검색 확인이 최근에 끝나지 않았습니다

journal.window.health.integrity.finding.search.title.edges.failed = 검색용 연관성 업데이트를 끝내지 못했습니다

journal.window.health.integrity.finding.search.title.newer.generation = 검색 색인이 더 새로운 버전의 저널로 작성되었습니다

journal.window.health.integrity.finding.search.title.prune.guarded = 삭제된 날짜의 항목이 검색에 아직 남아 있습니다

journal.window.health.integrity.finding.search.title.rebuild = 검색 업데이트를 끝내지 못했습니다

journal.window.health.integrity.finding.search.title.repeated.rebuild = 이번 주에 검색을 두 번 이상 다시 만들어야 했습니다

journal.window.health.integrity.finding.trash.original.action = 원본 파일을 휴지통으로 옮기기

journal.window.health.integrity.finding.trash.original.confirm.action = 휴지통으로 옮기기

journal.window.health.integrity.finding.trash.original.confirm.body = { $file } 항목을 휴지통으로 옮깁니다. 영구 삭제일 전까지 휴지통에서 복원할 수 있습니다. 저장된 전사문이나 텍스트는 그대로 남습니다.

journal.window.health.integrity.finding.trash.original.confirm.title = 원본 파일을 휴지통으로 옮기시겠습니까?

journal.window.health.integrity.finding.trash.original.done = 원본 파일을 휴지통으로 옮겼습니다.

journal.window.health.integrity.finding.trash.original.not.damaged = 아무것도 옮기지 않았습니다. 내 저널이 { $file } 항목을 다시 확인했지만 손상 여부를 확인하지 못했습니다.

journal.window.health.integrity.finding.trash.original.not.damaged.unlisted = 아무것도 옮기지 않았습니다. 내 저널이 { $file } 항목을 다시 확인했지만 손상 여부를 확인하지 못했으므로 이 목록에서 제외되었습니다.

journal.window.health.integrity.finding.undeclared.facet.action.add = 설정에 추가

journal.window.health.integrity.finding.undeclared.facet.action.trash = 휴지통으로 옮기기

journal.window.health.integrity.finding.undeclared.facet.added = "{ $facet }" 패싯을 설정에 추가했습니다.

journal.window.health.integrity.finding.undeclared.facet.confirm.body = "{ $facet }" 패싯과 안에 저장된 모든 내용을 휴지통으로 옮깁니다. 일일 전사문과 원본 파일은 그대로 남으며, 영구 삭제일 전까지 휴지통에서 복원할 수 있습니다.

journal.window.health.integrity.finding.undeclared.facet.confirm.title = "{ $facet }" 패싯을 휴지통으로 옮기시겠습니까?

journal.window.health.integrity.finding.undeclared.facet.trashed = "{ $facet }" 패싯을 휴지통으로 옮겼습니다.

journal.window.health.integrity.finding.zero.byte.body = 이 원본 파일은 디스크에서 0바이트이므로 열 내용이 없습니다. 백업 사본이 있으면 복원하거나 휴지통으로 옮기세요. 저장된 전사문이나 텍스트는 그대로 남습니다.

journal.window.health.integrity.finding.zero.byte.body.stays = 이 파일은 디스크에서 0바이트이므로 열 내용이 없습니다. 내 저널이 이 구간용으로 보관하는 원본이 아니므로 여기에서 휴지통으로 옮길 수 없습니다. 백업 사본이 있으면 복원하세요.

journal.window.health.integrity.finding.zero.byte.title = 빈 파일

journal.window.health.integrity.heading = 저널 무결성

journal.window.health.integrity.headline.incomplete = 무결성 검사가 끝나지 않았습니다.

journal.window.health.integrity.headline.maintenance = { $quantity ->
    *[other] 검토할 유지 관리 항목 { $count }개.
}

journal.window.health.integrity.headline.needs.attention = { $quantity ->
    *[other] 확인이 필요한 무결성 문제 { $count }건.
}

journal.window.health.integrity.headline.needs.attention.incomplete = { $quantity ->
    *[other] 지금까지 무결성 문제 { $count }건 발견. { $total_quantity ->
        *[other] 총 { $total }일 중 { $checked }일에서 검사가 멈췄습니다.
    }
}

journal.window.health.integrity.headline.needs.attention.unreadable = { $quantity ->
    *[other] 무결성 문제 { $count }건 발견, 읽지 못한 날짜 { $unreadable_quantity ->
        *[other] { $unreadable }일.
    }
}

journal.window.health.integrity.headline.not.checked = 아직 실행된 무결성 검사가 없습니다.

journal.window.health.integrity.headline.ok.checksums.full = 내 저널의 항목은 정상으로 보이며, 검증한 원본이 일치했습니다.

journal.window.health.integrity.headline.ok.checksums.partial = 내 저널의 항목은 정상으로 보이며, 검증한 원본이 일치했습니다.

journal.window.health.integrity.headline.ok.routine = 내 저널의 항목은 정상으로 보입니다.

journal.window.health.integrity.headline.unavailable = 최근 무결성 검사를 읽지 못했습니다.

journal.window.health.integrity.link.open.backup = 백업 상태 열기

journal.window.health.integrity.link.open.day = { $day } 열기

journal.window.health.integrity.link.open.facets = 패싯 설정 열기

journal.window.health.integrity.link.open.import = 가져오기 열기

journal.window.health.integrity.link.open.storage = 저장 공간 설정 열기

journal.window.health.integrity.loading = 저널 무결성 검사 중…

journal.window.health.integrity.maintenance.heading = 유지 관리

journal.window.health.integrity.maintenance.show.more = { $quantity ->
    *[other] 유지 관리 항목 { $count }개 더 보기
}

journal.window.health.integrity.meta.checked.days = { $quantity ->
    *[other] 총 { $total }일 중 { $checked }일 확인됨 · { $when }.
}

journal.window.health.integrity.meta.checked.none = 아직 확인할 날짜 없음 · { $when }.

journal.window.health.integrity.meta.disk.live = 실시간 디스크 검사에서 남은 공간 부족이 보고되었습니다. 무결성 검사 결과는 아직 없습니다.

journal.window.health.integrity.meta.incomplete.both = { $total_quantity ->
    *[other] 중지 전까지 총 { $total }일 중 { $checked }일을 확인했으며, { $quantity ->
        *[other] 디스크 또는 권한 오류로 { $unreadable }일을 읽지 못했습니다.
    }
}

journal.window.health.integrity.meta.incomplete.budget = { $total_quantity ->
    *[other] 제한 시간에 도달하기 전까지 총 { $total }일 중 { $checked }일을 확인했습니다. { $quantity ->
        *[other] { $remaining }일은 아직 확인하지 않았습니다.
    }
}

journal.window.health.integrity.meta.incomplete.unreadable = { $total_quantity ->
    *[other] 총 { $total }일 중 { $checked }일을 확인했습니다. { $quantity ->
        *[other] 디스크 또는 권한 오류로 { $unreadable }일을 읽지 못했습니다.
    }
}

journal.window.health.integrity.older.missing.bulk.action = 모두 없는 것으로 기록

journal.window.health.integrity.older.missing.bulk.confirm.body = 이 이전 원본을 없는 것으로 기록해 이 목록에 더 이상 나타나지 않게 합니다. 저장된 전사문이나 텍스트는 그대로 남으며, 저장 공간에서는 계속 삭제 기록 없이 없는 파일로 집계됩니다.

journal.window.health.integrity.older.missing.bulk.confirm.title = { $quantity ->
    *[other] 이전 원본 { $count }개를 모두 없는 것으로 기록하시겠습니까?
}

journal.window.health.integrity.older.missing.bulk.done = 이전 원본을 없는 것으로 기록했습니다.

journal.window.health.integrity.older.missing.one.confirm.body = 이 이전 원본을 없는 것으로 기록해 이 목록에 더 이상 나타나지 않게 합니다. 저장된 전사문이나 텍스트는 그대로 남으며, 저장 공간에서는 계속 삭제 기록 없이 없는 파일로 집계됩니다.

journal.window.health.integrity.older.missing.summary = { $quantity ->
    *[other] 삭제 기록을 보관하기 전의 이전 항목 { $count }개에 원본 파일이 없습니다.
}

journal.window.health.integrity.older.missing.trigger = 이전 목록 검토

journal.window.health.integrity.scope.checksums.full = { $quantity ->
    *[other] 보관 중인 원본 { $verified }개의 저장된 체크섬을 검증했습니다 · { $when }.
}

journal.window.health.integrity.scope.checksums.incomplete = { $total_quantity ->
    *[other] 중지 전까지 보관 중인 원본 { $total }개 중 { $verified }개를 검증했습니다 · { $when }. 한 번에 모든 보관 원본을 검사하지 못했습니다.
}

journal.window.health.integrity.scope.checksums.mismatches = { $total_quantity ->
    *[other] 보관 중인 원본 { $total }개 중 { $verified }개가 저장된 체크섬과 일치했습니다 · { $when }.
}

journal.window.health.integrity.scope.checksums.none = 검증할 보관 원본 없음 · { $when }.

journal.window.health.integrity.scope.checksums.partial = { $total_quantity ->
    *[other] 보관 중인 원본 { $total }개 중 { $verified }개를 검증했습니다 · { $when }. { $quantity ->
        *[other] 이전 파일 { $older }개는 저장된 체크섬이 없어 검증하지 않았습니다.
    }
}

journal.window.health.integrity.scope.not.checked = 내 저널이 하루에 한 번 자동으로 항목을 검사합니다. 지금 직접 실행할 수도 있습니다.

journal.window.health.integrity.scope.routine = 이 검사는 항목 구조, 참조, 예상되는 원본 파일이 있고 비어 있지 않은지 확인합니다. 원본 파일 내용은 다시 검사하지 않습니다.

journal.window.health.integrity.scope.unavailable = 저장된 검사 기록을 열지 못해 지금 내 저널의 항목이 정상인지 확인할 수 없습니다.

journal.window.health.integrity.scope.unreadable.guidance = 내 저널이 있는 폴더의 권한을 확인한 뒤 검사를 다시 실행하세요.

journal.window.health.integrity.verify.failed = 지금은 원본 파일을 검증하지 못했습니다. 다시 시도하세요.

journal.window.health.label.review.folder.privacy = 폴더 개인정보 보호 검토

journal.window.health.label.view.backup.details = 백업 세부 정보 보기

journal.window.health.label.view.devices = 기기 보기

journal.window.health.label.view.queued.work = 대기 중인 작업 보기

journal.window.health.label.view.set.aside = 따로 둔 항목 보기

journal.window.health.link.label.get.help = 도움 받기 →

journal.window.health.link.label.manage.backup = 백업 관리 →

journal.window.health.link.label.view.devices = 기기 보기 →

journal.window.health.local.program.requests = { $quantity ->
    *[other] { $program } · 요청 { $count }건 · { $last_seen }
}

journal.window.health.logs.a.required.field.is.missing = 필수 입력란이 비어 있습니다.

journal.window.health.logs.errors.count = { $quantity ->
    *[other] 오류 { $count }건
}

journal.window.health.logs.failed.to.read.log.file = 로그 파일을 읽지 못했습니다

journal.window.health.logs.invalid.path = 잘못된 경로

journal.window.health.logs.labels.logs.level.filter.level = 수준

journal.window.health.logs.labels.logs.level.option.all.levels = 모든 수준

journal.window.health.logs.labels.logs.level.option.errors.only = 오류만

journal.window.health.logs.labels.logs.level.option.info.above = info 수준 이상

journal.window.health.logs.labels.logs.level.option.warnings.errors = 경고 및 오류

journal.window.health.logs.labels.logs.service.filter.service = 서비스

journal.window.health.logs.labels.logs.stream.filter.stream = 스트림

journal.window.health.logs.lines.count = { $quantity ->
    *[other] { $count }줄
}

journal.window.health.logs.log.file.not.found = 로그 파일을 찾을 수 없음

journal.window.health.logs.missing.path.parameter = { $slot1 } 매개변수 없음

journal.window.health.logs.service.collapsed = { $line_quantity ->
    *[other] ── { $service } ── ({ $lines }줄, ★ { $error_quantity ->
        *[other] 오류 { $errors }건
    })
}

journal.window.health.logs.that.file.couldn.t.be.read = 그 파일을 읽지 못했습니다.

journal.window.health.logs.that.file.isn.t.available = 그 파일을 사용할 수 없습니다.

journal.window.health.logs.that.path.couldn.t.be.used = 그 경로를 사용하지 못했습니다.

journal.window.health.observe.local.reporting = 내 저널이 있는 컴퓨터가 아직 보고하지 않고 있습니다. { $stream } 항목을 표시 중입니다.

journal.window.health.observe.unknown.reporting = 아직 내 저널이 있는 컴퓨터를 확인할 수 없습니다. { $stream } 항목을 표시 중입니다.

journal.window.health.ocr.packs.explanation.failed = 다시 시도하려면 프로필 설정을 여세요.

journal.window.health.ocr.packs.explanation.low.disk = 내 저널이 있는 컴퓨터에 약 { $required }의 남은 공간이 필요합니다(현재 남은 공간: { $free }). 거기에서 공간을 확보한 뒤 프로필 설정에서 다시 시도하세요.

journal.window.health.ocr.packs.explanation.low.disk.unknown.free = 내 저널이 있는 컴퓨터의 남은 공간을 확인하지 못했습니다. 약 { $required }의 남은 공간이 필요합니다. 거기에서 남은 공간을 확인한 뒤 프로필 설정에서 다시 시도하세요.

journal.window.health.ocr.packs.explanation.offline = 내 저널이 있는 컴퓨터가 updates.solstone.app에 연결하지 못했습니다. 현재까지 { $saved } 저장됨. 자동으로 다시 시도합니다.

journal.window.health.ocr.packs.explanation.offline.manual = 현재까지 { $saved } 저장됨. 내 저널이 있는 컴퓨터가 다시 온라인이 되면 프로필 설정을 열어 다시 시도하세요.

journal.window.health.ocr.packs.explanation.offline.manual.zero.saved = 내 저널이 있는 컴퓨터가 다시 온라인이 되면 프로필 설정을 열어 다시 시도하세요.

journal.window.health.ocr.packs.explanation.offline.zero.saved = 내 저널이 있는 컴퓨터가 updates.solstone.app에 연결하지 못했습니다. 자동으로 다시 시도합니다.

journal.window.health.ocr.packs.explanation.unknown = 지금은 { $language } 로컬 상태를 읽지 못했습니다.

journal.window.health.ocr.packs.explanation.waiting.metered = 내 저널이 있는 컴퓨터가 데이터 통신 연결을 사용하면 자동 다운로드가 일시 중지됩니다. 그 컴퓨터를 데이터 제한이 없는 네트워크에 연결하고 프로필 설정에서 다운로드를 시작하거나, 거기서 그래도 다운로드를 선택하세요.

journal.window.health.ocr.packs.open.settings = 프로필 설정 열기

journal.window.health.ocr.packs.row.title = { $language } 화면 및 PDF 텍스트 인식 파일

journal.window.health.ocr.packs.state.downloading = { $language } 화면 및 PDF 텍스트 인식 파일 다운로드 중

journal.window.health.ocr.packs.state.downloading.received.only = { $language } 화면 및 PDF 텍스트 인식 파일 다운로드 중 ({ $received } 다운로드됨)

journal.window.health.ocr.packs.state.failed = { $language } 화면 및 PDF 텍스트 다운로드를 마치지 못했습니다

journal.window.health.ocr.packs.state.low.disk = { $language } 화면 및 PDF 텍스트 인식 파일용 디스크 공간 부족

journal.window.health.ocr.packs.state.offline = { $language } 텍스트 다운로드 재시도 대기 중

journal.window.health.ocr.packs.state.offline.manual = updates.solstone.app에 연결하지 못했습니다 ({ $language } 텍스트 파일)

journal.window.health.ocr.packs.state.unknown = { $language } 화면 및 PDF 텍스트 인식 파일을 확인하지 못했습니다

journal.window.health.ocr.packs.state.verifying = { $language } 화면 및 PDF 텍스트 인식 파일 확인 중

journal.window.health.ocr.packs.state.waiting.metered = 데이터 통신 네트워크에서 { $language } 텍스트 다운로드 일시 중지됨

journal.window.health.option.label.all.services = 모든 서비스

journal.window.health.option.label.all.streams = 모든 스트림

journal.window.health.option.label.log = 로그

journal.window.health.option.label.stderr = stderr

journal.window.health.option.label.stdout = stdout

journal.window.health.report.failed = 시스템 상태 보고서 실패

journal.window.health.report.invalid = 잘못된 요청 값

journal.window.health.report.missing = 필수 입력란이 비어 있음

journal.window.health.report.unavailable = 시스템 상태 보고서를 사용할 수 없음

journal.window.health.schedule.names.brain.processing.check = 처리 점검

journal.window.health.schedule.names.cadence.processing.schedule = 처리 예약

journal.window.health.schedule.names.facet.candidates.facet.suggestions = 패싯 제안

journal.window.health.schedule.names.heartbeat.journal.review = 저널 검토

journal.window.health.schedule.names.maintenance.backup.offload.original.media.cleanup = 원본 미디어 정리

journal.window.health.schedule.names.maintenance.backup.prune.backup.cleanup = 백업 정리

journal.window.health.schedule.names.maintenance.backup.run.backup = 백업

journal.window.health.schedule.names.maintenance.backup.verify.backup.check = 백업 표본 확인

journal.window.health.schedule.names.maintenance.health.mark.raw.original.media.review = 원본 미디어 검토

journal.window.health.schedule.names.maintenance.health.prune.logs.log.cleanup = 로그 정리

journal.window.health.schedule.names.maintenance.retention.owner.voice.audio.deletion.catch.up = 밀린 오디오 삭제 처리

journal.window.health.schedule.names.maintenance.speakers.backfill.labels.speaker.naming.catch.up = 밀린 화자 이름 지정 처리

journal.window.health.schedule.names.maintenance.speakers.backfill.pool.voice.list.catch.up = 목소리 목록 밀린 작업 처리

journal.window.health.schedule.names.maintenance.speakers.candidate.pair.speaker.suggestions = 화자 제안

journal.window.health.schedule.names.maintenance.speakers.consolidate.pool.speaker.cleanup = 화자 정리

journal.window.health.schedule.names.maintenance.speakers.discover.voices.voice.discovery = 목소리 찾기

journal.window.health.schedule.names.maintenance.speakers.name.variants.speaker.name.suggestions = 화자 이름 제안

journal.window.health.schedule.names.maintenance.trash.erase.trash.erase = 만료된 휴지통 항목 영구 삭제

journal.window.health.schedule.next.duration = { $duration } 뒤

journal.window.health.schedule.next.named = 다음: { $name } { $when }

journal.window.health.schedule.next.unnamed = 다음 예약 실행: { $when }

journal.window.health.schedule.summary.due = { $due_quantity ->
    *[other] { $scheduled_quantity ->
        *[other] 예약됨 { $count }건
    } · 지금 실행할 작업 { $due }건
}

journal.window.health.schedule.summary.idle = { $quantity ->
    *[other] 예약됨 { $count }건
}

journal.window.health.schedule.summary.next = { $quantity ->
    *[other] 예약됨 { $count }건 · 다음: { $when }
}

journal.window.health.search.checked.elapsed = { $quantity ->
    *[other] 마지막 확인: { $count }시간 전
}

journal.window.health.search.checked.recent = 마지막 확인: 1시간 이내

journal.window.health.search.checked.removed = { $quantity ->
    *[other] 검색에서 제거됨: { $count }개
}

journal.window.health.search.checked.updated = { $quantity ->
    *[other] 검색에서 업데이트됨: { $count }개
}

journal.window.health.search.queued = { $quantity ->
    *[other] 대기열에 있는 업데이트 { $count }건
}

journal.window.health.search.removals = { $quantity ->
    *[other] 대기 중인 제거 작업 { $count }건
}

journal.window.health.search.summary.details = { $status } { $details }.

journal.window.health.section.heading.backup = 백업

journal.window.health.section.heading.checking.device.activity = 기기 활동 확인 중…

journal.window.health.section.heading.journal.status.details = 저널 상태 세부 정보

journal.window.health.section.heading.processing = 처리

journal.window.health.section.heading.programs.using.the.older.local.connection = 이전 로컬 연결을 사용하는 프로그램

journal.window.health.section.heading.right.now = 지금

journal.window.health.section.heading.set.aside.work = 따로 둔 작업

journal.window.health.section.heading.work.in.your.journal = 내 저널의 작업

journal.window.health.service.names.convey.web.interface = 웹 인터페이스

journal.window.health.service.names.cortex.model.runtime = 모델 런타임

journal.window.health.service.names.importer.file.importer = 파일 가져오기 도구

journal.window.health.service.names.mcp = solstone.me 릴레이

journal.window.health.service.names.mcp.local.door = 직접 에이전트 연결

journal.window.health.service.names.observe.screen.audio = 화면 및 오디오

journal.window.health.service.names.parakeet.transcription = 전사

journal.window.health.service.names.schedule.task.scheduler = 작업 스케줄러

journal.window.health.service.names.sense.media.processor = 미디어 처리기

journal.window.health.service.names.spl.private.network = 비공개 네트워크

journal.window.health.service.names.supervisor.system.manager = 시스템 관리자

journal.window.health.service.names.think.background.analysis = 백그라운드 분석

journal.window.health.speech.packs.explanation.failed = 다시 시도하려면 전사 설정을 여세요.

journal.window.health.speech.packs.explanation.hosted.unavailable.can.local = 대기 중인 오디오는 내 저널에 남으며 외부로 전송되지 않습니다. 시범 { $language } 언어를 시험해 보려면 생각 페이지에서 오디오 전사를 내 저널이 있는 컴퓨터로 전환하세요.

journal.window.health.speech.packs.explanation.hosted.unavailable.no.local = 대기 중인 오디오는 내 저널에 남으며 외부로 전송되지 않습니다.

journal.window.health.speech.packs.explanation.low.disk = 내 저널이 있는 컴퓨터에 약 { $required }의 남은 공간이 필요합니다(현재 남은 공간: { $free }). 거기에서 공간을 확보한 뒤 전사 설정에서 다시 시도하세요.

journal.window.health.speech.packs.explanation.manual = 이 저널은 음성 인식 팩 자동 다운로드가 꺼져 있습니다. 전사 설정에서 { $language } 팩을 설치하세요.

journal.window.health.speech.packs.explanation.metered = 데이터 통신 연결에서는 자동 다운로드가 일시 중지됩니다. 내 저널이 있는 컴퓨터가 데이터 제한이 없는 네트워크에 연결되면 { $language } 언어로 설정된 대기 중인 녹음 파일이나 새 녹음 파일에 쓸 { $language } 음성 인식 파일을 다운로드하며, 전사 설정에서 다운로드를 시작할 수도 있습니다.

journal.window.health.speech.packs.explanation.not.offered.yet = 녹음 파일은 보관되며 대기합니다. 내 저널에서 { $language } 전사가 준비되면 자동으로 전사됩니다.

journal.window.health.speech.packs.explanation.offline = 내 저널이 있는 컴퓨터가 updates.solstone.app에 연결하지 못했습니다. 현재까지 { $saved } 저장됨. 자동으로 다시 시도합니다.

journal.window.health.speech.packs.explanation.offline.zero.saved = 내 저널이 있는 컴퓨터가 updates.solstone.app에 연결하지 못했습니다. 자동으로 다시 시도합니다.

journal.window.health.speech.packs.explanation.suppressed = 이 저널에서 { $language } 언어가 제거되거나 취소되었습니다. 전사 설정에서 설치하거나 기억 화면에서 대기 중인 녹음 파일의 언어를 변경하세요.

journal.window.health.speech.packs.explanation.unknown = 지금은 { $language } 로컬 상태를 읽지 못했습니다.

journal.window.health.speech.packs.explanation.unknown.generic = 지금은 음성 인식 파일 상태를 읽지 못했습니다.

journal.window.health.speech.packs.explanation.unsupported.language = { $language } 전사는 이 릴리스에서 사용할 수 없습니다. 대기 중인 녹음 파일은 내 저널에 남습니다.

journal.window.health.speech.packs.explanation.update.failed = 설치된 { $language } 음성 인식 파일은 계속 평소처럼 전사합니다. 업데이트를 다시 시도하려면 전사 설정을 여세요.

journal.window.health.speech.packs.explanation.update.metered = 설치된 { $language } 음성 인식 파일은 계속 평소처럼 전사합니다. 데이터 통신 연결에서 업데이트를 다운로드하려면 전사 설정을 열거나 데이터 제한이 없는 네트워크를 기다리세요.

journal.window.health.speech.packs.open.settings = 전사 설정 열기

journal.window.health.speech.packs.open.thinking = 생각 페이지 열기

journal.window.health.speech.packs.open.transcripts = 기억에서 보기

journal.window.health.speech.packs.row.title = { $language } 음성 인식 파일

journal.window.health.speech.packs.state.downloading = { $language } 음성 인식 파일 다운로드 중

journal.window.health.speech.packs.state.downloading.received.only = { $language } 음성 인식 파일 다운로드 중 ({ $received } 다운로드됨)

journal.window.health.speech.packs.state.failed = { $language } 음성 인식 설정을 마치지 못했습니다

journal.window.health.speech.packs.state.hosted.unavailable = 기밀 컴퓨팅에서는 { $language } 음성을 전사하지 않습니다

journal.window.health.speech.packs.state.low.disk = { $language } 음성 인식 파일용 디스크 공간 부족

journal.window.health.speech.packs.state.manual = { $language } 음성 인식 파일 설치되지 않음

journal.window.health.speech.packs.state.metered = 데이터 통신 네트워크에서 { $language } 다운로드 일시 중지됨

journal.window.health.speech.packs.state.offline = { $language } 다운로드 재시도 대기 중

journal.window.health.speech.packs.state.suppressed = 이 저널에서 { $language } 음성 인식 파일이 꺼져 있음

journal.window.health.speech.packs.state.target.unsupported = 내 저널이 있는 컴퓨터에서 로컬 { $language } 전사를 실행할 수 없습니다

journal.window.health.speech.packs.state.unknown = { $language } 음성 인식 파일을 확인하지 못했습니다

journal.window.health.speech.packs.state.unknown.generic = 음성 인식 파일을 확인하지 못했습니다

journal.window.health.speech.packs.state.unsupported.language = { $language } 전사를 사용할 수 없습니다

journal.window.health.speech.packs.state.update.failed = { $language } 음성 인식 파일 작동 중 (업데이트를 마치지 못했습니다)

journal.window.health.speech.packs.state.update.metered = { $language } 음성 인식 파일 작동 중 (데이터 통신 네트워크에서 업데이트 일시 중지됨)

journal.window.health.speech.packs.state.verifying = { $language } 음성 인식 파일 확인 중

journal.window.health.speech.packs.waiting = { $count ->
    *[other] 대기 중인 녹음 파일 { $count }개
}

journal.window.health.speech.setup.copy.explanation.automatic.setup.is.waiting.to.try = 자동 설정이 다음 재시도를 기다리고 있습니다.

journal.window.health.speech.setup.copy.explanation.local.speech.recognition.isn.t.ready = 로컬 음성 인식이 준비되지 않았습니다.

journal.window.health.speech.setup.copy.explanation.setup.hasn.t.started.yet = 설정이 아직 시작되지 않았습니다.

journal.window.health.speech.setup.copy.explanation.setup.was.cancelled = 설정이 취소되었습니다.

journal.window.health.speech.setup.copy.explanation.speech.recognition.setup.couldn.t.be = 음성 인식 설정을 확인하지 못했습니다.

journal.window.health.speech.setup.copy.state.checking.the.download = 다운로드 확인 중

journal.window.health.speech.setup.copy.state.downloading = 다운로드 중

journal.window.health.speech.setup.copy.state.installing = 설치 중

journal.window.health.speech.setup.copy.state.setup.couldn.t.finish = 설정을 마치지 못했습니다

journal.window.health.speech.setup.copy.state.setup.needs.attention = 설정 확인 필요

journal.window.health.speech.setup.copy.state.setup.paused = 설정 일시 중지됨

journal.window.health.speech.setup.copy.state.status.unavailable = 상태를 확인할 수 없음

journal.window.health.speech.setup.copy.state.waiting.for.setup = 설정 대기 중

journal.window.health.speech.setup.copy.summary.setup.details = 설정 세부 정보

journal.window.health.speech.setup.copy.summary.show.recovery.steps = 복구 단계 보기

journal.window.health.speech.setup.download.bytes = { $total } 중 { $received }

journal.window.health.status.active = 활성

journal.window.health.status.activity.processing = 활동 처리

journal.window.health.status.adding = 추가 중

journal.window.health.status.all.queued.work = 대기 중인 작업 모두

journal.window.health.status.an.unnamed.device = 이름 없는 기기

journal.window.health.status.audio.muted = 오디오 음소거됨

journal.window.health.status.checking = 확인 중

journal.window.health.status.crashed = 비정상 종료됨

journal.window.health.status.daily.processing = 일일 처리

journal.window.health.status.day = 날짜

journal.window.health.status.default = 기본값

journal.window.health.status.delivery.unknown = 전달 여부 알 수 없음

journal.window.health.status.didn.t.finish = 끝나지 않음

journal.window.health.status.didn.t.finish.importing = 가져오기 끝나지 않음

journal.window.health.status.due.now = 지금 실행 예정

journal.window.health.status.facet = 패싯

journal.window.health.status.finishing.activities = 활동 마무리

journal.window.health.status.finishing.older.days = 이전 날짜 마무리

journal.window.health.status.idle = 활동 없음

journal.window.health.status.import = 가져오기

journal.window.health.status.imports = 가져오기 항목

journal.window.health.status.just.now = 방금

journal.window.health.status.loading = 불러오는 중

journal.window.health.status.loading.variant2 = 불러오는 중…

journal.window.health.status.mode = 모드

journal.window.health.status.never.reported = 보고한 적 없음

journal.window.health.status.no.devices = 기기 없음

journal.window.health.status.no.recorded.days = 아직 날짜 없음

journal.window.health.status.not.adding = 추가 안 함

journal.window.health.status.ok = 정상

journal.window.health.status.organizing.segments = 구간 정리 중…

journal.window.health.status.power.saving = 절전 모드

journal.window.health.status.processing = 처리 중…

journal.window.health.status.queued.processing = 대기 중인 처리

journal.window.health.status.quiet = 추가된 항목 없음

journal.window.health.status.recent.days = 최근 날짜

journal.window.health.status.retrying = 다시 시도 중

journal.window.health.status.running.variant2 = 실행 중…

journal.window.health.status.screen.locked = 화면 잠김

journal.window.health.status.search.updates = 검색 업데이트

journal.window.health.status.segment = 구간

journal.window.health.status.segment.processing = 구간 처리

journal.window.health.status.setup.details = 설정 세부 정보

journal.window.health.status.starting = 시작 중…

journal.window.health.status.today = 오늘

journal.window.health.status.transcribing.audio = 오디오 전사 중…

journal.window.health.status.unavailable = 사용할 수 없음

journal.window.health.status.under.a.minute = 1분 미만

journal.window.health.status.unknown = 알 수 없음

journal.window.health.status.unnamed = 이름 없음

journal.window.health.status.updating.older.days = 이전 날짜 업데이트 중

journal.window.health.status.uploads.rejected = 업로드 거부됨

journal.window.health.status.warning.services.retrying = 경고, 서비스 다시 시도 중

journal.window.health.status.weekly.reflection = 주간 회고

journal.window.health.status.working = 작업 중…

journal.window.health.storage.privacy.accept = 이 드라이브에 두기

journal.window.health.storage.privacy.accepted = 내 저널을 이 드라이브에 두기로 선택했습니다. 이 드라이브에서는 내 저널이 있는 컴퓨터의 다른 계정이 저널을 읽을 수도 있습니다.

journal.window.health.storage.privacy.changed = 내 저널의 저장 공간이 변경되었습니다. 선택하기 전에 이 페이지를 새로 고치세요.

journal.window.health.storage.privacy.heading = 저널 폴더 개인정보 보호

journal.window.health.storage.privacy.private = 내 저널의 폴더는 해당 컴퓨터의 내 계정만 접근할 수 있도록 비공개로 설정되어 있습니다.

journal.window.health.storage.privacy.save.failed = 선택한 내용을 저장하지 못했습니다. 다시 시도하세요.

journal.window.health.storage.privacy.unavailable = 내 저널 폴더의 개인정보 보호 상태를 확인하지 못했습니다.

journal.window.health.storage.privacy.warning = 내 저널이 있는 컴퓨터의 다른 계정이 내 저널을 읽을 수도 있습니다. 이 드라이브에서는 저널 폴더를 비공개로 설정하지 못했습니다. 이 드라이브에 그대로 두거나 폴더를 비공개로 유지하는 드라이브로 옮길 수 있습니다.

journal.window.health.talent.names.entities.detection.entity.detection = 개체 감지

journal.window.health.talent.names.entities.entity.observer.entity.facts = 개체 정보

journal.window.health.talent.names.entities.possible.names.possible.names = 후보 이름

journal.window.health.talent.names.screen.screen.descriptions = 화면 설명

journal.window.health.text.checking.backup.status = 백업 상태 확인 중…

journal.window.health.thinking.brain.checked = { $lane }, 확인: { $age }

journal.window.health.thinking.brain.reason = { $lane }: { $reason }

journal.window.health.thinking.check.progress.runs = 실행: { $completed } / { $total }

journal.window.health.thinking.check.progress.segments = 구간: { $completed } / { $total }

journal.window.health.thinking.check.running = 실행 중: { $agents }

journal.window.health.thinking.last.run.finished = 마지막 실행 완료: { $age }

journal.window.health.thinking.recent.errors = { $quantity ->
    *[other] 최근 오류 { $count }건
}

journal.window.health.thinking.tokens.today = { $quantity ->
    *[other] 오늘 사용한 토큰 { $count }개
}

journal.window.health.visible.text.active.imports = 진행 중인 가져오기

journal.window.health.visible.text.active.runs = 실행 중인 작업

journal.window.health.visible.text.all.services.running = 모든 서비스 실행 중

journal.window.health.visible.text.audio = 오디오

journal.window.health.visible.text.audio.transcription = 오디오 전사

journal.window.health.visible.text.background.analysis = 백그라운드 분석

journal.window.health.visible.text.check.again = 다시 확인

journal.window.health.visible.text.checking.backup.status = 백업 상태 확인 중…

journal.window.health.visible.text.checking.journal.backlog = 저널 밀린 작업 확인 중…

journal.window.health.visible.text.checking.processing = 처리 상태 확인 중…

journal.window.health.visible.text.checking.this.work = 이 작업 확인 중…

journal.window.health.visible.text.checking.what.is.left = 남은 작업 확인 중…

journal.window.health.visible.text.clear = 지우기

journal.window.health.visible.text.clock.skew = 시계 오차

journal.window.health.visible.text.couldn.t.check.thinking.errors.today = 오늘 생각 오류를 확인하지 못했습니다.

journal.window.health.visible.text.default = 기본값

journal.window.health.visible.text.dismiss = 닫기

journal.window.health.visible.text.error = 오류

journal.window.health.visible.text.error.today = 오늘 오류

journal.window.health.visible.text.errors.today = 오늘 오류

journal.window.health.visible.text.everything.is.idle = 모두 활동 없음

journal.window.health.visible.text.finishing.older.recordings.and.day.updates = 이전 구간과 일일 업데이트를 마무리하면 선택한 모델을 사용하므로 제공업체 요금이 추가될 수 있습니다. 오늘 작업이 먼저 처리됩니다.

journal.window.health.visible.text.health = 시스템 상태

journal.window.health.visible.text.hide = ▼ 숨기기

journal.window.health.visible.text.idle = 활동 없음

journal.window.health.visible.text.journal.source = 저널 소스

journal.window.health.visible.text.local.speech.recognition = 로컬 음성 인식

journal.window.health.visible.text.log.file = 로그 파일

journal.window.health.visible.text.log.updates.may.be.delayed = 로그 업데이트가 지연될 수 있습니다

journal.window.health.visible.text.no.matching.recent.errors.yet = 일치하는 최근 오류가 아직 없습니다.

journal.window.health.visible.text.no.recent.errors = 최근 오류 없음

journal.window.health.visible.text.no.recent.errors.variant2 = 최근 오류 없음.

journal.window.health.visible.text.none.since.this.journal.started = 이 저널이 시작된 뒤로 없습니다.

journal.window.health.visible.text.ok = 정상

journal.window.health.visible.text.older.work.is.allowed.to.use = 이전 작업에 선택한 모델을 사용하도록 허용했습니다. 이로 인해 제공업체 요금이 추가될 수 있습니다. 오늘 작업이 먼저 처리됩니다.

journal.window.health.visible.text.on.the.computer.running.your.journal = 내 저널을 실행 중인 컴퓨터:

journal.window.health.visible.text.processing.details = 처리 세부 정보

journal.window.health.visible.text.processing.status.unavailable = 처리 상태를 확인할 수 없습니다.

journal.window.health.visible.text.programs.that.reach.your.journal.without = 내 저널이 시작된 뒤 브라우저 없이 내 저널에 연결한 프로그램입니다. 이 목록은 내 저널이 있는 컴퓨터에 남습니다.

journal.window.health.visible.text.queued.work.status.is.unavailable = 대기 중인 작업 상태를 확인할 수 없습니다.

journal.window.health.visible.text.queues = 대기열

journal.window.health.visible.text.recent.errors = 최근 오류

journal.window.health.visible.text.retry = 다시 시도

journal.window.health.visible.text.retry.failed = 재시도 실패

journal.window.health.visible.text.retry.sent = 재시도 전송됨

journal.window.health.visible.text.retrying = 다시 시도 중…

journal.window.health.visible.text.run.id = 실행 ID

journal.window.health.visible.text.running = 실행 중

journal.window.health.visible.text.saving.your.choice = 선택 내용 저장 중…

journal.window.health.visible.text.scene.analysis = 장면 분석

journal.window.health.visible.text.schedules = 예약

journal.window.health.visible.text.screen = 화면

journal.window.health.visible.text.service.logs = 서비스 로그

journal.window.health.visible.text.service.status.unavailable = 서비스 상태를 확인할 수 없음

journal.window.health.visible.text.services = 서비스

journal.window.health.visible.text.services.need.attention = 서비스 확인 필요

journal.window.health.visible.text.services.retrying = 서비스 다시 시도 중

journal.window.health.visible.text.show = ▶ 보기

journal.window.health.visible.text.some.services.slow.to.respond = 일부 서비스의 응답이 느림

journal.window.health.visible.text.sources.adding.to.your.journal = 내 저널에 추가 중인 소스

journal.window.health.visible.text.stale = 오래됨

journal.window.health.visible.text.status = 상태

journal.window.health.visible.text.system.activity = 시스템 활동

journal.window.health.visible.text.system.vitals = 시스템 주요 상태

journal.window.health.visible.text.taking.in.your.screen = 화면 받는 중

journal.window.health.visible.text.tasks.variant2 = 작업

journal.window.health.visible.text.technical.details = 기술 세부 정보

journal.window.health.visible.text.terminal.sessions = 터미널 세션

journal.window.health.visible.text.the.journal.has.not.finished.checking = 저널이 작업 점검을 아직 끝내지 못했습니다. 진행 상황을 보려면 계속 실행하세요.

journal.window.health.visible.text.the.retry.could.not.be.saved = 재시도를 저장하지 못했습니다. 다시 시도하세요.

journal.window.health.visible.text.thinking = 생각

journal.window.health.visible.text.this.list.could.not.be.read = 이 목록을 읽지 못했습니다. 잠시 후 다시 시도하세요.

journal.window.health.visible.text.this.work.could.not.be.retried = 이 작업을 다시 시도하지 못했습니다.

journal.window.health.visible.text.try.again = 다시 시도

journal.window.health.visible.text.unavailable = 사용할 수 없음

journal.window.health.visible.text.unknown = 알 수 없음

journal.window.health.visible.text.unnamed.device = 이름 없는 기기

journal.window.health.visible.text.updates.are.slow = 업데이트가 느림

journal.window.health.visible.text.view.logs = 로그 보기

journal.window.health.visible.text.waiting = 대기 중…

journal.window.health.visible.text.waiting.for.live.updates = 실시간 업데이트 대기 중

journal.window.health.visible.text.warning = 경고

journal.window.health.visible.text.what.s.going.into.your.journal = 내 저널에 들어오는 항목

journal.window.health.visible.text.your.choice.could.not.be.saved = 선택한 내용을 저장하지 못했습니다. 다시 시도하세요.

journal.window.health.visible.text.your.choice.could.not.be.saved.variant2 = 선택한 내용을 저장하지 못했습니다. 다시 시도하세요.

journal.window.health.visible.text.your.devices = 내 기기

journal.window.health.visible.text.your.request.is.saved = 요청이 저장되었습니다.

journal.window.health.vitals.connection.quiet.since = { $duration } 동안 업데이트 없음

journal.window.health.vitals.connection.updated = 업데이트: { $age }

journal.window.health.vitals.health.accessible = 시스템 상태: { $status }

journal.window.health.vitals.heartbeat.stopped = { $quantity ->
    *[other] { $warning_start }저널 실행 { $count }건에서 연락이 끊김:{ $warning_end }{ $runs_start } { $run_names }{ $runs_end }
}

journal.window.health.vitals.heartbeat.warning = { $quantity ->
    *[other] 경고, 저널 실행 { $count }건에서 연락이 끊김
}

journal.window.health.vitals.queues.accessible = 대기열: { $status }

journal.window.health.vitals.schedules.accessible = 예약: { $status }

journal.window.health.vitals.schedules.count = { $quantity ->
    *[other] 예약됨 { $count }건
}

journal.window.health.vitals.service.active = { $service }: 활성

journal.window.health.vitals.service.crashed = { $service }: 비정상 종료됨

journal.window.health.vitals.service.retrying = { $service }: 다시 시도 중

journal.window.health.vitals.service.retrying.label = { $service } (다시 시도 중)

journal.window.health.vitals.services.accessible = 서비스: { $status }

journal.window.health.vitals.services.active = { $quantity ->
    *[other] 활성 { $count }개
}

journal.window.health.vitals.services.attention = { $quantity ->
    *[other] 확인 필요 { $count }개
}

journal.window.health.vitals.services.retrying = { $quantity ->
    *[other] 다시 시도 중 { $count }개
}

journal.window.health.vitals.status.accessible = 상태: { $status }

journal.window.health.vitals.tasks.accessible = 작업: { $status }

journal.window.health.vitals.tasks.active = { $quantity ->
    *[other] 활성 { $count }개
}

journal.window.health.vitals.thinking.accessible = 생각: { $status }

journal.window.health.vitals.thinking.running = { $quantity ->
    *[other] 실행 중 { $count }개
}

journal.window.health.window.explanation.analysis.has.failed.repeatedly = 분석에 반복해서 실패했습니다.

journal.window.health.window.explanation.choose.a.model.in.thinking.before = 이 작업을 실행하기 전에 생각 페이지에서 모델을 선택하세요.

journal.window.health.window.explanation.error.services.need.attention = 오류, 서비스 확인 필요

journal.window.health.window.explanation.in.under.a.minute = 1분 이내

journal.window.health.window.explanation.last.added.from.future = 마지막 추가 시각이 미래임

journal.window.health.window.explanation.last.seen.from.future = 마지막 확인 시각이 미래임

journal.window.health.window.explanation.network.error.loading.log.file = 로그 파일을 불러오는 중 네트워크 오류

journal.window.health.window.explanation.no.older.history.to.check = 확인할 이전 내역 없음

journal.window.health.window.explanation.older.history.is.still.catching.up = 이전 내역은 아직 밀린 작업 처리 중

journal.window.health.window.explanation.ran.into.a.problem = 문제가 발생함

journal.window.health.window.explanation.reload.to.try.again = 다시 시도하려면 새로 고치세요.

journal.window.health.window.explanation.the.model.repeatedly.returned.an.unusable = 모델이 사용할 수 없는 결과를 반복해서 반환했습니다.

journal.window.health.window.explanation.the.recording.could.not.be.read = 녹음·녹화 파일을 읽지 못했습니다. 다시 시도하기 전에 소스를 교체하세요.

journal.window.health.window.explanation.the.recording.has.no.audio.stream = 녹음·녹화 파일에 오디오 스트림이 없습니다.

journal.window.health.window.explanation.this.processing.step.has.been.set = 이 처리 단계는 따로 두었습니다.

journal.window.health.window.explanation.this.recording.exceeds.the.audio.processing = 이 녹음 파일은 이 기기의 오디오 처리 한도를 초과합니다. 원본은 보관됩니다. 더 짧은 녹음 파일을 사용하거나, 오디오 트랙을 줄이거나, 컴퓨터에서 처리하세요.

journal.window.health.window.explanation.this.recording.is.larger.than.the = 이 녹음 파일은 이 기기의 16 MiB 한도를 초과합니다. 원본은 보관됩니다. 더 작은 녹음 파일을 사용하거나 컴퓨터에서 처리하세요.

journal.window.health.window.explanation.waiting.before.another.attempt = 다시 시도하기 전에 대기 중입니다.

journal.window.health.window.explanation.waiting.for.permission.to.process.older = 이전 작업을 처리할 권한을 기다리고 있습니다.

journal.window.health.window.explanation.waiting.for.the.recordings.on.this = 이날의 구간을 기다리고 있습니다.

journal.window.health.window.explanation.your.requests.and.yesterday = 내 요청과 어제

journal.window.health.work.allow.confirm.body.counted = { $recording_quantity ->
    *[other] 선택한 모델을 사용하여 이전 구간 { $recordings }개와 일일 정리 글 { $output_quantity ->
        *[other] { $day_outputs }편
    }을 처리합니다. 제공업체 요금이 추가될 수 있습니다. 오늘 작업이 먼저 처리됩니다. 다시 묻지 않습니다.
}

journal.window.health.work.allow.confirm.body.generic = 선택한 모델을 사용하여 이전 구간과 일일 정리 글을 처리합니다. 제공업체 요금이 추가될 수 있습니다. 오늘 작업이 먼저 처리됩니다. 다시 묻지 않습니다.

journal.window.health.work.allow.confirm.cancel = 계속 대기

journal.window.health.work.allow.confirm.title = 선택한 모델로 이전 작업을 처리하시겠습니까?

journal.window.health.work.backfill.heading = 가져오기 및 이전 내역

journal.window.health.work.backfill.pause = 일시 중지

journal.window.health.work.backfill.paused = { $quantity ->
    *[other] 항목 { $total }개 중 { $done }개에서 일시 중지됨. 최근 날짜는 계속 처리됩니다.
}

journal.window.health.work.backfill.paused.empty = 일시 중지됨. 최근 날짜는 계속 처리됩니다.

journal.window.health.work.backfill.progress = { $quantity ->
    *[other] 항목 { $total }개 중 { $done }개 완료. 최근 날짜가 먼저 처리됩니다.
}

journal.window.health.work.backfill.resume = 재개

journal.window.health.work.backfill.wait.battery = 내 저널을 실행 중인 컴퓨터가 배터리로 작동 중이어서 처리가 일시 중지되었습니다.

journal.window.health.work.backfill.wait.daily = 일부 항목이 해당 날짜의 정리 글을 기다리고 있습니다.

journal.window.health.work.backfill.wait.email = 이메일이 동기화될 때 내 저널이 이전 이메일 대화의 파일을 확인합니다.

journal.window.health.work.backfill.wait.emailaction = 확인이 필요한 내용을 보려면 이메일 소스를 여세요.

journal.window.health.work.backfill.wait.model = 처리를 계속하려면 생각 페이지에서 모델을 선택하세요.

journal.window.health.work.backfill.wait.offhours = 이전 항목이 활동이 적은 시간의 처리를 기다리고 있습니다.

journal.window.health.work.backfill.wait.restore = 내 저널의 복원이 끝날 때까지 처리를 기다리고 있습니다.

journal.window.health.work.backfill.wait.retry = 내 저널이 잠시 뒤 일부 항목을 다시 시도합니다.

journal.window.health.work.backfill.wait.schedule = 내 저널이 이전 항목을 처리할 수 있는 시간을 선택하세요.

journal.window.health.work.backfill.wait.sleep = 내 저널을 실행 중인 컴퓨터가 깨어날 때까지 처리를 기다리고 있습니다.

journal.window.health.work.backfill.wait.unreadable = 내 저널이 처리 설정을 읽지 못했습니다.

journal.window.health.work.band.activities = { $quantity ->
    *[other] 활동 { $count }개 남음
}

journal.window.health.work.band.owner.requests = { $quantity ->
    *[other] 하루 다시 처리 요청 { $count }건
}

journal.window.health.work.band.paused = 일시 중지됨

journal.window.health.work.band.permission = { $quantity ->
    *[other] 권한 대기 중 { $count }건
}

journal.window.health.work.band.progress = { $recordings_ready_quantity ->
    *[other] { $band }: 준비된 구간 { $recordings_ready }개, { $recordings_left_quantity ->
        *[other] { $recordings_left }개 남음
    }; 준비된 일일 결과물 { $outputs_ready_quantity ->
        *[other] { $outputs_ready }개
    }, { $outputs_left_quantity ->
        *[other] { $outputs_left }개 남음
    }.
}

journal.window.health.work.band.progress.details = { $recordings_ready_quantity ->
    *[other] { $band }: 준비된 구간 { $recordings_ready }개, { $recordings_left_quantity ->
        *[other] { $recordings_left }개 남음
    }; 준비된 일일 결과물 { $outputs_ready_quantity ->
        *[other] { $outputs_ready }개
    }, { $outputs_left_quantity ->
        *[other] { $outputs_left }개 남음
    }; { $details }.
}

journal.window.health.work.band.recordings = { $quantity ->
    *[other] 구간 대기 중 { $count }건
}

journal.window.health.work.done = 내 저널은 { $day }부터 밀린 항목이 없습니다.

journal.window.health.work.done.aside = 아래의 따로 둔 항목을 제외하면 내 저널은 { $day }부터 밀린 항목이 없습니다.

journal.window.health.work.hold.allow.older.work = 이전 작업 허용 →

journal.window.health.work.hold.backfill.consolidation.failed = 일부 업데이트를 마치지 못했습니다.

journal.window.health.work.hold.backfill.consolidation.label = 이전 내역 개체

journal.window.health.work.hold.backfill.consolidation.unreadable = 업데이트 상태를 읽지 못했습니다.

journal.window.health.work.hold.day.count = { $quantity ->
    *[other] { $day }: 단계 { $count }개가 끝나지 않았습니다.
}

journal.window.health.work.hold.day.steps = { $quantity ->
    *[other] { $day }: 단계 { $count }개가 끝나지 않았습니다({ $steps }).
}

journal.window.health.work.hold.files.aside = { $quantity ->
    *[other] { $days_quantity ->
        *[other] { $days }일 치 파일 { $count }개는 처리할 수 없으며, 다시 시도해도 해결되지 않습니다.
    }
}

journal.window.health.work.hold.open.transcripts = 기억에서 열기

journal.window.health.work.hold.page = { $pages }페이지 중 { $page }페이지

journal.window.health.work.hold.reason = { $item }: { $reason }

journal.window.health.work.hold.reason.count = { $quantity ->
    *[other] { $item } · 항목 { $count }개: { $reason }
}

journal.window.health.work.hold.retry.all.body = { $quantity ->
    *[other] 따로 둔 항목 { $count }개를 다시 시도합니다. 여전히 실행할 수 없는 항목은 따로 둔 상태로 남습니다.
}

journal.window.health.work.hold.retry.all.cancel = 따로 둔 채 유지

journal.window.health.work.hold.retry.all.charge = 실행되는 항목마다 제공업체 요금이 부과될 수 있습니다.

journal.window.health.work.hold.retry.all.confirm = { $quantity ->
    *[other] { $count }개 다시 시도
}

journal.window.health.work.hold.retry.all.open = { $quantity ->
    *[other] { $count }개 다시 시도
}

journal.window.health.work.hold.retry.all.progress = { $quantity ->
    *[other] { $total }개 중 { $done }개 확인 중…
}

journal.window.health.work.hold.retry.all.result = { $total_quantity ->
    *[other] { $saved_quantity ->
        *[other] 다시 시도하도록 { $total }개 중 { $saved }개 저장됨.
    }
}

journal.window.health.work.hold.see.what.went.wrong = 무엇이 잘못되었는지 보기 →

journal.window.health.work.hold.silent.files = { $quantity ->
    *[other] { $day }: 오디오 트랙이 없는 파일 { $count }개. 다시 시도해도 해결되지 않습니다.
}

journal.window.health.work.hold.stale = 따로 둔 작업의 마지막 확인: { $checked_at }. 상태를 다시 확인하고 있습니다.

journal.window.health.work.hold.summary.all = { $quantity ->
    *[other] 내 저널 전체에서 보류 중인 항목 { $total }개.
}

journal.window.health.work.hold.summary.aside = { $quantity ->
    *[other] 내 저널 전체에서 따로 둔 항목 { $total }개.
}

journal.window.health.work.hold.summary.retryable = { $total_quantity ->
    *[other] 내 저널 전체에서 따로 둔 항목 { $total }개 · 다시 시도 가능: { $retryable }개.
}

journal.window.health.work.hold.tasks.current = { $quantity ->
    *[other] { $scope }: 안전 확인을 위해 보류된 작업 { $count }건.
}

journal.window.health.work.hold.tasks.last.check = { $quantity ->
    *[other] { $scope }: 마지막 확인 당시 보류된 작업 { $count }건.
}

journal.window.health.work.hold.unavailable = 대기 중인 작업 상태를 확인할 수 없습니다. 마지막 확인 상태: { $checked_at }.

journal.window.health.work.hold.unreadable.files = { $quantity ->
    *[other] { $day }: 읽지 못한 파일 { $count }개. 다시 시도해도 해결되지 않습니다.
}

journal.window.health.work.inspection.complete = { $quantity ->
    *[other] { $checked_quantity ->
        *[other] 총 { $total }일 중 { $checked }일
    } 확인됨 ({ $range }). 전체 저널을 점검했습니다.
}

journal.window.health.work.inspection.incomplete = { $quantity ->
    *[other] { $checked_quantity ->
        *[other] 총 { $total }일 중 { $checked }일
    } 확인됨 ({ $range }). 점검이 완료되지 않았습니다.
}

journal.window.health.work.inspection.incomplete.days = { $quantity ->
    *[other] 총 { $total }일 중 { $checked }일 확인됨 ({ $range }).
}

journal.window.health.work.inspection.stale = { $quantity ->
    *[other] { $checked_quantity ->
        *[other] 총 { $total }일 중 { $checked }일
    } 확인됨 ({ $range }). 마지막 확인 진행 상황: { $checked_at }.
}

journal.window.health.work.inspection.unreadable = { $quantity ->
    *[other] 총 { $total }일 중 { $checked }일 확인됨 ({ $range }). { $unreadable_quantity ->
        *[other] 읽지 못한 항목 { $unreadable }개.
    }
}

journal.window.health.work.retry.wait = 생각 작업이 여러 번 실패했습니다. 다시 시도하기 전에 내 저널이 몇 분 동안 기다리고 있습니다.

journal.window.health.work.unchecked.days = 확인하지 못한 날짜: { $days }.

journal.window.health.work.unchecked.more = { $quantity ->
    *[other] 확인하지 못한 날짜: { $days } 외 { $count }일.
}

journal.window.home.accessible.name.days.of.the.week = 요일

journal.window.home.accessible.name.originals.pages = 원본 페이지

journal.window.home.accessible.name.which.day = 날짜 선택

journal.window.home.account.tab.today = 오늘

journal.window.home.account.tab.yesterday = 어제

journal.window.home.action.all.of.todays.activities = 오늘 활동 모두 보기 →

journal.window.home.action.all.of.yesterdays.activities = 어제 활동 모두 보기

journal.window.home.action.check.status = 상태 확인

journal.window.home.action.copy = 복사

journal.window.home.action.how.this.was.written = 작성 과정 보기 →

journal.window.home.action.open.experiences = 경험 열기

journal.window.home.action.open.it = 열기 →

journal.window.home.action.open.your.week = 내 한 주 열기 →

journal.window.home.action.see.health = 시스템 상태 보기 →

journal.window.home.action.see.status = 상태 보기 →

journal.window.home.action.see.the.run = 실행 보기 →

journal.window.home.action.undo = 실행 취소

journal.window.home.action.what.it.fixes = 수정 내용 ↗

journal.window.home.activity.source.browser = 내 브라우저에서

journal.window.home.activity.source.browser.named = 내 브라우저에서 ({ $device })

journal.window.home.activity.source.computer = 내 컴퓨터에서

journal.window.home.activity.source.computer.named = 내 컴퓨터에서 ({ $device })

journal.window.home.activity.source.ipad = 내 ipad에서

journal.window.home.activity.source.ipad.named = 내 ipad에서 ({ $device })

journal.window.home.activity.source.iphone = 내 iphone에서

journal.window.home.activity.source.iphone.named = 내 iphone에서 ({ $device })

journal.window.home.activity.source.mac = 내 mac에서

journal.window.home.activity.source.mac.named = 내 mac에서 ({ $device })

journal.window.home.activity.source.phone = 내 휴대전화에서

journal.window.home.activity.source.phone.named = 내 휴대전화에서 ({ $device })

journal.window.home.activity.source.phrase = 내{ $slot1 }{ $kind }에서

journal.window.home.activity.source.phrase.named = 내{ $slot1 }{ $kind }에서{ $slot2 }({ $device })

journal.window.home.activity.source.tablet = 내 태블릿에서

journal.window.home.activity.source.tablet.named = 내 태블릿에서 ({ $device })

journal.window.home.activity.source.terminal = 내 터미널에서

journal.window.home.activity.source.terminal.named = 내 터미널에서 ({ $device })

journal.window.home.activity.source.watch = 내 워치에서

journal.window.home.activity.source.watch.named = 내 워치에서 ({ $device })

journal.window.home.activity.title.fallback = 제목 없는 활동

journal.window.home.attention.agent.errors.count = { $quantity ->
    *[other] 오늘 에이전트 오류 { $count }건. 무슨 일이 있었는지 물어보세요
}

journal.window.home.attention.heading = 확인 대기 중

journal.window.home.attention.import.complete = 가져오기 완료.

journal.window.home.body.account.mindfulness = 마음 챙기기

journal.window.home.body.account.sleep = 수면

journal.window.home.body.activity.line = { $arrangement ->
   *[untimed-no-distance-no-source-intact] { $activity }.
    [untimed-no-distance-no-source-part-removed] { $activity }, 일부 제거됨.
    [untimed-no-distance-logged-intact] 직접 입력한 { $activity }.
    [untimed-no-distance-logged-part-removed] 직접 입력한 { $activity }, 일부 제거됨.
    [untimed-no-distance-recorded-intact] { $source_names }에서 가져온 { $activity }.
    [untimed-no-distance-recorded-part-removed] { $source_names }에서 가져온 { $activity }, 일부 제거됨.
    [untimed-distance-no-source-intact] { $activity }, { $distance }.
    [untimed-distance-no-source-part-removed] { $activity }, { $distance }, 일부 제거됨.
    [untimed-distance-logged-intact] 직접 입력한 { $activity }, { $distance }.
    [untimed-distance-logged-part-removed] 직접 입력한 { $activity }, { $distance }, 일부 제거됨.
    [untimed-distance-recorded-intact] { $source_names }에서 가져온 { $activity }, { $distance }.
    [untimed-distance-recorded-part-removed] { $source_names }에서 가져온 { $activity }, { $distance }, 일부 제거됨.
    [start-no-distance-no-source-intact] { $started_at }부터 한 { $activity }.
    [start-no-distance-no-source-part-removed] { $started_at }부터 한 { $activity }, 일부 제거됨.
    [start-no-distance-logged-intact] 직접 입력한 { $activity }, { $started_at }부터.
    [start-no-distance-logged-part-removed] 직접 입력한 { $activity }, { $started_at }부터, 일부 제거됨.
    [start-no-distance-recorded-intact] { $source_names }에서 가져온 { $activity }, { $started_at }부터.
    [start-no-distance-recorded-part-removed] { $source_names }에서 가져온 { $activity }, { $started_at }부터, 일부 제거됨.
    [start-distance-no-source-intact] { $started_at }부터 한 { $activity }, { $distance }.
    [start-distance-no-source-part-removed] { $started_at }부터 한 { $activity }, { $distance }, 일부 제거됨.
    [start-distance-logged-intact] 직접 입력한 { $activity }, { $started_at }부터, { $distance }.
    [start-distance-logged-part-removed] 직접 입력한 { $activity }, { $started_at }부터, { $distance }, 일부 제거됨.
    [start-distance-recorded-intact] { $source_names }에서 가져온 { $activity }, { $started_at }부터, { $distance }.
    [start-distance-recorded-part-removed] { $source_names }에서 가져온 { $activity }, { $started_at }부터, { $distance }, 일부 제거됨.
    [range-no-distance-no-source-intact] { $activity }, { $started_at }부터 { $ended_at }까지.
    [range-no-distance-no-source-part-removed] { $activity }, { $started_at }부터 { $ended_at }까지, 일부 제거됨.
    [range-no-distance-logged-intact] 직접 입력한 { $activity }, { $started_at }부터 { $ended_at }까지.
    [range-no-distance-logged-part-removed] 직접 입력한 { $activity }, { $started_at }부터 { $ended_at }까지, 일부 제거됨.
    [range-no-distance-recorded-intact] { $source_names }에서 가져온 { $activity }, { $started_at }부터 { $ended_at }까지.
    [range-no-distance-recorded-part-removed] { $source_names }에서 가져온 { $activity }, { $started_at }부터 { $ended_at }까지, 일부 제거됨.
    [range-distance-no-source-intact] { $activity }, { $started_at }부터 { $ended_at }까지, { $distance }.
    [range-distance-no-source-part-removed] { $activity }, { $started_at }부터 { $ended_at }까지, { $distance }, 일부 제거됨.
    [range-distance-logged-intact] 직접 입력한 { $activity }, { $started_at }부터 { $ended_at }까지, { $distance }.
    [range-distance-logged-part-removed] 직접 입력한 { $activity }, { $started_at }부터 { $ended_at }까지, { $distance }, 일부 제거됨.
    [range-distance-recorded-intact] { $source_names }에서 가져온 { $activity }, { $started_at }부터 { $ended_at }까지, { $distance }.
    [range-distance-recorded-part-removed] { $source_names }에서 가져온 { $activity }, { $started_at }부터 { $ended_at }까지, { $distance }, 일부 제거됨.
}

journal.window.home.body.sources.and = { $start }{ $slot1 }및{ $slot2 }{ $last }

journal.window.home.body.time.with.day = { $day }{ $slot1 }·{ $slot2 }{ $time }

journal.window.home.briefing.expected.time = 어제 내용은 보통 오전 10시까지 정리됩니다.

journal.window.home.briefing.late.hour.count = { $quantity ->
    *[other] { $hours }시간 늦었습니다.
}

journal.window.home.briefing.written.timestamp = 작성 시각: { $written_at }

journal.window.home.button.label.show.all = 모두 보기 →

journal.window.home.button.label.try.again = 다시 시도

journal.window.home.connections.events.count = { $quantity ->
    *[other] 일정 { $count }개
}

journal.window.home.connections.evidence.transcription = 전사문: "{ $label }"

journal.window.home.connections.horizon.day = 같은 장소에서 보낸 시간의 연관성은 { $day }까지만 거슬러 올라갑니다.

journal.window.home.connections.horizon.earlier.days = { $quantity ->
    *[other] 그 이전의 { $earlier_days }일은 내 저널에 남아 있지만, 해당 연관성은 아직 만들어지지 않았습니다.
}

journal.window.home.connections.mentions.count = { $quantity ->
    *[other] 내 저널에서 언급된 이름 { $count }개
}

journal.window.home.connections.moments.count = { $quantity ->
    *[other] 순간 { $count }개
}

journal.window.home.connections.moments.recent.count = { $quantity ->
    *[other] 순간 { $count }개 · 최근: { $day }
}

journal.window.home.device.last.added.day = { $quantity ->
    *[other] { $name } 기기의 solstone 앱이 { $count }일 전에 내 저널에 마지막으로 추가했습니다.
}

journal.window.home.device.last.added.hour = { $quantity ->
    *[other] { $name } 기기의 solstone 앱이 { $count }시간 전에 내 저널에 마지막으로 추가했습니다.
}

journal.window.home.device.last.added.minute = { $quantity ->
    *[other] { $name } 기기의 solstone 앱이 { $count }분 전에 내 저널에 마지막으로 추가했습니다.
}

journal.window.home.device.last.added.month = { $quantity ->
    *[other] { $name } 기기의 solstone 앱이 { $count }개월 전에 내 저널에 마지막으로 추가했습니다.
}

journal.window.home.device.last.added.second = { $quantity ->
    *[other] { $name } 기기의 solstone 앱이 { $count }초 전에 내 저널에 마지막으로 추가했습니다.
}

journal.window.home.device.last.added.week = { $quantity ->
    *[other] { $name } 기기의 solstone 앱이 { $count }주 전에 내 저널에 마지막으로 추가했습니다.
}

journal.window.home.device.paired = { $name } 기기의{ $slot1 }solstone 앱이{ $slot2 }페어링되었습니다.

journal.window.home.device.paired.awaiting = { $name } 기기의{ $slot1 }solstone 앱이{ $slot2 }페어링되었습니다. 앱에 공유한 내용은 약 5분마다 내 저널에 도착합니다.

journal.window.home.disclosure.label.what.this.summary.covers = 이 요약에 포함된 내용

journal.window.home.download.speech.progress = 음성 인식 모델 다운로드 중 · { $total_gb } GB 중 { $downloaded_gb } GB

journal.window.home.download.thinking.progress = 로컬 모델 다운로드 중 · { $total_gb } GB 중 { $downloaded_gb } GB

journal.window.home.first.segment.arrived = { $time }의 첫 구간이{ $slot1 }도착했습니다.

journal.window.home.first.segment.pending = { $time }의 첫 구간이{ $slot1 }도착했습니다. 생각 기능이 아직 읽지 못했습니다.

journal.window.home.first.segment.read = { $time }의 첫 구간이{ $slot1 }도착했고, 생각 기능이 읽었습니다.

journal.window.home.health.age.just.now = 방금

journal.window.home.health.attention.count = { $quantity ->
    *[other] 확인 필요한 항목 { $count }건
}

journal.window.home.health.awaiting.first.headline = 내 기기 중 한 대의 solstone 앱이 아직 내 저널에 아무것도 추가하지 않았습니다.

journal.window.home.health.backlog.day.needs.help = 확인이 필요한 저널 날짜가 있습니다.

journal.window.home.health.device.age = { $device } ({ $age })

journal.window.home.health.device.setup = 설정하기 →

journal.window.home.health.device.sources = { $device } ({ $sources })

journal.window.home.health.devices.view = 기기 보기 →

journal.window.home.health.empty.registry.headline = 아직 solstone 앱을 실행 중인 기기가 없습니다. 기기를 설정해서 내 저널을 시작하세요.

journal.window.home.health.no.eligible.headline = 지금 내 저널에 추가하도록 설정된 solstone 앱이 있는 기기가 없습니다.

journal.window.home.health.not.yet.active.headline = solstone 앱이 내 저널에 추가하고 있습니다.

journal.window.home.health.quiet.devices = { $quantity ->
    *[other] 기기 { $count }대가 최근에 내 저널에 추가하지 않았습니다: { $devices }.
}

journal.window.home.health.quiet.elapsed.day = { $quantity ->
    *[other] { $device } 기기가 { $count }일 동안 내 저널에 추가하지 않았습니다.
}

journal.window.home.health.quiet.elapsed.hour = { $quantity ->
    *[other] { $device } 기기가 { $count }시간 동안 내 저널에 추가하지 않았습니다.
}

journal.window.home.health.quiet.elapsed.just.now = { $device } 기기가 방금 내 저널에 추가했습니다.

journal.window.home.health.quiet.elapsed.minute = { $quantity ->
    *[other] { $device } 기기가 { $count }분 동안 내 저널에 추가하지 않았습니다.
}

journal.window.home.health.quiet.elapsed.month = { $quantity ->
    *[other] { $device } 기기가 { $count }개월 동안 내 저널에 추가하지 않았습니다.
}

journal.window.home.health.quiet.elapsed.second = { $quantity ->
    *[other] { $device } 기기가 { $count }초 동안 내 저널에 추가하지 않았습니다.
}

journal.window.home.health.quiet.elapsed.week = { $quantity ->
    *[other] { $device } 기기가 { $count }주 동안 내 저널에 추가하지 않았습니다.
}

journal.window.home.health.quiet.one.unknown = { $device } 기기가{ $slot1 }최근에 내 저널에 추가하지 않았습니다.

journal.window.home.health.ready = 모두 정상 작동 중

journal.window.home.health.residue.headline = 지금은 확인이 필요한 항목이 없습니다.

journal.window.home.health.unavailable.headline = 지금은 내 기기 상태를 알 수 없습니다.

journal.window.home.health.unnamed.idle.issue = 내 기기 중 한 대의 solstone 앱이 최근에 내 저널에 아무것도 추가하지 않았습니다.

journal.window.home.health.upload.devices = { $quantity ->
    *[other] 내 저널이 기기 { $count }대에서 온 업로드를 받지 못했습니다: { $devices }.
}

journal.window.home.held.activity.safety.check = 활동 처리가 안전 확인을 위해 보류 중입니다.

journal.window.home.held.all.safety.check = 대기 중인 작업이 모두 안전 확인을 위해 보류 중입니다.

journal.window.home.held.daily.safety.check = 일일 처리가 안전 확인을 위해 보류 중입니다.

journal.window.home.held.flush.safety.check = 활동 마무리가 안전 확인을 위해 보류 중입니다.

journal.window.home.held.queued.safety.check = 대기 중인 처리가 안전 확인을 위해 보류 중입니다.

journal.window.home.held.search.safety.check = 검색 업데이트가 안전 확인을 위해 보류 중입니다.

journal.window.home.held.segment.safety.check = 구간 처리가 안전 확인을 위해 보류 중입니다.

journal.window.home.held.weekly.safety.check = 주간 회고가 안전 확인을 위해 보류 중입니다.

journal.window.home.integrity.incomplete.days = { $quantity ->
    *[other] 총 { $total }일 중 { $checked }일에서 무결성 검사가 멈췄습니다.
}

journal.window.home.integrity.incomplete.unreadable = { $quantity ->
    *[other] 무결성 검사 중 { $count }일을 읽지 못했습니다.
}

journal.window.home.integrity.issue.checksum.mismatch = { $quantity ->
    *[other] 디스크의 원본 파일 { $count }개가 변경되었습니다.
}

journal.window.home.integrity.issue.damaged.core = { $quantity ->
    *[other] 저널 항목 파일 { $count }개를 읽지 못했습니다.
}

journal.window.home.integrity.issue.damaged.transcript = { $quantity ->
    *[other] 저장된 전사문 또는 로그 파일 { $count }개에 손상된 줄이 있습니다.
}

journal.window.home.integrity.issue.heal.recurrence = 이번 주에 내 저널이 두 번 이상 스스로 복구해야 했습니다.

journal.window.home.integrity.issue.low.disk = 내 저널이 있는 드라이브의 남은 공간이 부족합니다.

journal.window.home.integrity.issue.missing.original = { $quantity ->
    *[other] 구간 { $count }개에 삭제 기록 없이 원본 파일이 없습니다.
}

journal.window.home.integrity.issue.quarantined.ingest = { $quantity ->
    *[other] 수신 파일 { $count }개를 따로 두었습니다.
}

journal.window.home.integrity.issue.search = 검색 업데이트를 끝내지 못했습니다.

journal.window.home.integrity.issue.search.check.overdue = 일일 검색 확인이 최근에 끝나지 않았습니다.

journal.window.home.integrity.issue.search.edges.failed = 검색용 연관성 업데이트를 끝내지 못했습니다.

journal.window.home.integrity.issue.search.newer.generation = 검색을 업데이트하려면 더 새로운 버전의 저널이 필요합니다.

journal.window.home.integrity.issue.search.prune.guarded = 삭제된 날짜의 항목이 검색에 아직 남아 있습니다.

journal.window.home.integrity.issue.search.repeated.rebuild = 이번 주에 검색을 두 번 이상 다시 만들어야 했습니다.

journal.window.home.integrity.issue.zero.byte = { $quantity ->
    *[other] 디스크의 원본 파일 { $count }개가 비어 있습니다.
}

journal.window.home.integrity.not.checked.yet = 아직 실행된 무결성 검사가 없습니다.

journal.window.home.integrity.unavailable = 최근 무결성 검사를 읽지 못했습니다.

journal.window.home.languages.pilot.hosted.unavailable.action = 생각 페이지 열기

journal.window.home.languages.pilot.hosted.unavailable.body = 내 저널이 있는 컴퓨터에서 { $language } 시범 언어를 사용할 수 있습니다. { $language } 언어로 설정된 오디오는 내 저널에 대기하며 외부로 전송되지 않습니다. 시범 언어를 시험해 보려면 생각 페이지에서 오디오 전사를 내 저널이 있는 컴퓨터로 전환하세요.

journal.window.home.languages.pilot.hosted.unavailable.heading = 기밀 컴퓨팅에서는 { $language } 음성을 지원하지 않습니다

journal.window.home.languages.pilot.hosted.unavailable.tell = 잘 작동하는 점과 그렇지 않은 점 모두 듣고 싶습니다. 언제든 지원 화면의 "보고서 만들기"로 알려 주세요.

journal.window.home.languages.pilot.local.action = 전사 설정 열기

journal.window.home.languages.pilot.local.body.model.only = 이제 내 저널이 있는 컴퓨터에서 { $language } 음성 전사를 시범 언어로 시험해 볼 수 있습니다. 아직 설치되어 있지 않고 자동 다운로드가 허용되어 있으면, 내 저널이 있는 컴퓨터가 { $language } 언어로 설정된 대기 중인 녹음 파일이나 새 녹음 파일에 쓸 음성 인식 모델 파일 약 { $model_size } 및 로컬 음성 인식 보조 프로그램을 다운로드합니다. 기밀 컴퓨팅에서는 { $language } 음성을 전사하지 않습니다.

journal.window.home.languages.pilot.local.body.no.estimate = 이제 내 저널이 있는 컴퓨터에서 { $language } 음성 전사를 시범 언어로 시험해 볼 수 있습니다. 내 저널이 있는 컴퓨터에서 음성 인식 파일을 다운로드해야 하는지 전사 설정에서 확인하세요. 기밀 컴퓨팅에서는 { $language } 음성을 전사하지 않습니다.

journal.window.home.languages.pilot.local.body.total = 이제 내 저널이 있는 컴퓨터에서 { $language } 음성 전사를 시범 언어로 시험해 볼 수 있습니다. 아직 설치되어 있지 않고 자동 다운로드가 허용되어 있으면, 내 저널이 있는 컴퓨터가 { $language } 언어로 설정된 대기 중인 녹음 파일이나 새 녹음 파일용으로 약 { $total_size }의 음성 인식 파일을 다운로드합니다. 기밀 컴퓨팅에서는 { $language } 음성을 전사하지 않습니다.

journal.window.home.languages.pilot.local.body.zero.extra = 이제 내 저널이 있는 컴퓨터에서 { $language } 음성 전사를 시범 언어로 시험해 볼 수 있습니다. { $language } 언어는 이미 있는 음성 인식 파일을 사용하므로 추가 다운로드가 없습니다. 기밀 컴퓨팅에서는 { $language } 음성을 전사하지 않습니다.

journal.window.home.languages.pilot.local.heading = 내 저널이 있는 컴퓨터에서 { $language } 음성 인식을 시험해 볼 수 있습니다

journal.window.home.languages.pilot.local.tell = 잘 작동하는 점과 그렇지 않은 점 모두 듣고 싶습니다. 언제든 지원 화면의 "보고서 만들기"로 알려 주세요.

journal.window.home.languages.unsupported.body = { $language } 지원을 소중하게 생각하며 완전한 지원을 위해 작업하고 있습니다. 여기의 버튼과 메뉴는 내 저널의 언어 설정에 따라 바뀌지 않습니다. 저널 앱에서 이 화면을 열거나 linux에서 "solstone journal open" 명령을 실행해 열면 컴퓨터의 언어를 따릅니다. { $language } 음성을 텍스트로 변환하는 기능은 아직 준비되지 않았으므로 해당 전사문은 읽을 수 없습니다.

journal.window.home.languages.unsupported.heading = solstone, 이제 { $language }도 지원합니다

journal.window.home.languages.unsupported.tell = 잘 작동하는 점과 그렇지 않은 점 모두 듣고 싶습니다. 언제든 지원 화면의 "보고서 만들기"로 알려 주세요.

journal.window.home.languages.waits.body = { $language } 지원을 소중하게 생각하며 완전한 지원을 위해 작업하고 있습니다. 여기의 버튼과 메뉴는 내 저널의 언어 설정에 따라 바뀌지 않습니다. 저널 앱에서 이 화면을 열거나 linux에서 "solstone journal open" 명령을 실행해 열면 컴퓨터의 언어를 따릅니다. { $language } 음성을 텍스트로 변환하는 기능은 아직 준비되지 않았으므로 새 녹음 파일은 내 저널에서 대기합니다. 이 기능이 내 저널에서 준비되면 녹음 파일은 자동으로 전사됩니다.

journal.window.home.link.label.all.connections = 모든 연관성 →

journal.window.home.link.label.cancel.on.the.thinking.page = 생각 페이지에서 취소 →

journal.window.home.link.label.check.journal.status = 저널 상태 확인 →

journal.window.home.link.label.check.system.health = 시스템 상태 확인 →

journal.window.home.link.label.health = 시스템 상태 →

journal.window.home.link.label.name.voices.in.speakers = 화자 페이지에서 목소리 이름 지정 →

journal.window.home.link.label.other.agents.and.pairing.codes = 다른 에이전트 및 페어링 코드 →

journal.window.home.link.label.pair.a.device = 기기 페어링 →

journal.window.home.link.label.try.again.on.the.thinking.page = 생각 페이지에서 다시 시도 →

journal.window.home.narrative.coverage.batch.counts = { $segment_quantity ->
    *[other] 이번 업데이트의 항목 { $batch_segments }개 중 { $processed_segments }개와 { $activity_quantity ->
        *[other] 활동
    } { $batch_activities }개 중 { $processed_activities }개를 다룹니다.
}

journal.window.home.narrative.coverage.clock = 이 시각은 일이 일어난 때가 아니라 내 저널이 처리한 때입니다.

journal.window.home.narrative.coverage.day = { $activity_quantity ->
    *[other] 오늘 활동 { $count }개를 바탕으로 작성되었습니다.
}

journal.window.home.narrative.coverage.day.since = { $activity_quantity ->
    *[other] 오늘 활동 { $count }개와 { $start_time }부터 내 저널이 처리한 내용을 바탕으로 작성되었습니다.
}

journal.window.home.narrative.coverage.overlap = 항목이 겹칠 수 있으며 하루 전체 요약이 아닙니다.

journal.window.home.narrative.coverage.started = { $start_time }부터 처리한 항목을 포함합니다.

journal.window.home.narrative.updated.timestamp = 업데이트 시각: { $updated_at }

journal.window.home.needs.device.one = { $name } 기기가{ $slot1 }내 저널에 연결되지 않습니다.

journal.window.home.needs.devices.named = { $quantity ->
    *[other] 기기 { $count }대가 내 저널에 연결되지 않습니다: { $names }.
}

journal.window.home.needs.devices.unnamed = { $quantity ->
    *[other] 기기 { $count }대가 내 저널에 연결되지 않습니다.
}

journal.window.home.needs.devices.unnamed.count = { $quantity ->
    *[other] 이름 없는 기기 { $count }대
}

journal.window.home.needs.sources.failing = 내 기기 중 한 대의 solstone 앱이{ $slot1 }{ $sources }{ $slot2 }소스를 내 저널에 추가하는 데 문제가 있습니다.

journal.window.home.needs.voice.candidate.ready = 내 저널이 내 목소리를 찾았을 수 있습니다. 샘플 몇 개를 재생하고 본인 목소리인지 알려 주세요.

journal.window.home.needs.voice.damaged = 저장된 내 목소리를 읽을 수 없습니다. 화자 페이지에서 제거한 뒤 다시 알려 주세요.

journal.window.home.needs.voice.declined.template = 내 목소리가 아직 설정되지 않았습니다. 내 저널은{ $slot1 }{ $date } 이후에 다시 확인합니다. 지금 알려 줄 수도 있습니다.

journal.window.home.needs.voice.needs.more.audio = 내 목소리가 아직 설정되지 않았습니다. 내 저널이 매일 확인합니다. 지금 알려 줄 수도 있습니다.

journal.window.home.needs.voice.next.look.date = { $month }{ $slot1 }{ $day }일{ $slot2 }({ $weekday })

journal.window.home.needs.voice.too.short.or.mixed = 내 목소리가 아직 설정되지 않았습니다. 지금까지 발언이 대부분 짧거나 다른 목소리와 섞여 있어 직접 알려 주는 것이 가장 효과적입니다.

journal.window.home.needs.voice.unusable = 현재 있는 내용으로는 내 목소리를 설정할 수 없습니다. 화자 페이지에서 알려 주세요.

journal.window.home.night.briefing.not.written = 어제 정리 글이 작성되지 않았습니다.

journal.window.home.night.gap.additional = { $quantity ->
    *[other] …그리고 { $count }건이 더 끝나지 않았습니다.
}

journal.window.home.night.gap.runs.failed = { $quantity ->
    *[other] { $label } 실행 { $count }건이 끝나지 않았습니다.
}

journal.window.home.night.gap.runs.failed.briefing = { $quantity ->
    *[other] 일일 브리핑 실행 { $count }건이 끝나지 않았습니다.
}

journal.window.home.night.gap.runs.failed.documents = { $quantity ->
    *[other] 문서 실행 { $count }건이 끝나지 않았습니다.
}

journal.window.home.night.gap.runs.lost = { $quantity ->
    *[other] { $label } 실행 { $count }건을 시작하지 못했습니다.
}

journal.window.home.night.gap.runs.lost.briefing = { $quantity ->
    *[other] 일일 브리핑 실행 { $count }건을 시작하지 못했습니다.
}

journal.window.home.night.gap.runs.lost.documents = { $quantity ->
    *[other] 문서 실행 { $count }건을 시작하지 못했습니다.
}

journal.window.home.night.notes.not.written = 어제 메모가 모두 작성되지는 않았습니다.

journal.window.home.night.processing.did.not.finish = 밤사이 처리 중 일부가 끝나지 않았습니다.

journal.window.home.night.review.did.not.finish = 밤사이 검토가 끝나지 않았습니다.

journal.window.home.night.status.unavailable = 어제 처리 상태를 확인할 수 없습니다.

journal.window.home.night.work.did.not.finish = 밤사이 작업 중 일부가 끝나지 않았습니다.

journal.window.home.originals.back.today = 오늘로 돌아가기

journal.window.home.originals.bulk.limit = 한 번에 최대 { $selection_limit }개까지 선택할 수 있습니다. 아무것도 삭제되지 않았습니다.

journal.window.home.originals.bulk.selection.count = { $quantity ->
    *[other] { $selected_count }개 선택됨
}

journal.window.home.originals.bulk.selection.over.cap = { $selected_count }개 선택됨. 한 번에 최대 { $selection_limit }개까지 처리할 수 있습니다.

journal.window.home.originals.card.items.total = { $quantity ->
    *[other] 대기 중인 항목 { $total_count }개
}

journal.window.home.originals.card.page.total = { $quantity ->
    *[other] 이 페이지: 원본 { $original_count }개 · { $size }
}

journal.window.home.originals.confirm.bulk.delete.first = 원본 { $original_count }개를 삭제합니다.

journal.window.home.originals.confirm.bulk.delete.third = 다른 항목은 함께 삭제되지 않습니다.

journal.window.home.originals.confirm.bulk.trash.third = 휴지통에서 대기한 뒤 영구 삭제되며, 그때 저장 공간이 돌아옵니다.

journal.window.home.originals.confirm.bulk.trash.until.erase.first = 원본 { $original_count }개를 휴지통으로 옮깁니다.

journal.window.home.originals.confirm.bulk.trash.until.erase.fourth = 그전까지 복원할 수 있습니다.

journal.window.home.originals.confirm.bulk.trash.until.erase.third = { $days_quantity ->
    *[other] 휴지통이 { $retention_days }일 뒤에 영구 삭제하며, 그때 저장 공간이 돌아옵니다.
}

journal.window.home.originals.confirm.delete.action = { $quantity ->
    *[other] 삭제
}

journal.window.home.originals.confirm.delete.default.stream.first = { $quantity ->
    *[other] { $date_and_time }의 원본 { $original_count }개를 삭제합니다.
}

journal.window.home.originals.confirm.delete.heading = { $quantity ->
    *[other] 선택한 원본을 삭제하시겠습니까?
}

journal.window.home.originals.confirm.delete.named.stream.first = { $quantity ->
    *[other] { $date_and_time } · { $stream_name }의 원본 { $original_count }개를 삭제합니다.
}

journal.window.home.originals.confirm.delete.named.stream.fourth = 되돌릴 수 없습니다.

journal.window.home.originals.confirm.delete.named.stream.second = 백업에 사본이 있지만 여기서는 확인할 수 없습니다.

journal.window.home.originals.confirm.delete.named.stream.third = { $quantity ->
    *[other] 다른 항목은 함께 삭제되지 않습니다.
}

journal.window.home.originals.confirm.mixed.delete.first = { $quantity ->
    *[other] 삭제되는 항목은 백업이 내 기기 밖으로 복사해 두었습니다.
}

journal.window.home.originals.confirm.mixed.delete.third = { $quantity ->
    *[other] 삭제하면 되돌릴 수 없습니다.
}

journal.window.home.originals.confirm.mixed.summary = 이 원본 중 { $deleted_count }개를 삭제하고 { $trashed_count }개를 휴지통으로 옮깁니다. 다른 항목은 함께 삭제되지 않습니다.

journal.window.home.originals.confirm.mixed.trash.first = { $quantity ->
    *[other] 휴지통으로 옮겨지는 항목은 거기서 대기한 뒤 휴지통이 영구 삭제하며, 그때 저장 공간이 돌아옵니다.
}

journal.window.home.originals.confirm.mixed.trash.until.erase.first = { $quantity ->
    *[other] 휴지통으로 옮겨지는 항목은 { $days_quantity ->
        *[other] { $retention_days }일
    } 뒤에 영구 삭제되며, 그때 저장 공간이 돌아옵니다.
}

journal.window.home.originals.confirm.trash.named.stream.third = { $quantity ->
    *[other] 휴지통에서 대기한 뒤 휴지통이 영구 삭제하며, 그때 저장 공간이 돌아옵니다.
}

journal.window.home.originals.confirm.trash.until.erase.default.stream.first = { $quantity ->
    *[other] { $date_and_time }의 원본 { $original_count }개를 휴지통으로 옮깁니다.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.first = { $quantity ->
    *[other] { $date_and_time } · { $stream_name }의 원본 { $original_count }개를 휴지통으로 옮깁니다.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.fourth = { $quantity ->
    *[other] 그전까지 복원할 수 있습니다.
}

journal.window.home.originals.confirm.trash.until.erase.named.stream.third = { $quantity ->
    *[other] 휴지통이 { $days_quantity ->
        *[other] { $retention_days }일
    } 뒤에 영구 삭제하며, 그때 저장 공간이 돌아옵니다.
}

journal.window.home.originals.copy.bulk.clear = 선택 지우기

journal.window.home.originals.copy.bulk.delete = 선택 항목 삭제

journal.window.home.originals.copy.bulk.keep = 선택 항목 유지

journal.window.home.originals.copy.bulk.select.all = 이 페이지 선택

journal.window.home.originals.copy.card.empty = 기다리는 항목이 없습니다.

journal.window.home.originals.copy.card.loading = 원본 불러오는 중…

journal.window.home.originals.copy.card.subhead = 삭제 예정으로 표시된 원본 오디오·동영상과 중단된 삭제 작업입니다. 표시된 항목은 직접 결정하기 전까지 삭제되지 않습니다.

journal.window.home.originals.copy.card.support = 도움이 필요하면 지원에 문의

journal.window.home.originals.copy.card.too.large = 이 항목의 삭제 세부 정보는 너무 커서 여기에서 검토할 수 없습니다.

journal.window.home.originals.copy.card.unavailable = 목록을 불러오지 못했습니다.

journal.window.home.originals.copy.confirm.cancel = 취소

journal.window.home.originals.copy.confirm.go.trash = 휴지통으로 옮기기

journal.window.home.originals.copy.confirm.recover.body = 중간에 멈춘 삭제 작업을 모두 마무리합니다. 아직 삭제되지 않은 원본은 해당 구간으로 돌아갑니다. 나머지는 삭제된 상태로 남으며, 보존 설정이 표시한 항목은 휴지통에 있습니다.

journal.window.home.originals.copy.confirm.recover.go = 마무리

journal.window.home.originals.copy.confirm.recover.heading = 중단된 삭제 작업을 마무리하시겠습니까?

journal.window.home.originals.copy.done.clause.halted = 거기서 멈췄습니다.

journal.window.home.originals.copy.done.clause.nothing.deleted = 아무것도 삭제되지 않았습니다.

journal.window.home.originals.copy.done.declined.failed = 목록에서 빼지 못해 그대로 남습니다. 아무것도 삭제되지 않았습니다.

journal.window.home.originals.copy.done.declined.gone = 선택한 항목이 더 이상 목록에 없습니다. 이미 삭제되었거나 유지되었을 수 있습니다.

journal.window.home.originals.copy.done.declined.gone.some = 선택한 항목 중 일부가 더 이상 목록에 없어 아무것도 바뀌지 않았습니다. 남은 항목에서 다시 선택하세요.

journal.window.home.originals.copy.done.declined.unknown = 아무것도 삭제되지 않았습니다. 아직 목록에 있는지 불분명합니다.

journal.window.home.originals.copy.done.kept.offload = 지금은 유지했습니다. 다음 백업 뒤에 다시 나타납니다.

journal.window.home.originals.copy.done.kept.policy = 지금은 유지했습니다. 목록의 이 부분을 다시 만들 때 다시 나타납니다.

journal.window.home.originals.copy.done.open.trash = 휴지통 열기

journal.window.home.originals.copy.done.recover.failed = 마무리하지 못했습니다. 남은 항목은 그대로 있습니다.

journal.window.home.originals.copy.done.recover.unknown = 어떤 일이 있었는지 확인하기 전에 마무리가 멈췄습니다. 무엇이 완료되었는지 불분명합니다.

journal.window.home.originals.copy.done.recovered = 멈췄던 삭제 작업을 이제 마쳤습니다.

journal.window.home.originals.copy.done.recovered.leftover = 일부는 끝났습니다. 멈췄던 삭제 작업이 하나 이상 아직 대기 중입니다.

journal.window.home.originals.copy.done.recovered.none = 더 마칠 것이 없었습니다.

journal.window.home.originals.copy.done.unknown = 어떤 일이 있었는지 확인하기 전에 삭제가 멈췄습니다. 무엇이 삭제되었고 무엇이 남았는지 불분명합니다.

journal.window.home.originals.copy.failed.badge = 끝나지 않음

journal.window.home.originals.copy.failed.body = 시작한 삭제 작업이 중간에 멈췄습니다. 마무리하면 아직 삭제되지 않은 원본은 돌아가고, 나머지는 삭제된 상태로 남습니다.

journal.window.home.originals.copy.failed.finish = 삭제 마무리

journal.window.home.originals.copy.operation.completed = 삭제 완료.

journal.window.home.originals.copy.operation.held = 삭제가 완전히 끝나지 않았습니다.

journal.window.home.originals.copy.operation.record.unavailable = 삭제 기록을 사용할 수 없습니다.

journal.window.home.originals.copy.operation.refused = 삭제가 시작되지 않았습니다.

journal.window.home.originals.copy.operation.running = 삭제하는 중입니다.

journal.window.home.originals.copy.operation.stop = 삭제 중지

journal.window.home.originals.copy.operation.stop.pending = 중지 요청 중.

journal.window.home.originals.copy.operation.stopping = 중지 요청됨. 작업이 끝날 때까지 기다리고 있습니다.

journal.window.home.originals.copy.operation.submitting = 삭제 요청을 보내는 중입니다.

journal.window.home.originals.copy.operation.unavailable = 현재 결과를 확인하지 못했습니다.

journal.window.home.originals.copy.operation.unknown = 무엇이 삭제되었고 무엇이 남았는지 불분명합니다.

journal.window.home.originals.copy.page.selection = 선택은 이 페이지에 적용되며 페이지를 바꾸면 지워집니다.

journal.window.home.originals.copy.row.delete = 원본 삭제

journal.window.home.originals.copy.row.keep = 지금은 유지

journal.window.home.originals.group.delete.heading = { $group_name }의 원본을 삭제하시겠습니까?

journal.window.home.originals.group.delete.permanent = { $quantity ->
    *[other] 원본 { $original_count }개({ $size })가 휴지통을 거치지 않고 지금 삭제됩니다.
}

journal.window.home.originals.group.delete.rest = 텍스트, 메모 및 그 외 모든 항목은 그대로 남습니다.

journal.window.home.originals.group.delete.trash = { $quantity ->
    *[other] 원본 { $original_count }개({ $size })가 휴지통으로 옮겨집니다.
}

journal.window.home.originals.group.heading = 월 및 기기별

journal.window.home.originals.group.keep.backup = 백업이 복사해 둔 항목은 다음 백업 뒤에 이 목록에 다시 나타납니다.

journal.window.home.originals.group.keep.count = { $quantity ->
    *[other] 원본 { $original_count }개({ $size })는 제자리에 유지됩니다.
}

journal.window.home.originals.group.keep.heading = { $group_name }의 원본을 지금은 유지하시겠습니까?

journal.window.home.originals.group.keep.retention = 보존 설정이 표시한 항목은 이 목록을 다시 만들 때(매일) 다시 나타납니다.

journal.window.home.originals.group.left.count = { $quantity ->
    *[other] 원본 { $original_count }개가 남았습니다.
}

journal.window.home.originals.group.left.none = 여기서 결정할 항목이 남아 있지 않습니다.

journal.window.home.originals.group.left.out = { $quantity ->
    *[other] 녹음·녹화 파일 { $recording_count }개는 여기에 포함되지 않습니다. 하나씩 검토하세요.
}

journal.window.home.originals.group.nothing.done = 아무것도 삭제되거나 목록에서 빠지지 않았습니다.

journal.window.home.originals.group.one.by.one = 하나씩

journal.window.home.originals.group.open = 이 항목만 보기

journal.window.home.originals.group.progress.delete = { $quantity ->
    *[other] 삭제 중: 현재까지 원본 { $original_count }개 중 { $done_count }개 완료.
}

journal.window.home.originals.group.progress.keep = { $quantity ->
    *[other] 유지 중: 현재까지 원본 { $original_count }개 중 { $done_count }개 완료.
}

journal.window.home.originals.group.show.all = 모든 원본 보기

journal.window.home.originals.group.show.more = { $group_count }개 더 보기

journal.window.home.originals.group.stay.open = 작업이 끝날 때까지 이 페이지를 열어 두세요. 페이지를 떠나거나 다른 화면으로 전환하면 중지됩니다.

journal.window.home.originals.group.stop = 중지

journal.window.home.originals.group.stopped.changed = 응답한 뒤 일부 항목이 변경되어 중지되었습니다.

journal.window.home.originals.group.stopped.days = 응답한 뒤 휴지통 보관 일수가 변경되어 중지되었습니다.

journal.window.home.originals.group.stopped.hidden = 이 페이지가 화면에서 가려져 중지되었습니다.

journal.window.home.originals.group.stopped.left = { $group_name }: 이 페이지를 떠나서 중지되었습니다. 이미 처리 중이던 원본은 끝났을 수도 있습니다. 여기에 표시된 항목이 남은 항목입니다.

journal.window.home.originals.group.stopped.look = 이 항목을 따로 검토하세요:

journal.window.home.originals.group.stopped.notkept = 일부 항목을 목록에서 빼지 못해 중지되었습니다.

journal.window.home.originals.group.stopped.owner = 직접 중지했습니다.

journal.window.home.originals.group.stopped.partial = 일부 항목이 예상대로 처리되지 않아 중지되었습니다.

journal.window.home.originals.group.stopped.refused = 다음 원본 묶음을 시작하지 못했습니다. 백업이나 다른 창에서 연 내 저널 등 다른 작업이 이 원본을 사용 중일 수 있습니다.

journal.window.home.originals.group.stopped.unknown = 마지막 항목에 어떤 일이 있었는지 불분명해 중지되었습니다.

journal.window.home.originals.group.stopped.unread = 다음 항목을 읽지 못해 중지되었습니다.

journal.window.home.originals.group.stopping = 중지 중. 진행 중인 항목이 끝날 때까지 기다리고 있습니다.

journal.window.home.originals.group.unfinished = { $quantity ->
    *[other] 녹음·녹화 파일 { $recording_count }개 삭제가 끝나지 않았습니다. 아래 목록에서 마칠 수 있습니다.
}

journal.window.home.originals.group.unread = 이 원본을 읽지 못했습니다. 아무것도 삭제되지 않았습니다.

journal.window.home.originals.group.wait = 삭제 작업이 실행 중입니다. 끝나면 더 삭제하거나 유지할 수 있습니다.

journal.window.home.originals.heading.count = { $quantity ->
    *[other] 원본 · { $count }개
}

journal.window.home.originals.page.item.range = { $total_items }개 중 { $first_item }–{ $last_item }번째 항목

journal.window.home.originals.page.title = 검토할 원본

journal.window.home.originals.receipt.deleted = { $quantity ->
    *[other] 원본 { $original_count }개를 삭제했습니다.
}

journal.window.home.originals.receipt.kept = { $quantity ->
    *[other] 지금은 { $original_count }개를 유지했습니다.
}

journal.window.home.originals.receipt.moved.to.trash = { $quantity ->
    *[other] 원본 { $original_count }개를 휴지통으로 옮겼습니다.
}

journal.window.home.originals.receipt.none.deleted = { $quantity ->
    *[other] 삭제하지 못했습니다. 아무것도 삭제되지 않았습니다.
}

journal.window.home.originals.receipt.not.kept = { $quantity ->
    *[other] { $remaining_count }개를 더 목록에서 빼지 못해 그대로 남습니다.
}

journal.window.home.originals.receipt.not.removed = { $quantity ->
    *[other] { $remaining_count }개를 더 삭제하지 못했습니다.
}

journal.window.home.originals.receipt.placed.unknown = { $quantity ->
    *[other] 원본 { $original_count }개가 삭제되었거나 휴지통으로 옮겨졌습니다. 휴지통을 읽지 못해 어느 쪽인지 불분명합니다.
}

journal.window.home.originals.receipt.refused.named = { $original_name }: { $reason }

journal.window.home.originals.receipt.refused.reason = { $reason }

journal.window.home.originals.receipt.space.after.erase = { $quantity ->
    *[other] 영구 삭제일: { $erase_day }. 그때 저장 공간이 돌아옵니다. 휴지통에서 더 일찍 영구 삭제할 수 있습니다.
}

journal.window.home.originals.receipt.space.without.erase.day = { $quantity ->
    *[other] 휴지통에서 영구 삭제되면 저장 공간이 돌아옵니다.
}

journal.window.home.originals.row.contents.count = { $quantity ->
    *[other] 원본 { $original_count }개 · { $size }
}

journal.window.home.originals.row.copied.by.backup = { $quantity ->
    *[other] 백업이 내 기기 밖으로 복사한 원본 { $original_count }개.
}

journal.window.home.originals.row.copied.by.backup.detail = { $quantity ->
    *[other] 아직 거기에 있는지 확인할 방법이 없습니다.
}

journal.window.home.originals.row.identity.stream = { $date_and_time } · { $stream_name }

journal.window.home.originals.row.marked.by.retention = { $quantity ->
    *[other] 보존 설정이 표시한 원본 { $original_count }개.
}

journal.window.home.originals.row.marked.by.retention.detail = 이 목록의 이 부분은 매일 다시 만듭니다.

journal.window.home.originals.row.nothing.else.goes = { $quantity ->
    *[other] 다른 항목은 함께 삭제되지 않습니다.
}

journal.window.home.originals.row.preview = 이 순간 보기

journal.window.home.originals.row.says.described = 설명: { $words }

journal.window.home.originals.row.says.heard = 들린 내용: "{ $words }"

journal.window.home.originals.row.says.not.read = 아직 읽지 않아 표시할 텍스트가 없습니다.

journal.window.home.originals.row.says.nothing.heard = 음성 없음.

journal.window.home.originals.row.says.nothing.shown = 화면에 표시된 텍스트가 없습니다.

journal.window.home.originals.row.says.private = 제외하도록 선택해 표시할 텍스트가 없습니다.

journal.window.home.originals.row.says.shown = 화면 내용: "{ $words }"

journal.window.home.originals.row.says.unreadable = 텍스트를 읽지 못했습니다.

journal.window.home.originals.selection.label = { $checkbox } 이 항목 선택

journal.window.home.response.briefing.invalid = 형식이 잘못된 브리핑 응답

journal.window.home.response.pulse.failed = 하루 현황을 불러오지 못했습니다

journal.window.home.response.pulse.invalid = 형식이 잘못된 하루 현황 응답

journal.window.home.response.yesterday.failed = 어제 내용을 불러오지 못했습니다.

journal.window.home.section.heading.connections = 연관성

journal.window.home.section.heading.getting.started = 시작하기

journal.window.home.section.heading.next = 다음

journal.window.home.section.heading.your.week = 내 한 주

journal.window.home.security.device = { $device } 기기의{ $slot1 }solstone 앱에{ $slot2 }보안 수정이 적용되지 않았습니다.{ $slot3 }{ $version }{ $slot4 }이상 버전으로 업데이트하세요.

journal.window.home.security.journal = 내 저널에{ $slot1 }보안 수정이 적용되지 않았습니다. { $version } 이상 버전으로{ $slot2 }업데이트하세요.

journal.window.home.security.unnamed.device = 내 기기 중 한 대의 solstone 앱에 보안 수정이 적용되지 않았습니다. { $version } 이상 버전으로 업데이트하세요.

journal.window.home.setup.action.choose = 선택 →

journal.window.home.setup.action.finish = 마치기 →

journal.window.home.setup.agent.choose.connector = ,{ $slot1 }{ $agent }에서 선택할 항목:

journal.window.home.setup.agent.description = { $agent }{ $slot1 }또는 다른 에이전트가{ $slot2 }내 저널을 읽을 수 있게 합니다.

journal.window.home.setup.phone.download = { $site }에서{ $slot1 }휴대전화용 solstone 앱을 받은 뒤 내 저널과 페어링하세요.

journal.window.home.setup.speech.package.repair = 저널 앱을 복구하거나 다시 설치한 뒤 내 저널을 다시 시작하세요.

journal.window.home.shape.duplicates.count = { $quantity ->
    *[other] 중복 후보 { $count }개
}

journal.window.home.shape.heading = 다듬을 준비가 됨

journal.window.home.shape.originals.count = { $quantity ->
    *[other] 검토할 원본 { $count }개
}

journal.window.home.shape.suggestions.count = { $quantity ->
    *[other] 검토할 제안 { $count }개
}

journal.window.home.shape.voice.candidate = 이 목소리가 본인 것인지 확인

journal.window.home.shape.voice.teach = 목소리 알려 주기

journal.window.home.status.backup.attention = 암호화 백업에 확인이 필요합니다.

journal.window.home.status.backup.auth.failed = 백업 키로 백업 위치를 열지 못했습니다. 상태에서 백업을 확인하세요.

journal.window.home.status.device.active = { $device } · { $relative }

journal.window.home.status.device.awaiting = { $device } · 아직 추가된 항목 없음

journal.window.home.status.device.quiet = { $device } · { $age } 동안 추가된 항목 없음

journal.window.home.status.device.turned.away = { $device } · 업로드 거부됨

journal.window.home.status.devices.awaiting.count = { $quantity ->
    *[other] 아직 추가된 항목이 없는 기기 { $count }대
}

journal.window.home.status.devices.none = 아직 페어링된 기기가 없습니다.

journal.window.home.status.devices.pair = 기기 페어링

journal.window.home.status.headline.quiet = 지금은 대기 중인 항목이 없습니다

journal.window.home.status.headline.ready.empty = 내 저널이 준비되었습니다

journal.window.home.status.headline.uncertain = 지금은 모든 항목을 확인할 수 없습니다

journal.window.home.status.import.action = 검토 및 확인

journal.window.home.status.import.more.count = { $quantity ->
    *[other] { $count }개 더
}

journal.window.home.status.import.ready = { $source } · 검토할 준비가 됨

journal.window.home.status.import.swept.note = 내 저널은 대기 중인 사본이 도착한 지 1시간 뒤에 삭제합니다.

journal.window.home.status.import.waiting.note = 시작하기 전에 검토할 준비가 되었습니다.

journal.window.home.status.search.attention = 검색에 확인이 필요합니다.

journal.window.home.status.service.restarting = { $service } 서비스가 계속 중지되고 다시 시작됩니다.

journal.window.home.status.service.stopped = { $service } 서비스가 중지되었으며 스스로 다시 시작하지 않았습니다.

journal.window.home.status.transcripts.today = 기억에서 오늘 보기

journal.window.home.text.backup.status.is.unavailable = 백업 상태를 확인할 수 없습니다.

journal.window.home.text.no.time.measured = 측정된 시간 없음

journal.window.home.text.originals.the.list.couldn.t.be = 원본 · 목록을 불러오지 못했습니다.

journal.window.home.text.queued.work.status.is.unavailable = 대기 중인 작업 상태를 확인할 수 없습니다.

journal.window.home.text.service.status.is.unavailable = 서비스 상태를 확인할 수 없습니다.

journal.window.home.text.the.backup.key.couldn.t.open = 백업 키로 백업 위치를 열지 못했습니다. 시스템 상태에서 백업을 확인하세요.

journal.window.home.time.ago.day = { $quantity ->
    *[other] { $count }일 전
}

journal.window.home.time.ago.hour = { $quantity ->
    *[other] { $count }시간 전
}

journal.window.home.time.ago.minute = { $quantity ->
    *[other] { $count }분 전
}

journal.window.home.time.ago.month = { $quantity ->
    *[other] { $count }개월 전
}

journal.window.home.time.ago.second = { $quantity ->
    *[other] { $count }초 전
}

journal.window.home.time.ago.week = { $quantity ->
    *[other] { $count }주 전
}

journal.window.home.today.activity.count = { $quantity ->
    *[other] 활동 { $activity_count }개
}

journal.window.home.today.activity.preview.count = { $quantity ->
    *[other] 활동 { $activity_count }개 중 { $preview_count }개
}

journal.window.home.today.duration.hour.and.minute.count = { $quantity ->
    *[other] { $hours }시간 { $minute_quantity ->
        *[other] { $minutes }분
    }
}

journal.window.home.today.duration.hour.count = { $quantity ->
    *[other] { $hours }시간
}

journal.window.home.today.duration.minute.count = { $quantity ->
    *[other] { $minutes }분
}

journal.window.home.today.experiences.note = 오늘의 경험은 하루가 마무리된 뒤에 묶입니다.

journal.window.home.today.facets.measured.count = { $quantity ->
    *[other] 패싯별 시간 · 활동 { $activity_count }개 중 { $measured_count }개 측정됨
}

journal.window.home.today.nothing.written.yet = 아직 오늘 작성된 정리 글이 없습니다. 하루가 지나면서 내 저널이 여기에 추가합니다.

journal.window.home.today.summary.not.written.yet = 아직 오늘 요약이 작성되지 않았습니다.

journal.window.home.visible.text.add.your.phone = 휴대전화 추가

journal.window.home.visible.text.and.authenticate = 선택 후 인증하세요.

journal.window.home.visible.text.choose.another.way.when.you.re = 준비되면 다른 방식을 선택하세요. 그때까지 내 저널이 모든 내용을 보관합니다.

journal.window.home.visible.text.connect.an.agent = 에이전트 연결

journal.window.home.visible.text.connections.are.unavailable.right.now = 지금은 연관성을 사용할 수 없습니다.

journal.window.home.visible.text.connections.found.in.your.journal = 내 저널에서 찾은 연관성

journal.window.home.visible.text.couldn.t.be.written.out = 전사문을 작성하지 못했습니다.

journal.window.home.visible.text.downloading.the.local.model = 로컬 모델 다운로드 중

journal.window.home.visible.text.downloading.the.speech.model = 음성 인식 모델 다운로드 중

journal.window.home.visible.text.from = 음성 시각

journal.window.home.visible.text.from.your.devices.and.apps = 내 기기와 앱에서

journal.window.home.visible.text.hasn.t.been.written.out.yet = 아직 전사문이 작성되지 않았습니다.

journal.window.home.visible.text.it.appears.here.as.text = 여기에 텍스트로 표시됩니다.

journal.window.home.visible.text.leave.out.of.this.week = 그 주에서 빼기

journal.window.home.visible.text.left.out.of.this.week = 그 주에서 제외됨 ·

journal.window.home.visible.text.loading.your.week = 내 한 주 불러오는 중…

journal.window.home.visible.text.next = 다음

journal.window.home.visible.text.no.direct.connections.yet = 직접적인 연관성이 아직 없습니다.

journal.window.home.visible.text.no.named.connections.yet = 이름 붙은 연관성이 아직 없습니다.

journal.window.home.visible.text.no.speech.was.found.in.the = 음성이 없는 구간 시각:

journal.window.home.visible.text.nothing.from.yesterday.to.write.up = 어제 정리 글로 작성할 내용이 없습니다.

journal.window.home.visible.text.nothing.from.yesterday.was.written.up = 어제 정리 글이 작성되지 않았습니다.

journal.window.home.visible.text.nothing.with.sound.has.reached.your = 소리가 담긴 항목이 아직 내 저널에 도착하지 않았습니다. solstone 앱에서 마이크를 켜서 시도해 보세요.

journal.window.home.visible.text.often.around.events.only = 자주 함께 있음, 일정만

journal.window.home.visible.text.on.your.calendar.only = 내 캘린더에만

journal.window.home.visible.text.on.your.journal.s.computer.run = 내 저널이 있는 컴퓨터에서 실행:

journal.window.home.visible.text.only.this.week.changes.the.memory = 그 주만 바뀝니다. 기억은 내 저널에 남습니다.

journal.window.home.visible.text.opens.where.it.came.from.so = 직접 확인할 수 있도록 출처를 엽니다.

journal.window.home.visible.text.previous = 이전

journal.window.home.visible.text.say.a.sentence.out.loud = 소리 내어 한 문장을 말해 보세요

journal.window.home.visible.text.say.something.next = . 무언가 말하면 다음 구간에 표시됩니다.

journal.window.home.visible.text.some.source.material.was.unavailable = 일부 원본 자료를 사용할 수 없었습니다:

journal.window.home.visible.text.speech.from = 음성 시각:

journal.window.home.visible.text.the.local.model.didn.t.finish = 로컬 모델 다운로드가 끝나지 않았습니다.

journal.window.home.visible.text.the.segment.from = 구간 시각:

journal.window.home.visible.text.the.speech.model.didn.t.finish = 음성 인식 모델 다운로드가 끝나지 않았습니다.

journal.window.home.visible.text.then.type = 다음으로 입력:

journal.window.home.visible.text.this.isn.t.right = 사실과 다름

journal.window.home.visible.text.try.again = 다시 시도

journal.window.home.visible.text.waiting.for.the.next.segment.this = 다음 구간을 기다리는 중입니다. 몇 분 걸릴 수 있습니다.

journal.window.home.visible.text.was.written.out = 전사문이 작성되었습니다.

journal.window.home.visible.text.what.this.summary.covers.wasn.t = 이 요약에 포함된 내용은 함께 저장되지 않았습니다.

journal.window.home.visible.text.yesterday.is.being.written.up = 어제 내용을 정리하는 중…

journal.window.home.visible.text.your.journal.keeps.everything.until.you = 그전까지 내 저널이 모든 내용을 보관합니다.

journal.window.home.vitals.last.check.timestamp = 마지막 확인: { $checked_at }.

journal.window.home.vitals.last.known = 마지막 확인 상태:{ $slot1 }{ $issue }

journal.window.home.vitals.last.reached.timestamp = 마지막 저널 연결: { $last_reached_at }

journal.window.home.week.card.empty = 그 주 내용이 보이지 않습니다.

journal.window.home.week.card.first.choose = 생각을 처리할 곳을 선택하면 첫 주가 나옵니다.

journal.window.home.week.card.first.due.friday = 첫 주는 금요일에 나옵니다.

journal.window.home.week.card.first.due.monday = 첫 주는 월요일에 나옵니다.

journal.window.home.week.card.first.due.saturday = 첫 주는 토요일에 나옵니다.

journal.window.home.week.card.first.due.sunday = 첫 주는 일요일에 나옵니다.

journal.window.home.week.card.first.due.thursday = 첫 주는 목요일에 나옵니다.

journal.window.home.week.card.first.due.tuesday = 첫 주는 화요일에 나옵니다.

journal.window.home.week.card.first.due.wednesday = 첫 주는 수요일에 나옵니다.

journal.window.home.week.card.next.choose = 생각을 처리할 곳을 선택하면 다음 주가 나옵니다.

journal.window.home.week.card.next.due.friday = 다음 주는 금요일에 나옵니다.

journal.window.home.week.card.next.due.monday = 다음 주는 월요일에 나옵니다.

journal.window.home.week.card.next.due.saturday = 다음 주는 토요일에 나옵니다.

journal.window.home.week.card.next.due.sunday = 다음 주는 일요일에 나옵니다.

journal.window.home.week.card.next.due.thursday = 다음 주는 목요일에 나옵니다.

journal.window.home.week.card.next.due.tuesday = 다음 주는 화요일에 나옵니다.

journal.window.home.week.card.next.due.wednesday = 다음 주는 수요일에 나옵니다.

journal.window.home.week.card.unchecked = 그 주를 확인하지 못했습니다.

journal.window.home.week.cell.accessible.left.out = { $weekday } { $day }, 내 저널에 있음, 이 페이지에 기억 없음

journal.window.home.week.cell.accessible.memory = { $weekday } { $day }, 이날의 기억

journal.window.home.week.cell.accessible.not.ready = { $weekday } { $day }, 제시간에 준비되지 않음

journal.window.home.week.cell.accessible.nothing.shared = { $weekday } { $day }, 내 저널에 아무것도 없음

journal.window.home.week.cell.accessible.unknown = { $weekday } { $day },{ $legacy_space }

journal.window.home.week.cell.accessible.unreadable = { $weekday } { $day }, 읽지 못함

journal.window.home.week.day.activities.summary = { $quantity ->
    *[other] 이날의 활동 ({ $count })
}

journal.window.home.week.day.long.friday = 금요일

journal.window.home.week.day.long.monday = 월요일

journal.window.home.week.day.long.saturday = 토요일

journal.window.home.week.day.long.sunday = 일요일

journal.window.home.week.day.long.thursday = 목요일

journal.window.home.week.day.long.tuesday = 화요일

journal.window.home.week.day.long.wednesday = 수요일

journal.window.home.week.day.open.activities = 활동에서 열기

journal.window.home.week.day.short.fri = 금

journal.window.home.week.day.short.mon = 월

journal.window.home.week.day.short.sat = 토

journal.window.home.week.day.short.sun = 일

journal.window.home.week.day.short.thu = 목

journal.window.home.week.day.short.tue = 화

journal.window.home.week.day.short.wed = 수

journal.window.home.week.day.short.with.number = { $day }일{ $slot1 }({ $weekday })

journal.window.home.week.days.conjunction = { $leading }{ $slot1 }및{ $slot2 }{ $last }

journal.window.home.week.days.heading = 날짜별

journal.window.home.week.days.no.memory = { $days }의 기억이 여기에 없습니다.

journal.window.home.week.days.nothing.shared = { $days }의 항목이 내 저널에 없습니다.

journal.window.home.week.days.unreadable = { $slot1 }{ $days }{ $slot2 }날짜의 일부 내용을 읽지 못했습니다.

journal.window.home.week.days.unready = { $quantity ->
    *[other] { $days }: 제시간에 준비되지 않았습니다.
}

journal.window.home.week.end = 한 주의 내용은 여기까지입니다.

journal.window.home.week.intro.empty = 그 주 항목이 이 페이지에 없습니다.

journal.window.home.week.intro.memories = { $quantity ->
    *[other] 한 주 동안 { $count }일의 기억.
}

journal.window.home.week.leave.out.apply.failed = 빼지 못했습니다. 아무것도 바뀌지 않았습니다.

journal.window.home.week.leave.out.undo.failed = 다시 가져오지 못했습니다. 아무것도 바뀌지 않았습니다.

journal.window.home.week.left.out.unreadable = 제외한 기억을 확인하지 못해 모두 표시 중입니다.

journal.window.home.week.load.failed = 그 주를 불러오지 못했습니다. 다시 시도하려면 새로 고치세요.

journal.window.home.week.menu.accessible.name = { $day }{ $slot1 }메뉴 더 보기

journal.window.home.week.month.april = 4월

journal.window.home.week.month.august = 8월

journal.window.home.week.month.december = 12월

journal.window.home.week.month.february = 2월

journal.window.home.week.month.january = 1월

journal.window.home.week.month.july = 7월

journal.window.home.week.month.june = 6월

journal.window.home.week.month.march = 3월

journal.window.home.week.month.may = 5월

journal.window.home.week.month.november = 11월

journal.window.home.week.month.october = 10월

journal.window.home.week.month.september = 9월

journal.window.home.week.navigation.next = { $week } →

journal.window.home.week.navigation.previous = ← { $week }

journal.window.home.week.navigation.today = 오늘

journal.window.home.week.peek.briefing = { $day }{ $slot1 }일일 브리핑에서

journal.window.home.week.peek.moment = 그 순간 열기 →

journal.window.home.week.peek.thinking = 생각 페이지에서 열기 →

journal.window.home.week.said.heading = 직접 한 말

journal.window.home.week.said.leave.out.scope = 그 주만 바뀝니다. 직접 한 말은 내 저널에 남습니다.

journal.window.home.week.said.open = 말한 곳 열기 →

journal.window.home.week.said.unreadable = "직접 한 말" 목록을 읽지 못했습니다.

journal.window.home.week.source.link = 소스

journal.window.home.week.title.current = { $month }{ $slot1 }{ $day }일이{ $slot2 }포함된 주

journal.window.home.week.title.with.year = { $year }년{ $slot1 }{ $month }{ $slot2 }{ $day }일이{ $slot3 }포함된 주

journal.window.home.week.unreadable.current = { $month }{ $slot1 }{ $day }일이{ $slot2 }포함된 주를{ $slot3 }읽지 못했습니다.

journal.window.home.week.unreadable.with.year = { $year }년{ $slot1 }{ $month }{ $slot2 }{ $day }일이{ $slot3 }포함된 주를 읽지 못했습니다.

journal.window.home.welcome.first.week.framing = 내 저널이 보관하는 대부분의 내용은 패턴이 드러날 만큼의 날짜가 쌓이는 약 일주일 뒤부터 유용해집니다. 지금은 이미 일어나고 있는 일입니다:

journal.window.home.window.explanation.backup.status.is.unavailable.right.now = 지금은 백업 상태를 확인할 수 없습니다.

journal.window.home.window.explanation.choose.where.the.thinking.happens = 생각을 처리할 곳 선택

journal.window.home.window.explanation.couldn.t.bring.this.back.nothing = 다시 가져오지 못했습니다. 아무것도 바뀌지 않았습니다.

journal.window.home.window.explanation.couldn.t.leave.this.out.nothing = 빼지 못했습니다. 아무것도 바뀌지 않았습니다.

journal.window.home.window.explanation.couldn.t.refresh.narrative.showing.last = 이야기 글을 새로 고치지 못했습니다. 마지막 확인 상태를 표시합니다.

journal.window.home.window.explanation.couldn.t.refresh.service.status.showing = 서비스 상태를 새로 고치지 못했습니다. 마지막 확인 상태를 표시합니다.

journal.window.home.window.explanation.finish.setting.up.confidential.processing = 기밀 컴퓨팅 설정 마치기

journal.window.home.window.explanation.finish.setting.up.local.thinking = 로컬 생각 설정 마치기

journal.window.home.window.explanation.finish.setting.up.your.own.model = 내 모델 설정 마치기

journal.window.home.window.explanation.queued.work.status.is.unavailable.right = 대기 중인 작업 상태를 지금은 확인할 수 없습니다.

journal.window.home.window.explanation.reload.to.try.again = 다시 시도하려면 새로 고치세요.

journal.window.home.window.explanation.service.status.is.unavailable.right.now = 지금은 서비스 상태를 확인할 수 없습니다.

journal.window.home.window.explanation.this.is.where.your.day.comes = 일어난 일과 그 정리 글, 관련 사람과 항목까지 하루가 모이는 곳입니다. solstone 앱에 공유한 내용이 내 저널에 들어가면 여기에 각 항목이 나타납니다.

journal.window.home.window.explanation.time.in.each.facet = 패싯별 시간

journal.window.home.window.explanation.yesterday.shows.here.once.confidential.processing = 기밀 컴퓨팅 설정이 끝나면 어제 내용이 여기에 표시됩니다.

journal.window.home.window.explanation.yesterday.shows.here.once.local.thinking = 로컬 생각 설정이 끝나면 어제 내용이 여기에 표시됩니다.

journal.window.home.window.explanation.yesterday.shows.here.once.you.choose = 생각을 처리할 곳을 선택하면 어제 내용이 여기에 표시됩니다.

journal.window.home.window.explanation.yesterday.shows.here.once.your.own = 내 모델 설정이 끝나면 어제 내용이 여기에 표시됩니다.

journal.window.home.window.explanation.yesterday.shows.here.the.morning.after = 무언가가 내 저널에 들어간 다음 날 아침에 어제 내용이 여기에 표시됩니다.

journal.window.home.window.explanation.your.first.day.shows.here.by = 내 저널의 첫날 밤이 지난 뒤 오전 10시까지 첫날 내용이 여기에 표시됩니다.

journal.window.home.window.explanation.your.journal.s.computer.can.t = 내 저널이 있는 컴퓨터에서는 로컬 생각을 실행할 수 없습니다

journal.window.home.yesterday.activities.heading = 활동

journal.window.home.yesterday.experiences.heading = 경험

journal.window.sol.link.capability.runtime.unavailable = 저널 앱은 이 로컬 런타임을 제공하지 않습니다

journal.window.sol.link.fit.blocked.gpu.absent = 이 컴퓨터에는 로컬 생각을 지원하는 GPU가 없으므로 내 모델이 기본 선택되어 있습니다.

journal.window.sol.link.fit.blocked.gpu.memory = 이 컴퓨터의 GPU 메모리는 { $gb } GB입니다. 로컬 생각에는 최소 6 GB GPU가 필요하므로 내 모델이 기본 선택되어 있습니다.

journal.window.sol.link.fit.blocked.mac.memory = 이 mac의 메모리는 { $gb } GB입니다. 로컬 생각에는 최소 16 GB가 필요하므로 내 모델이 기본 선택되어 있습니다.

journal.window.sol.link.fit.blocked.platform = 이 컴퓨터에서는 로컬 생각을 사용할 수 없으므로 내 모델이 기본 선택되어 있습니다.

journal.window.sol.link.fit.tight.cpu.transcription = 로컬 생각은 여기서 실행되지만 음성 전사가 CPU에서 함께 실행됩니다. 이 컴퓨터를 가볍게 유지하도록 내 모델이 기본 선택되어 있습니다. 또는 생각 페이지에서 로컬 생각을 선택하고 활동이 적은 시간에 처리하도록 예약할 수 있습니다.

journal.window.sol.link.fit.tight.gpu.vram = 이 컴퓨터의 GPU 메모리는 { $gb } GB입니다. 로컬 생각은 여기서 실행되지만 실행 중 메모리를 수 GB 사용합니다. 이 컴퓨터를 가볍게 유지하도록 내 모델이 기본 선택되어 있습니다. 또는 생각 페이지에서 로컬 생각을 선택하고 활동이 적은 시간에 처리하도록 예약할 수 있습니다.

journal.window.sol.link.fit.tight.low.ram = 이 컴퓨터의 메모리는 { $gb } GB입니다. 로컬 생각은 실행 중 메모리를 수 GB 사용합니다. 이 컴퓨터를 가볍게 유지하도록 내 모델이 기본 선택되어 있습니다. 또는 생각 페이지에서 로컬 생각을 선택하고 활동이 적은 시간에 처리하도록 예약할 수 있습니다.

journal.window.sol.link.fit.tight.mac.available = 이 mac의 현재 남은 메모리는 { $gb } GB입니다. 로컬 생각은 실행 중 메모리를 수 GB 사용합니다. 이 컴퓨터를 가볍게 유지하도록 내 모델이 기본 선택되어 있습니다. 또는 생각 페이지에서 로컬 생각을 선택하고 활동이 적은 시간에 처리하도록 예약할 수 있습니다.

journal.window.sol.link.fit.tight.mac.gb = 이 mac의 메모리는 { $gb } GB입니다. 로컬 생각은 여기서 실행되지만 실행 중 메모리를 수 GB 사용합니다. 이 컴퓨터를 가볍게 유지하도록 내 모델이 기본 선택되어 있습니다. 또는 생각 페이지에서 로컬 생각을 선택하고 활동이 적은 시간에 처리하도록 예약할 수 있습니다.

journal.window.support.report.automatic.disclosure = 저널은 자체적으로 보고서를 보내거나 지원 서비스에 등록하지 않습니다.

journal.window.support.report.open = 보고서 만들기

journal.window.support.report.review.disclosure = 여기에서 보고서를 만들 수 있습니다. 저널이 지원 웹사이트를 열기 전에 모든 내용을 직접 검토합니다.

journal.window.support.requests.link = 요청 상태 보기

journal.window.view.activities.date.count = { $quantity ->
    *[other] 활동 { $count }개
}

journal.window.view.activities.date.none = 활동 없음

journal.window.view.activities.date.one = 활동

journal.window.view.activities.date.other = 활동

journal.window.view.activities.description = 매일 한 일, 패싯별 정렬

journal.window.view.activities.keywords = 하루, 날짜, 캘린더, 달력, 패싯, 한 일, 회의, 일정

journal.window.view.activities.label = 활동

journal.window.view.activities.source = 공유한 내용을 바탕으로 내 저널이 작성한 정리 글

journal.window.view.agents.description = 선택한 범위 안에서 내 저널을 읽고 검색할 수 있도록 에이전트 연결

journal.window.view.agents.keywords = claude, chatgpt, mcp, 연결, solstone.me, ai, 어시스턴트, 비서, 접근, 개인정보, 에이전트

journal.window.view.agents.label = 에이전트

journal.window.view.agents.source = 연결한 에이전트

journal.window.view.atmosphere.description = 내 저널을 Atmosphere 개인 데이터 서버로 만들거나 기존 계정을 연결합니다.

journal.window.view.atmosphere.keywords = Bluesky, PDS, AT Protocol, 핸들, solstone.me, Spaces, 스페이스, 계정

journal.window.view.atmosphere.label = Atmosphere

journal.window.view.atmosphere.source = 내 저널 및 공개 Atmosphere 디렉터리

journal.window.view.backup.description = 본인만 읽을 수 있는 암호화된 내 저널 사본

journal.window.view.backup.keywords = 복원, 키, 암호화, 사본, 복구, 클라우드, 백업

journal.window.view.backup.label = 백업

journal.window.view.backup.source = 직접 운영하는 저장소 또는 { $slot1 }가 운영하는 저장소

journal.window.view.body.date.count = { $quantity ->
    *[other] 측정값 { $count }개
}

journal.window.view.body.date.none = 측정값 없음

journal.window.view.body.date.one = 측정값

journal.window.view.body.date.other = 측정값

journal.window.view.body.description = 수면, 운동 및 심박 측정값

journal.window.view.body.keywords = 건강, 수면, 운동, strava, oura, apple, 심박, 심박수, 걸음, 체중, 피트니스, 신체

journal.window.view.body.label = 신체

journal.window.view.body.source = 연결된 소스 및 가져오기 항목에서

journal.window.view.curation.description = 수락하거나 건너뛸 수 있도록 내 저널이 제안하는 변경 사항

journal.window.view.curation.keywords = 다듬기, 검토, 제안, 중복, 합치기, 병합

journal.window.view.curation.label = 제안

journal.window.view.curation.source = 작동하면서 내 저널이 제안한 항목

journal.window.view.entities.description = 내 저널이 보관하는 사람, 회사, 프로젝트, 도구(편집, 합치기, 숨기기 가능)

journal.window.view.entities.keywords = 사람, 이름, 회사, 프로젝트, 도구, 연락처, 개체

journal.window.view.entities.label = 개체

journal.window.view.entities.source = 보관 중인 내용에서 내 저널이 찾은 이름

journal.window.view.experiences.date.count = { $quantity ->
    *[other] 경험 { $count }개
}

journal.window.view.experiences.description = 활동에서 묶은 주요 에피소드와 순간

journal.window.view.experiences.keywords = 에피소드, 이야기, 하이라이트, 순간, 하루, 활동, 경험

journal.window.view.experiences.label = 경험

journal.window.view.experiences.source = 활동에서 내 저널이 묶었거나 직접 시작한 항목

journal.window.view.export.description = 다른 컴퓨터로 옮기거나 보관할 수 있도록 내 저널을 이동 가능한 ZIP으로 준비

journal.window.view.export.keywords = 내보내기, zip, 다운로드, 이동, 옮기기, 사본, 복사

journal.window.view.export.label = 내보내기

journal.window.view.export.source = 현재 이 저널에 있는 모든 내용

journal.window.view.health.description = 내 저널이 밀리지 않고 처리 중인지 확인: 처리, 기기, 오류

journal.window.view.health.keywords = 상태, 시스템 상태, 오류, 처리, 작동, 문제, 고장, 느림, 업데이트, 버전

journal.window.view.health.label = 시스템 상태

journal.window.view.health.source = 내 저널의 자체 점검

journal.window.view.home.description = 오늘과 어제의 정리 글, 그리고 내 저널이 확인을 요청하는 항목

journal.window.view.home.keywords = 오늘, 홈, 어제, 브리핑, 주, 주간

journal.window.view.home.label = 오늘

journal.window.view.home.source = 내 저널의 모든 내용을 바탕으로 작성됨

journal.window.view.import.description = 채팅, 캘린더, 메모, 오디오, 운동 가져오기

journal.window.view.import.keywords = 업로드, chatgpt, claude, gemini, 캘린더, 달력, 메모, strava, 파일, 추가, 가져오기

journal.window.view.import.label = 가져오기

journal.window.view.import.source = 가져온 파일

journal.window.view.items.description = 내 저널 전체의 문서, 메모, 전사문, 사진 및 스크린샷

journal.window.view.items.keywords = 문서, 메모, pdf, 사진, 스크린샷, 전사문, 폴더, 가져오기, 파일, 이미지, 항목

journal.window.view.items.label = 항목

journal.window.view.items.source = 내 폴더, 가져오기 항목 및 기기에서

journal.window.view.map.date.count = { $quantity ->
    *[other] 항목 { $count }개
}

journal.window.view.map.date.none = 위치 없음

journal.window.view.map.date.one = 항목

journal.window.view.map.date.other = 항목

journal.window.view.map.description = 날짜별로 있었던 곳과 이름을 붙인 장소

journal.window.view.map.keywords = 위치, 장소, 어디, gps, 여행, 이동, 지도

journal.window.view.map.label = 지도

journal.window.view.map.source = 휴대전화의 solstone 앱에서 위치를 켠 뒤 가져온 정보

journal.window.view.memories.date.holds = 항목 있음

journal.window.view.memories.description = 내 저널의 하루 속 사진, 대화 및 장소

journal.window.view.memories.keywords = 전사문, 하루, 타임라인, 사진, 대화, 장소, 오디오, 화면, 녹음, 말함, 들음, 기억

journal.window.view.memories.label = 기억

journal.window.view.memories.source = 내 기기 및 가져오기 항목에서

journal.window.view.more.label = 더 보기

journal.window.view.network.description = 휴대전화나 컴퓨터 페어링, 그리고 기기가 내 저널에 연결하는 방식

journal.window.view.network.keywords = 기기, 페어링, 휴대전화, 컴퓨터, 비공개, 링크, qr, wifi, wi-fi, 인터넷, 연결, 태블릿, 네트워크

journal.window.view.network.label = 네트워크

journal.window.view.network.source = 내 기기

journal.window.view.notifications.description = 내 저널에 저장된 주간 회고, 접근 안내 및 경고를 읽을 수 있습니다.

journal.window.view.notifications.keywords = 안내, 알림, 기록, 공지, 경고

journal.window.view.notifications.label = 알림

journal.window.view.notifications.source = 내 저널에서, 알림이 꺼져 있는 경우 포함

journal.window.view.search.description = 내 저널 어디에서나 단어와 구절 찾기

journal.window.view.search.keywords = 찾기, 검색, 조회

journal.window.view.search.label = 검색

journal.window.view.search.source = 내 저널이 보관하는 모든 내용

journal.window.view.settings.description = 프로필, 키, 전사, 저장 공간, 패싯

journal.window.view.settings.keywords = 프로필, 패싯, 키, 저장 공간, 보존, 전사, 비밀번호, 로그인, 언어, 시간대, 개인정보, 삭제, 휴지통, 로그, 설정

journal.window.view.settings.label = 설정

journal.window.view.sources.description = 기기가 마지막으로 내 저널에 무언가를 추가한 시점.

journal.window.view.sources.keywords = 소스, 기기, 오디오, 화면, 추가됨, 마이크, 카메라, 이메일, 브라우저, 휴대전화, 개인정보

journal.window.view.sources.label = 소스

journal.window.view.sources.source = 페어링된 기기

journal.window.view.speakers.date.count = { $quantity ->
    *[other] 구간 { $count }개
}

journal.window.view.speakers.date.none = 구간 없음

journal.window.view.speakers.date.one = 구간

journal.window.view.speakers.date.other = 구간

journal.window.view.speakers.description = 오디오 속 목소리: 내 목소리 알려 주기, 다른 사람 이름 지정, 발언자 수정

journal.window.view.speakers.keywords = 목소리, 음성, 누가, 말함, 화자, 발언자

journal.window.view.speakers.label = 화자

journal.window.view.speakers.source = 공유한 오디오 속 목소리

journal.window.view.stats.description = 내 저널이 담고 있는 양과 처리한 양

journal.window.view.stats.keywords = 사용량, 토큰, 디스크, 시간, 숫자, 저장 공간, 통계

journal.window.view.stats.label = 통계

journal.window.view.stats.source = 내 저널의 자체 집계

journal.window.view.status.label = 상태

journal.window.view.support.description = 보고서 만들기 또는 보낸 보고서 상태 확인

journal.window.view.support.keywords = 도움말, 보고서, 신고, 버그, 문제, 문의, 질문, 지원

journal.window.view.support.label = 지원

journal.window.view.thinking.description = 생각이 처리되는 곳과 모든 실행

journal.window.view.thinking.keywords = 모델, ai, 처리, 로컬, claude, gemini, gpt, 실행, chatgpt, api 키, 개인정보, 생각

journal.window.view.thinking.label = 생각

journal.window.view.thinking.source = 내 저널이 있는 컴퓨터, { $slot1 }가 운영하는 기밀 컴퓨팅, 또는 내 모델

journal.window.view.tiles.description = 내 저널의 타일 보기, 추가, 관리

journal.window.view.tiles.keywords = 타일, 웹 타일, 화면, 앱, dasl

journal.window.view.tiles.label = 타일

journal.window.view.tiles.source = 오픈 표준인 Web Tiles 기반

journal.window.view.transcripts.date.count = { $quantity ->
    *[other] 구간 { $count }개
}

journal.window.view.transcripts.date.none = 구간 없음

journal.window.view.transcripts.date.one = 구간

journal.window.view.transcripts.date.other = 구간

journal.window.view.transcripts.description = 오디오와 함께 순간별로 보는 말한 내용과 화면 내용

journal.window.view.transcripts.label = 전사문

journal.window.view.transcripts.source = solstone 앱을 통한 마이크 및 화면, 그리고 가져오기 항목

journal.window.view.year.description = 한 해 전체 한눈에 보기: 하루씩, 그리고 주별 장소와 이름

journal.window.view.year.keywords = 연도, 해, 캘린더, 달력, 장소, 사람, 이름, 주

journal.window.view.year.label = 연도

journal.window.view.year.source = 내 저널이 보관하는 내용에서 집계됨

journal.window.body.label.night = 야간

journal.window.body.label.nap = 낮잠

journal.window.body.label.session = 세션

journal.window.body.label.long.sleep = 긴 수면

journal.window.body.label.late.nap = 늦은 낮잠

journal.window.body.label.workout = 운동

journal.window.body.stage.asleep.core = 코어 수면

journal.window.body.stage.asleep.deep = 깊은 수면

journal.window.body.stage.asleep.light = 얕은 수면

journal.window.body.stage.asleep.rem = REM 수면

journal.window.body.stage.asleep.unspecified = 수면(미분류)

journal.window.body.stage.asleep = 수면

journal.window.body.stage.awake = 깨어 있음

journal.window.body.stage.in.bed = 침대에 누워 있음

journal.window.body.metric.heart.rate = 심박수

journal.window.body.metric.resting.heart.rate = 휴식기 심박수

journal.window.body.metric.walking.heart.rate.average = 걷기 평균 심박수

journal.window.body.metric.hrv.sdnn = 심박 변이(SDNN)

journal.window.body.metric.hrv = 심박 변이

journal.window.body.metric.overnight.hrv = 야간 심박 변이

journal.window.body.metric.blood.glucose = 혈당

journal.window.body.metric.oxygen.saturation = 혈중 산소 포화도

journal.window.body.metric.spo2 = SpO2

journal.window.body.metric.daily.spo2 = 일일 SpO2

journal.window.body.metric.respiratory.rate = 호흡수

journal.window.body.metric.blood.pressure.systolic = 수축기 혈압

journal.window.body.metric.blood.pressure.diastolic = 이완기 혈압

journal.window.body.metric.body.temperature = 체온

journal.window.body.metric.basal.body.temperature = 기초 체온

journal.window.body.metric.body.mass = 체중

journal.window.body.metric.weight = 체중

journal.window.body.metric.body.fat.percentage = 체지방률

journal.window.body.metric.vo2.max = VO2 max

journal.window.body.metric.step.count = 걸음 수

journal.window.body.metric.distance.walking.running = 걷기 및 달리기 거리

journal.window.body.metric.distance.cycling = 자전거 주행 거리

journal.window.body.metric.distance.swimming = 수영 거리

journal.window.body.metric.flights.climbed = 오른 층수

journal.window.body.metric.headache = 두통

journal.window.body.metric.dietary.water = 수분 섭취량

journal.window.body.metric.dietary.caffeine = 카페인 섭취량

journal.window.body.metric.dietary.energy.consumed = 섭취 에너지

journal.window.body.metric.daily.readiness = 일일 준비도

journal.window.body.metric.daily.sleep = 일일 수면

journal.window.body.metric.daily.movement = 일일 활동량

journal.window.body.metric.daily.stress = 일일 스트레스

journal.window.body.metric.daily.resilience = 일일 회복력

journal.window.body.metric.cardiovascular.age = 심혈관 나이

journal.window.body.metric.daily.summary = 일일 요약

journal.window.body.metric.sleep.scores = 수면 점수

journal.window.body.metric.hydration = 수분 섭취

journal.window.body.metric.fitness.age = 피트니스 연령

journal.window.body.metric.menstrual.cycle.summary = 생리 주기 요약

journal.window.body.metric.menstrual.cycle.day = 생리 주기 일차

journal.window.body.metric.nutrition = 영양
