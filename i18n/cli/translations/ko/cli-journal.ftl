journal.cli.about.os.release.unavailable = about: { $release_file } 파일을 사용할 수 없습니다: { $error }

journal.cli.about.resource.unavailable = 저널 정보를 읽지 못했습니다. 내 저널이 실행 중인지 확인한 다음 다시 시도하세요.

journal.cli.about.usage.journal = usage: { $syntax }

journal.cli.about.usage.remote = usage: { $syntax }

journal.cli.client.date.short = { $month } { $day }일 ({ $weekday })

journal.cli.client.date.short.year = '{ $year }년 { $month } { $day }일 ({ $weekday })

journal.cli.client.erase.backups.conflict = 오류: { $from_backups } 또는 { $skip_backups } 중 하나만 선택하세요.

journal.cli.client.erase.backups.missing = 오류: 백업이 설정되지 않아 이 항목을 제거할 백업이 없습니다.

journal.cli.client.erase.backups.next = 다음으로 백업에서 이 항목을 제거합니다.

journal.cli.client.erase.backups.resume = 백업을 재개하면 백업에서 이 항목을 제거합니다.

journal.cli.client.erase.backups.unavailable.here = 오류: 내 저널은 백업에서 항목을 제거할 수 없습니다. 내 저널에서만 영구 삭제하려면 { $skip_backups } 옵션을 전달하세요.

journal.cli.client.erase.backups.unchecked = 오류: 방금 내 저널이 백업을 확인하지 못했습니다. 다시 시도하거나, 백업에서 제거하지 않고 영구 삭제하려면 { $skip_backups } 옵션을 전달하세요.

journal.cli.client.error.detail = 오류: { $detail }

journal.cli.client.error.malformed = 저널 응답을 읽지 못했습니다.

journal.cli.client.error.not.set.up = 내 저널이 아직 설정되지 않았습니다. 초기 설정을 마친 다음 다시 시도하세요.

journal.cli.client.error.port.closed = 이 포트를 통한 로컬 접근이 닫혀 있습니다. 내 저널을 실행하는 계정을 사용하고, 올바른 저널이 선택되었는지 확인한 다음 { $variable } 없이 다시 시도하세요.

journal.cli.client.error.target.unavailable = 선택한 저널에 연결하지 못했습니다. 저널이 실행 중인지, 소켓이나 포트가 그 저널의 것인지 확인하세요. TCP 포트를 선택하려면 { $variable } 값을 설정하세요.

journal.cli.client.error.target.unavailable.v2 = 선택한 저널에 연결하지 못했습니다. 내 저널이 실행 중인지 확인하거나({ $up_cmd } 명령 실행, 저널 앱 열기, { $doctor_cmd } 명령으로 확인), { $variable } 값을 설정해 TCP 포트를 선택하세요. 코딩 에이전트를 연결하려면 { $mcp_cmd } 명령을 실행하세요.

journal.cli.client.error.timeout = 저널이 제시간에 응답하지 않았습니다.

journal.cli.client.error.unreachable = { $http } 통신으로 내 저널에 연결하지 못했습니다.

journal.cli.client.error.unreachable.v2 = { $http } 통신으로 내 저널에 연결하지 못했습니다. 내 저널이 실행 중인지 확인하세요({ $up_cmd } 명령 실행, 저널 앱 열기, { $doctor_cmd } 명령으로 확인). 코딩 에이전트를 연결하려면 { $mcp_cmd } 명령을 실행하세요.

journal.cli.client.error.unreadable = 저널이 읽을 수 없는 오류를 반환했습니다.

journal.cli.client.lock.acquire = 사이드카 잠금을 획득하지 못했습니다: { $error }

journal.cli.client.lock.open = 잠금 파일을 열 수 없습니다: { $error }

journal.cli.client.missing.argument = 오류: { $argument } 인수가 없습니다

journal.cli.client.network.cli.pair.join.hint = 다음 명령으로 이 기기를 연결하세요:

journal.cli.client.network.cli.pair.local.network.closed = 페어링을 시작할 수 없습니다. 내 저널이 내 네트워크의 기기에 닫혀 있습니다. 내 네트워크를 통해 다른 기기를 페어링하려면 `{ $call_open }` 명령을 실행하세요. 또는 비공개 네트워크를 켜서 릴레이를 통해 페어링하세요.

journal.cli.client.network.cli.pair.no.lan.address = 페어링을 시작할 수 없습니다. 내 저널에 연결할 수 있는 네트워크 주소가 아직 없습니다. 어디서나 페어링하려면 비공개 네트워크를 켜세요. 또는 이 기기를 집 네트워크에 연결하세요.

journal.cli.client.network.clients.empty = 승인된 클라이언트가 없습니다.

journal.cli.client.network.clients.seen = { $fingerprint }  { $label }  마지막으로 확인됨: { $when }

journal.cli.client.network.device.fingerprint.absent = 이 지문의 페어링된 기기가 없습니다: { $fingerprint }

journal.cli.client.network.device.label.absent = 이 레이블의 페어링된 기기가 없습니다: { $label }

journal.cli.client.network.device.label.cleared = 기기 레이블 설정됨: (지워짐)

journal.cli.client.network.device.label.set = 기기 레이블 설정됨: { $label }

journal.cli.client.network.devices.empty = 아직 페어링된 기기가 없습니다.

journal.cli.client.network.devices.seen = - { $label } · 추가: { $added } · 마지막으로 확인됨: { $seen } [{ $fingerprint }]

journal.cli.client.network.devices.total = 페어링된 기기: { $total }

journal.cli.client.network.journal.id = 저널 ID:        { $id }

journal.cli.client.network.label.options = 오류: { $label } 또는 { $clear } 중 하나를 지정하세요

journal.cli.client.network.linked.systems.heading = 페어링된 시스템:

journal.cli.client.network.listen.state = { $protocol } 상태: (실시간 상태는 { $convey } { $path } 경로에서 조회)

journal.cli.client.network.local.network.open = 내 저널이 내 네트워크의 기기에 열려 있습니다. 같은 네트워크의 기기는 내 저널과 직접 페어링할 수 있습니다.

journal.cli.client.network.local.network.this.pc = 내 저널이 내 네트워크의 기기에 닫혀 있습니다. 이 컴퓨터의 { $brand } 앱은 계속 페어링할 수 있으며, 비공개 네트워크가 켜지면 기기도 릴레이를 통해 페어링할 수 있습니다.

journal.cli.client.network.local.network.windows.asks = windows에서 journal 앱이 네트워크를 사용할 수 있는지 물을 수 있습니다. 표준 계정에서는 관리자가 허용해야 합니다. windows가 묻지 않았는데도 기기가 여전히 내 저널에 연결할 수 없다면, 이전에 windows에서 한 선택이 journal 앱을 차단하고 있을 수 있습니다. 관리자가 { $security } 앱의 { $firewall } 항목에서 허용할 수 있습니다.

journal.cli.client.network.mark.none = 내 저널의 신원은 초기 설정 중 표식을 확정할 때 만들어집니다.

journal.cli.client.network.mark.unavailable = 내 저널의 표식: 지금은 사용할 수 없음

journal.cli.client.network.observer.pause = { $verb } 명령은 아직 사용할 수 없습니다.

journal.cli.client.network.operation = 작업: { $phase }

journal.cli.client.network.option.float = 오류: 옵션에는 부동 소수점 값이 필요합니다.

journal.cli.client.network.pair.complete = 페어링 요청이 완료되었습니다. 기기가 `{ $command }` 목록에 표시됩니다.

journal.cli.client.network.pair.device = 기기: { $device }

journal.cli.client.network.pair.expired = 시간이 초과되었습니다. 페어링 코드가 만료되었습니다.

journal.cli.client.network.pair.fingerprint = { $ca } 지문: { $algorithm }{ $fingerprint }

journal.cli.client.network.pair.link = { $token }: { $link }

journal.cli.client.network.pair.mark = 표식: { $mark }

journal.cli.client.network.pair.paired = 페어링됨: { $label }

journal.cli.client.network.pair.result.date = { $indent }페어링 시각:{ $indent }{ $date }

journal.cli.client.network.pair.result.fingerprint = { $indent }지문:         { $fingerprint }

journal.cli.client.network.pair.wait = 페어링할 시스템을 기다리는 중…

journal.cli.client.network.portal.approve = 계속해서 승인하기 → { $url }

journal.cli.client.network.posture.direct = 연결 방식: 직접

journal.cli.client.network.posture.private = 연결 방식: 비공개 네트워크

journal.cli.client.network.private.enrolled = 등록됨: 예

journal.cli.client.network.private.link.needs.subscription = 비공개 네트워크가 아직 켜지지 않았습니다. 동의는 저장되었습니다. 서비스 포털에서 켜기를 마친 다음 여기에서 다시 켜세요:

journal.cli.client.network.private.link.setting.up = 비공개 네트워크 설정 중...

journal.cli.client.network.private.link.subscribing = 비공개 네트워크가 아직 켜지지 않았습니다. 동의는 저장되었습니다. 한 시간 안에 서비스 포털에서 켜기를 마치면 내 저널이 알아서 이어받습니다:

journal.cli.client.network.private.state.enabled = 상태: 켜짐

journal.cli.client.network.private.state.inconsistent = 상태: 복구 필요

journal.cli.client.network.private.state.not.enabled = 상태: 꺼짐

journal.cli.client.network.private.state.other = 상태: { $state }

journal.cli.client.network.private.state.unknown = 상태: 알 수 없음

journal.cli.client.network.private.unenrolled = 등록됨: 아니요

journal.cli.client.network.reach.direct = 연결 방식: 직접

journal.cli.client.network.reach.private = 연결 방식: 비공개 네트워크

journal.cli.client.network.relay.url = 릴레이 URL: { $url }

journal.cli.client.network.role.invalid = 잘못된 역할입니다. 다음 중 하나여야 합니다: { $phone }, { $observer }

journal.cli.client.network.status.enrolled = 등록됨:          예

journal.cli.client.network.status.network.enabled = 비공개 네트워크: 켜짐

journal.cli.client.network.status.network.inconsistent = 비공개 네트워크: 복구 필요

journal.cli.client.network.status.network.not.enabled = 비공개 네트워크: 꺼짐

journal.cli.client.network.status.network.other = 비공개 네트워크: { $state }

journal.cli.client.network.status.network.unknown = 비공개 네트워크: 알 수 없음

journal.cli.client.network.status.relay = 릴레이 URL:      { $url }

journal.cli.client.network.status.relay.absent = 릴레이 URL:      없음

journal.cli.client.network.status.unenrolled = 등록됨:          아니요

journal.cli.client.network.time.day = { $quantity ->
   *[other] { $quantity }일 전
}

journal.cli.client.network.time.hour = { $quantity ->
   *[other] { $quantity }시간 전
}

journal.cli.client.network.time.minute = { $quantity ->
   *[other] { $quantity }분 전
}

journal.cli.client.network.time.month = { $quantity ->
   *[other] { $quantity }개월 전
}

journal.cli.client.network.time.second = { $quantity ->
   *[other] { $quantity }초 전
}

journal.cli.client.network.time.week = { $quantity ->
   *[other] { $quantity }주 전
}

journal.cli.client.network.timeout.integer = 오류: { $flag } 옵션에는 정수가 필요합니다.

journal.cli.client.network.unpaired = 페어링이 해제되었습니다.

journal.cli.client.option.required = 오류: { $option } 옵션이 필요합니다.

journal.cli.client.option.unknown = 오류: 알 수 없는 옵션: { $option }.

journal.cli.client.option.value = 오류: { $option } 옵션에는 인수가 필요합니다.

journal.cli.client.port.invalid = { $variable } 값은 1~65535 사이의 정수여야 합니다.

journal.cli.client.qr.too.large = 링크가 너무 길어 터미널 { $qr } 코드로 표시할 수 없습니다. 위의 링크를 복사하세요.

journal.cli.client.stdin.read = 네이티브 { $brand } { $input } 읽기 실패: { $error }

journal.cli.client.transport.timeout = { $method } { $path } 요청이 로컬 { $service } 제한 시간을 초과했습니다 (connect={ $connect }s, read={ $read }s, total={ $total }s)

journal.cli.client.transport.timeout.open = { $method } { $path } 요청이 로컬 { $service } 제한 시간을 초과했습니다 (connect={ $connect }s, read=none, total=none)

journal.cli.client.trash.moved = '{ $name }' 항목을 휴지통으로 옮겼습니다.

journal.cli.client.trash.moved.day = '{ $name }' 항목을 휴지통으로 옮겼습니다. 복원하지 않으면 { $day }에 영구 삭제됩니다.

journal.cli.client.trash.moved.failed = '{ $name }' 항목을 휴지통으로 옮겼습니다. 지금은 영구 삭제하지 못했습니다.

journal.cli.client.trash.moved.failed.day = '{ $name }' 항목을 휴지통으로 옮겼습니다. 지금은 영구 삭제하지 못했습니다. 복원하지 않으면 { $day }에 영구 삭제됩니다.

journal.cli.grab.alternatives.days = 사용할 수 있는 날짜 (가장 가까운 5일):

journal.cli.grab.alternatives.screens = { $day }/{ $stream }/{ $segment }에서 사용할 수 있는 화면:

journal.cli.grab.alternatives.segments = { $day }/{ $stream }에서 사용할 수 있는 구간:

journal.cli.grab.alternatives.streams = { $day }에서 사용할 수 있는 스트림:

journal.cli.grab.error.captured.not.analyzed = { $segment } 구간의 화면 { $screen }: 동영상은 있지만 분석이 없습니다

journal.cli.grab.error.day.not.found = 날짜를 찾지 못했습니다: { $day }

journal.cli.grab.error.decode.failed.ids = 프레임 ID를 디코딩하지 못했습니다: { $ids }

journal.cli.grab.error.decode.invalid.rgb = 동영상을 디코딩하지 못했습니다: 잘못된 RGB 프레임

journal.cli.grab.error.decode.no.video = 동영상을 디코딩하지 못했습니다: 동영상 스트림 없음

journal.cli.grab.error.decode.video = 동영상을 디코딩하지 못했습니다: { $error }

journal.cli.grab.error.decoder.init = 동영상 디코더를 초기화하지 못했습니다: { $error }

journal.cli.grab.error.force.requires.out = { $force_flag } 플래그에는 { $out_flag } 플래그가 필요합니다

journal.cli.grab.error.frame.id.positive = 프레임 ID는 양의 정수여야 합니다. 입력값: '{ $token }'

journal.cli.grab.error.frame.id.unique = 프레임 ID는 서로 달라야 합니다: { $frame_id }

journal.cli.grab.error.frame.not.found = { $segment } 구간의 { $screen } 화면에서 프레임 ID를 찾지 못했습니다: { $frame_id }

journal.cli.grab.error.invalid.frame.id = 잘못된 프레임 ID

journal.cli.grab.error.invalid.level4 = 잘못된 4단계 페이로드

journal.cli.grab.error.invalid.level5a = 잘못된 5a단계 페이로드

journal.cli.grab.error.invalid.render.payload = 잘못된 렌더링 페이로드

journal.cli.grab.error.invalid.segment.key = { $segment } 구간은 올바른 { $format } 키가 아닙니다

journal.cli.grab.error.io = { $path } 경로에 접근하지 못했습니다: { $error }

journal.cli.grab.error.legacy.schema = 화면 파일이 frame_id 이전 스키마를 사용하므로 프레임을 선택할 수 없습니다

journal.cli.grab.error.multiple.ids.require.out = 프레임 ID를 여러 개 지정하려면 { $out_flag } 플래그가 필요합니다

journal.cli.grab.error.out.exists = 출력 경로가 이미 있습니다 ({ $force_flag } 플래그 사용): { $paths }

journal.cli.grab.error.out.extension = { $out_flag } 값은 다음 확장자로 끝나야 합니다: { $extensions }

journal.cli.grab.error.out.filename = 출력 경로에 올바른 파일 이름이 없습니다

journal.cli.grab.error.out.requires.five.tokens = { $out_flag } 플래그에는 날짜, 스트림, 구간, 화면, 프레임 ID가 필요합니다

journal.cli.grab.error.save.image = 이미지를 저장하지 못했습니다: { $error }

journal.cli.grab.error.screen.not.found = { $day }/{ $stream }/{ $segment }에서 화면을 찾지 못했습니다: { $screen }

journal.cli.grab.error.segment.not.found = { $day }/{ $stream }에서 구간을 찾지 못했습니다: { $segment }

journal.cli.grab.error.segment.two.folders = { $day }에 { $segment } 구간의 폴더가 두 개 있고, 두 폴더에 모두 화면이 있습니다. grab 명령으로는 어느 쪽이 필요한지 알 수 없으므로, 폴더 하나를 직접 여세요:

journal.cli.grab.error.stream.not.found = { $day }에서 스트림을 찾지 못했습니다: { $stream }

journal.cli.grab.error.timestamp.finite = 타임스탬프는 유한한 값이어야 합니다

journal.cli.grab.error.timestamp.invalid = 잘못된 타임스탬프

journal.cli.grab.error.timestamp.range = 타임스탬프가 범위를 벗어났습니다

journal.cli.grab.error.too.many.tokens = grab 명령은 위치 인수를 최대 5개까지 받습니다: day stream segment screen frame-id

journal.cli.grab.error.unsupported.level = 지원하지 않는 출력 단계

journal.cli.grab.error.unsupported.level.named = 지원하지 않는 출력 단계: { $level }

journal.cli.grab.error.video.missing = { $segment } 구간의 화면 { $screen }: 원본 동영상을 찾지 못했습니다

journal.cli.grab.error.video.missing.with.reason = { $reason }. 메타데이터는 다음 명령으로 계속 볼 수 있습니다: { $command }

journal.cli.grab.frame.note.error = 오류: { $text }

journal.cli.grab.header.abs.time = 절대 시각

journal.cli.grab.header.connector = 커넥터

journal.cli.grab.header.day = 날짜

journal.cli.grab.header.end = 끝

journal.cli.grab.header.frame.id = 프레임 ID

journal.cli.grab.header.frames.analyzed = 분석된 프레임

journal.cli.grab.header.notes = 참고

journal.cli.grab.header.position = 위치

journal.cli.grab.header.primary = 주 분류

journal.cli.grab.header.screen = 화면

journal.cli.grab.header.screens = 화면

journal.cli.grab.header.segment = 구간

journal.cli.grab.header.segments = 구간

journal.cli.grab.header.start = 시작

journal.cli.grab.header.status = 상태

journal.cli.grab.header.stream = 스트림

journal.cli.grab.header.streams = 스트림

journal.cli.grab.header.timestamp = 타임스탬프

journal.cli.grab.level4.empty = 이 화면의 분석에 조건에 맞는 프레임이 없습니다.

journal.cli.grab.level4.footer = 살펴보기:     { $inspect_command }{ $line_break }하나 저장:    { $save_one_command }{ $line_break }여러 개 저장: { $save_many_command }{ $line_break }{ $line_break }추출 방식:{ $line_break }  프레임을 저장할 때 grab 명령은 동영상을 처음부터 요청한 frame_id 중{ $line_break }  가장 큰 값까지 디코딩합니다. 7,12,23번 프레임을 함께 저장해도 23번 프레임만{ $line_break }  저장할 때와 디코딩하는 프레임 수는 같습니다. 같은 화면의 프레임은{ $line_break }  함께 요청하세요. 여러 장을 저장할 때도 PATH에는 이미지 파일 이름을 쓰세요.

journal.cli.grab.level4.legacy = 분석된 프레임 0개: 파일이 frame_id 이전 스키마를 사용합니다

journal.cli.grab.level4.missing.video = 저장 모드를 사용할 수 없습니다: { $reason }.{ $line_break }위의 프레임 메타데이터는 계속 읽을 수 있습니다.{ $line_break }{ $line_break }살펴보기: { $command }

journal.cli.grab.level5a.footer = 저장: { $save_command }{ $line_break }일괄: { $batch_command }

journal.cli.grab.level5a.frame = 프레임: { $value }

journal.cli.grab.level5a.jsonl = JSONL: { $value }

journal.cli.grab.level5a.notes = 참고: { $value }

journal.cli.grab.level5a.screen = 화면: { $value }

journal.cli.grab.level5a.time = 시각: { $value }

journal.cli.grab.level5a.video = 동영상: { $value }

journal.cli.grab.missing.reason.offload = 백업이 사본을 만든 뒤 소유자가 원본 동영상을 삭제했습니다

journal.cli.grab.missing.reason.owner = 소유자가 원본 동영상을 삭제했습니다

journal.cli.grab.missing.reason.policy = 보존 설정에 따라 표시된 원본 동영상을 소유자가 삭제했습니다

journal.cli.grab.missing.reason.trash = 원본 동영상이 휴지통에 있으며, 설정에서 복원할 수 있습니다

journal.cli.grab.missing.reason.unknown = 원본 동영상이 더 이상 내 저널에 없습니다

journal.cli.grab.next = 다음: { $command }

journal.cli.grab.saved = 저장됨: { $path }

journal.cli.grab.status.analyzed = 분석됨

journal.cli.grab.status.captured = 동영상 저장됨, 분석 없음

journal.cli.grab.status.missing.offload = 분석됨, 백업이 사본을 만든 뒤 소유자가 원본 동영상을 삭제함

journal.cli.grab.status.missing.owner = 분석됨, 소유자가 원본 동영상을 삭제함

journal.cli.grab.status.missing.policy = 분석됨, 보존 설정에 따라 표시된 원본 동영상을 소유자가 삭제함

journal.cli.grab.status.missing.trash = 분석됨, 원본 동영상이 휴지통에 있음

journal.cli.grab.status.missing.unknown = 분석됨, 원본 동영상이 더 이상 내 저널에 없음

journal.cli.install.archive.binary = 압축 파일에 { $binary_name } 파일이 없습니다

journal.cli.install.archive.digest = { $algorithm } 불일치: 예상 { $expected }, 실제 { $actual }

journal.cli.install.archive.download = 다운로드 실패: { $message }

journal.cli.install.archive.host = 허용되지 않는 다운로드 호스트: { $host }

journal.cli.install.archive.origin = { $host }에서 다운로드 원본 서버를 사용할 수 없습니다: { $message }

journal.cli.install.archive.path = 압축 파일에 든 파일이 대상 위치를 벗어납니다: { $path }

journal.cli.install.archive.redirect = 다운로드 리디렉션 횟수 제한 초과: { $limit }

journal.cli.install.archive.scheme = { $host } 다운로드에 허용되지 않는 스킴: { $scheme }

journal.cli.install.archive.size = { $quantity ->
   *[other] 다운로드 크기 불일치: 예상 { $expected }바이트, 실제 { $actual }
}

journal.cli.install.archive.userinfo = 다운로드 URL의 호스트 부분에는 사용자 정보가 포함되면 안 됩니다: { $authority }

journal.cli.install.backend.metal = 백엔드를 지정할 때는 값이 "metal"이어야 합니다

journal.cli.install.backend.unavailable = 요청한 로컬 백엔드는 이 플랫폼에서 사용할 수 없습니다

journal.cli.install.component.packaged = 빌드 결함: 이 구성 요소는 패키지 안에 포함되어 제공되며, 다시 시도해도 해결되지 않습니다

journal.cli.install.component.unfetched = 빌드 결함: 이 빌드는 이 구성 요소를 다운로드하지 않으며, 다시 시도해도 해결되지 않습니다

journal.cli.install.coreml.asset.digest = { $file } 파일의 parakeet { $coreml } 자산 다이제스트 불일치: 예상 { $expected }, 실제 { $found }

journal.cli.install.coreml.asset.incomplete = 음성 인식 모델 자산이 불완전합니다

journal.cli.install.coreml.asset.missing = parakeet { $coreml } 자산이 없습니다: { $file }. 다음 명령으로 설치하세요: { $install_command }

journal.cli.install.coreml.asset.read = { $file } 파일을 읽지 못했습니다: { $error }

journal.cli.install.coreml.asset.size = { $file } 파일의 parakeet { $coreml } 자산 크기 불일치: 예상 { $expected }, 실제 { $found }

journal.cli.install.coreml.attempt.changed = 음성 인식 설치 시도가 변경되었습니다.

journal.cli.install.coreml.cache.directory = parakeet { $coreml } 센티널 캐시 디렉터리({ $installed })가 구성된 디렉터리({ $configured })와 일치하지 않습니다

journal.cli.install.coreml.catalog.conflict = { $artifact } 카탈로그 행의 버전이 서로 충돌합니다

journal.cli.install.coreml.catalog.empty = { $artifact } 카탈로그 행을 찾지 못했습니다

journal.cli.install.coreml.catalog.mismatch = parakeet { $coreml } 카탈로그 버전 불일치: 실제 { $found }, 예상 { $expected }

journal.cli.install.coreml.platform = parakeet { $coreml } 모델은 { $host } 환경에서만 지원합니다. 현재 환경: { $os_name }/{ $arch }

journal.cli.install.coreml.publication.lock = 반영 잠금을 획득하지 못했습니다: { $error }

journal.cli.install.coreml.publish.restore = { $error }. 복원 실패: { $restore }

journal.cli.install.coreml.sentinel.not.ready = parakeet { $coreml } 센티널이 준비되지 않았습니다: { $path }. 다음 명령으로 설치하세요: { $install_command }

journal.cli.install.coreml.sentinel.removed = 반영 전에 기존 센티널이 제거되었습니다

journal.cli.install.cuda.integrity = cuda 런타임 무결성 검사 실패

journal.cli.install.disk.insufficient = 모델 다운로드를 마칠 저장 공간이 부족합니다

journal.cli.install.fingerprint.artifact = { $field } 필드가 없습니다

journal.cli.install.fingerprint.backend = 백엔드가 없습니다

journal.cli.install.fingerprint.missing = 시도 지문이 없습니다

journal.cli.install.fingerprint.runtime = 런타임 결과물 키가 없습니다

journal.cli.install.fit.artifact.local = 로컬 제공업체 결과물

journal.cli.install.fit.artifact.parakeet = parakeet.cpp 음성 인식 모델

journal.cli.install.fit.artifact.rfdetr = rf-detr.cpp 결과물

journal.cli.install.fit.check.disk = 디스크

journal.cli.install.fit.check.gpu = GPU

journal.cli.install.fit.check.platform = 플랫폼

journal.cli.install.fit.check.ram = RAM

journal.cli.install.fit.disk.insufficient = { $requirement } 작업에 필요한 디스크 공간 부족 (필요 { $required } GB, 남은 공간 { $available } GB)

journal.cli.install.fit.disk.insufficient.named = { $requirement } 작업에 필요한 디스크 공간 부족 (필요 { $required } GB, 남은 공간 { $available } GB): { $known }

journal.cli.install.fit.disk.insufficient.named.unknown = { $requirement } 작업에 필요한 디스크 공간 부족 (필요 { $required } GB, 남은 공간 { $available } GB): { $known }. 다운로드 크기를 알 수 없음: { $unknown }

journal.cli.install.fit.disk.insufficient.unknown = { $requirement } 작업에 필요한 디스크 공간 부족 (필요 { $required } GB, 남은 공간 { $available } GB). 다운로드 크기를 알 수 없음: { $unknown }

journal.cli.install.fit.disk.item.cuda.tarball = CUDA llama-server 압축 파일

journal.cli.install.fit.disk.item.gguf.model = GGUF 모델

journal.cli.install.fit.disk.item.llama.tarball = llama-server 압축 파일

journal.cli.install.fit.disk.item.mlx.model = MLX 모델

journal.cli.install.fit.disk.item.mmproj = mmproj

journal.cli.install.fit.disk.item.parakeet.model = parakeet GGUF 모델

journal.cli.install.fit.disk.item.rfdetr.cli = rf-detr CLI 바이너리

journal.cli.install.fit.disk.item.rfdetr.model = rf-detr GGUF 모델

journal.cli.install.fit.disk.ok = { $available } GB 남음, 필요한 공간 { $required } GB ({ $requirement })

journal.cli.install.fit.disk.ok.unknown = { $available } GB 남음. 필요한 공간 { $required } GB ({ $requirement }). 다운로드 크기를 알 수 없음: { $unknown }

journal.cli.install.fit.disk.overflow = 사용할 수 있는 디스크 공간 값이 범위를 초과했습니다

journal.cli.install.fit.disk.requirement.bundled = 함께 제공되는 자산 설치

journal.cli.install.fit.disk.requirement.downloads = 크기가 확인된 다운로드

journal.cli.install.fit.disk.unavailable = { $path } 경로에서 사용할 수 있는 디스크 공간을 확인하지 못했습니다: { $error }

journal.cli.install.fit.disk.unavailable.unknown = { $path } 경로에서 사용할 수 있는 디스크 공간을 확인하지 못했습니다: { $error }. 다운로드 크기를 알 수 없음: { $unknown }

journal.cli.install.fit.disk.unsupported = 이 플랫폼에서는 디스크 공간 검사를 지원하지 않습니다

journal.cli.install.fit.gpu.cuda.memory.unknown = 확정된 백엔드는 { $backend }입니다: { $reason }. GPU 메모리를 알 수 없습니다

journal.cli.install.fit.gpu.cuda.ok = CUDA 백엔드 선택됨: { $reason }

journal.cli.install.fit.gpu.cuda.ok.cpu = CUDA 백엔드 선택됨: { $reason }. 모델은 GPU에서 실행되며, 이 컴퓨터에서는 전사가 CPU에서 실행됩니다

journal.cli.install.fit.gpu.cuda.ok.unified = CUDA 백엔드 선택됨: { $reason }. GPU 등급을 정하는 메모리로 시스템의 MemAvailable 값을 사용합니다

journal.cli.install.fit.gpu.cuda.ok.unified.cpu = CUDA 백엔드 선택됨: { $reason }. GPU 등급을 정하는 메모리로 시스템의 MemAvailable 값을 사용합니다. 모델은 GPU에서 실행되며, 이 컴퓨터에서는 전사가 CPU에서 실행됩니다

journal.cli.install.fit.gpu.cuda.probe.unavailable = NVIDIA GPU 점검을 사용할 수 없습니다. 확정된 백엔드는 { $backend }입니다: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar = { $name } GPU의 메모리는 { $available } GB입니다. 함께 제공되는 로컬 모델에는 최소 6 GB가 필요합니다. 확정된 백엔드는 { $backend }입니다: { $reason }

journal.cli.install.fit.gpu.vulkan.below.bar.cpu = { $name } GPU의 메모리는 { $available } GB입니다. 함께 제공되는 로컬 모델에는 최소 6 GB가 필요합니다. 확정된 백엔드는 { $backend }입니다: { $reason }. 모델은 GPU에서 실행되며, 이 컴퓨터에서는 전사가 CPU에서 실행됩니다

journal.cli.install.fit.gpu.vulkan.eligible = Vulkan GPU 선택됨: { $name }. 확정된 백엔드는 { $backend }입니다: { $reason }

journal.cli.install.fit.gpu.vulkan.eligible.cpu = Vulkan GPU 선택됨: { $name }. 확정된 백엔드는 { $backend }입니다: { $reason }. 모델은 GPU에서 실행되며, 이 컴퓨터에서는 전사가 CPU에서 실행됩니다

journal.cli.install.fit.gpu.vulkan.memory.unknown = GPU 메모리를 읽지 못했습니다. 확정된 백엔드는 { $backend }입니다: { $reason }

journal.cli.install.fit.gpu.vulkan.no.hardware = 선택된 하드웨어 Vulkan GPU가 없습니다. 확정된 백엔드는 { $backend }입니다: { $reason }

journal.cli.install.fit.gpu.vulkan.probe.incomplete = Vulkan GPU 점검이 완료되지 않았습니다. 확정된 백엔드는 { $backend }입니다: { $reason }

journal.cli.install.fit.header = { $artifact } 적합성 확인: { $overall }

journal.cli.install.fit.platform.embedded.blocked = 저널 앱은 이 로컬 런타임을 제공하지 않습니다

journal.cli.install.fit.platform.embedded.ok = 로컬 런타임이 저널 앱에 포함되어 있습니다

journal.cli.install.fit.platform.llama.blocked = { $key } 플랫폼용으로 고정된 llama-server 빌드 결과물이 없습니다

journal.cli.install.fit.platform.llama.ok = { $key } 플랫폼용으로 고정된 llama-server 빌드 결과물을 사용할 수 있습니다

journal.cli.install.fit.platform.mlx.blocked = MLX에는 Apple silicon의 macos가 필요합니다. 현재 환경: { $os }/{ $arch }

journal.cli.install.fit.platform.mlx.ok = MLX 런타임이 저널에 포함되어 있습니다

journal.cli.install.fit.platform.parakeet.ok = { $key } 플랫폼용으로 고정된 parakeet.cpp 음성 인식 모델을 사용할 수 있습니다

journal.cli.install.fit.platform.rfdetr.blocked = rf-detr.cpp에는 darwin/arm64, linux/x86_64 또는 linux/arm64 환경이 필요합니다. 현재 환경: { $os }/{ $arch }

journal.cli.install.fit.platform.rfdetr.ok = { $key } 플랫폼용으로 고정된 rf-detr.cpp 빌드 결과물을 사용할 수 있습니다

journal.cli.install.fit.platform.rfdetr.windows.ok = { $os }/{ $arch } 환경에서 서명된 rf-detr.cpp 패키지 페이로드를 지원합니다

journal.cli.install.fit.platform.windows.llama.blocked = llama-server에는 지원되는 windows 아키텍처가 필요합니다. 현재 환경: { $os }/{ $arch }

journal.cli.install.fit.platform.windows.llama.ok = windows/{ $arch } 환경에서 서명된 llama-server 패키지 페이로드를 지원합니다

journal.cli.install.fit.ram.insufficient = { $model } 모델에 필요한 RAM 부족 (필요 { $required } GB, 사용 가능 { $available } GB)

journal.cli.install.fit.ram.ok = 사용 가능한 메모리 { $available } GB가 { $model } 모델의 요구 사항인 { $required } GB를 충족합니다

journal.cli.install.fit.ram.unknown = { $model } 모델에 사용할 수 있는 메모리를 확인하지 못했습니다

journal.cli.install.fit.row = [{ $severity }] { $name }: { $detail }

journal.cli.install.fit.severity.blocked = 차단

journal.cli.install.fit.severity.ok = 정상

journal.cli.install.fit.severity.unknown = 알 수 없음

journal.cli.install.fit.severity.warning = 경고

journal.cli.install.hardware.apple.memory = 로컬 생각에는 최소 { $minimum }의 메모리가 필요합니다

journal.cli.install.hardware.memory.minimum = { $available_bytes ->
   *[other] 기기 로컬 { $vram } 용량이 최솟값 { $minimum } 미만입니다: { $available_bytes }바이트
}

journal.cli.install.hardware.memory.unknown = { $vulkan } 점검에서 메모리 정보를 얻지 못했습니다

journal.cli.install.hardware.no.hardware = 하드웨어 { $vulkan } GPU를 찾지 못했습니다

journal.cli.install.hardware.probe.required = Windows에서는 { $vulkan } GPU 확인 결과가 필요합니다

journal.cli.install.lease.held = { $provider } 설치 잠금이 이미 사용 중입니다

journal.cli.install.lease.regular = 설치 잠금이 일반 파일이 아닙니다

journal.cli.install.member.cuda.arch = 지원하지 않는 cuda 아키텍처: { $arch }

journal.cli.install.member.cuda.arch.key = 지원하지 않는 cuda 아키텍처 키: { $artifact_key }

journal.cli.install.member.cuda.missing = 필수 cuda 파일이 없습니다: { $name }

journal.cli.install.member.cuda.regular = 필수 cuda 파일이 일반 파일이 아닙니다: { $name }

journal.cli.install.member.link.broken = { $name } 링크 체인에 끊어진 링크가 있습니다

journal.cli.install.member.link.cycle = { $name } 링크가 순환합니다

journal.cli.install.member.link.missing = 필수 링크 파일이 없습니다: { $name }

journal.cli.install.member.link.read = { $name } 링크를 읽을 수 없습니다: { $error }

journal.cli.install.member.link.regular = { $name } 링크가 일반 파일로 이어지지 않습니다

journal.cli.install.member.link.target = { $name } 링크 대상 불일치: 예상 { $target }, 실제 { $found }

journal.cli.install.member.link.type = 필수 링크 파일이 심볼릭 링크가 아닙니다: { $name }

journal.cli.install.member.link.unreadable = { $name } 링크 체인의 링크를 읽을 수 없습니다

journal.cli.install.member.regular.missing = 필수 일반 파일이 없습니다: { $name }

journal.cli.install.member.regular.type = 필수 일반 파일이 일반 파일이 아닙니다: { $name }

journal.cli.install.metal.platform = { $key } 환경에서는 { $metal } 로컬 추론을 지원하지 않습니다

journal.cli.install.mlx.digest.read = { $file } 파일에서 { $function } 실패: { $error }

journal.cli.install.mlx.directory.explicit = 지정한 { $mlx } 모델 디렉터리가 존재하지 않습니다: { $path }

journal.cli.install.mlx.directory.invalid = 모델 디렉터리가 디렉터리가 아닙니다: { $path }

journal.cli.install.mlx.directory.override = { $env } 경로가 존재하지 않습니다: { $path }

journal.cli.install.mlx.directory.read = 모델 디렉터리를 읽을 수 없습니다: { $error }

journal.cli.install.mlx.directory.unset = { $env } 값이 설정되지 않았거나 디렉터리가 아닙니다

journal.cli.install.mlx.entry.read = 항목을 읽지 못했습니다: { $error }

journal.cli.install.mlx.file.digest = { $file } 파일의 sha256 불일치: 예상 { $expected }, 실제 { $actual }

journal.cli.install.mlx.file.missing = 필수 파일이 없습니다: { $file }

journal.cli.install.mlx.file.regular = 일반 파일이 아닙니다: { $file }

journal.cli.install.mlx.file.size = { $file } 파일의 크기 불일치: 예상 { $expected }, 실제 { $actual }

journal.cli.install.mlx.helper.explicit = 지정한 { $mlx } 보조 프로그램이 올바르지 않거나 { $library } 파일이 없습니다: { $path }

journal.cli.install.mlx.helper.invalid = 보조 프로그램 바이너리가 올바르지 않습니다: { $path }

journal.cli.install.mlx.helper.missing = { $library } 리소스 번들이 있는 { $helper } 실행 파일을 찾지 못했습니다

journal.cli.install.mlx.helper.override = { $env } 값이 올바르지 않거나 { $library } 파일이 없습니다: { $path }

journal.cli.install.mlx.input.extra = 검증되지 않은 추가 모델 입력: { $file }

journal.cli.install.mlx.metadata.read = { $file } 파일의 메타데이터를 읽을 수 없습니다: { $error }

journal.cli.install.mlx.override.failed = { $mlx } 재정의 검증을 통과하지 못했습니다

journal.cli.install.mlx.pins.empty = 고정값 목록이 비어 있습니다

journal.cli.install.mlx.pins.missing = 제공된 고정값이 없습니다

journal.cli.install.mlx.platform = { $mlx }에는 { $os } 환경이 필요합니다

journal.cli.install.mlx.type.read = 파일 유형을 읽지 못했습니다: { $error }

journal.cli.install.pdfium.windows.executable.location = 실행 중인 저널 실행 파일이 패키지 bin 디렉터리에 없습니다: { $path }

journal.cli.install.pdfium.windows.executable.parent = 실행 중인 저널 실행 파일에 상위 디렉터리가 없습니다: { $path }

journal.cli.install.pdfium.windows.executable.read = 실행 중인 저널 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.install.pdfium.windows.package.root = 패키지 bin 디렉터리에 패키지 루트가 없습니다: { $path }

journal.cli.install.pdfium.windows.payload.refuses = 서명된 PDF 앱 페이로드가 { $member } 파일을 거부합니다: { $error }

journal.cli.install.pdfium.windows.payload.verify = 서명된 PDF 앱 페이로드를 검증하지 못했습니다: { $error }

journal.cli.install.pdfium.windows.runtime = Windows PDF 패키지 검증에는 Windows 런타임이 필요합니다

journal.cli.install.pin.missing = { $key } 항목의 고정값이 없습니다

journal.cli.install.registry.artifact.ambiguous = 카탈로그에 일치하는 { $unit } 빌드 결과물이 여러 개 있습니다

journal.cli.install.registry.artifact.missing = 카탈로그에 일치하는 { $unit } 빌드 결과물이 없습니다

journal.cli.install.registry.platform = { $key } 항목에 대응하는 카탈로그 플랫폼이 없습니다

journal.cli.install.rfdetr.asset.missing = rf-detr 자산이 없습니다: { $label }

journal.cli.install.rfdetr.binary.missing = 추출한 압축 파일에 { $binary } 파일이 없었습니다

journal.cli.install.rfdetr.bundled.missing = 함께 제공되는 rf-detr 자산이 없습니다: { $filename }. 저널 패키지를 다시 설치하세요

journal.cli.install.rfdetr.contract.missing = 컴파일된 rf-detr 전달 규약이 없습니다

journal.cli.install.rfdetr.contract.slot = 컴파일된 rf-detr 전달 규약 자리 불일치: 예상 { $expected }, 실제 { $actual }

journal.cli.install.rfdetr.member.mismatch = rf-detr 바이너리 파일 불일치: 예상 { $expected }, 실제 { $actual }

journal.cli.install.rfdetr.member.outside = rf-detr 바이너리가 추출 루트 밖에 있었습니다: { $error }

journal.cli.install.rfdetr.probe.failed = rf-detr 엔진 점검 실패: { $result }

journal.cli.install.rfdetr.sha256.mismatch = { $label } 항목의 sha256 불일치

journal.cli.install.rfdetr.sidecar.invalid = 잘못된 rf-detr 사이드카: { $path }: { $error }

journal.cli.install.rfdetr.sidecar.mismatch = rf-detr 사이드카가 고정된 빌드 결과물과 일치하지 않습니다

journal.cli.install.rfdetr.sidecar.missing = rf-detr 사이드카가 없습니다: { $path }

journal.cli.install.rfdetr.size.mismatch = { $label } 항목의 크기 불일치: 예상 { $expected }, 실제 { $actual }

journal.cli.install.rfdetr.windows.detect.failed = rfdetr-cli 감지 실패

journal.cli.install.rfdetr.windows.executable.location = 실행 중인 저널 실행 파일이 패키지 bin 디렉터리에 없습니다: { $path }

journal.cli.install.rfdetr.windows.executable.parent = 실행 중인 저널 실행 파일에 상위 디렉터리가 없습니다

journal.cli.install.rfdetr.windows.executable.read = 실행 중인 저널 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.install.rfdetr.windows.package.root = 패키지 bin 디렉터리에 패키지 루트가 없습니다

journal.cli.install.rfdetr.windows.result.limit = RF-DETR 결과가 바이트 제한을 초과했습니다

journal.cli.install.rfdetr.windows.runtime = Windows RF-DETR 패키지 검증에는 Windows 런타임이 필요합니다

journal.cli.install.rfdetr.windows.verify.failed = Windows RF-DETR 패키지를 검증하지 못했습니다: { $error }

journal.cli.install.runtime.unavailable = 저널 앱은 이 로컬 런타임을 제공하지 않습니다

journal.cli.install.speech.platform = { $os_name }/{ $arch } 환경에서는 { $program } 엔진을 지원하지 않습니다

journal.cli.install.staging.binary.parent = 바이너리에 상위 디렉터리가 없습니다

journal.cli.install.staging.bundle.occupied = 번들 대상 위치가 이미 존재합니다: { $path }

journal.cli.install.staging.target.name = 대상에 파일 이름이 없습니다

journal.cli.install.staging.target.parent = 대상에 상위 디렉터리가 없습니다

journal.cli.install.status.conflict.different.attempt.while.install.in.flight = 설치 상태 충돌: 설치가 진행 중인데 다른 시도가 있습니다

journal.cli.install.status.conflict.illegal.install.status.transition = 설치 상태 충돌: 허용되지 않는 설치 상태 전환입니다

journal.cli.install.status.conflict.install.attempt.id.changed = 설치 상태 충돌: 설치 시도 ID가 변경되었습니다

journal.cli.install.status.conflict.install.attempt.is.no.longer.in.flight = 설치 상태 충돌: 설치 시도가 더 이상 진행 중이 아닙니다

journal.cli.install.status.conflict.install.progress.can.only.be.bumped.for = 설치 상태 충돌: 설치 진행 상황은 진행 중 상태에서만 올릴 수 있습니다

journal.cli.install.status.conflict.install.target.fingerprint.changed = 설치 상태 충돌: 설치 대상 지문이 변경되었습니다

journal.cli.install.status.conflict.interrupted.attempt.id.does.not.match = 설치 상태 충돌: 중단된 시도 ID가 일치하지 않습니다

journal.cli.install.status.conflict.interrupted.target.fingerprint.does.not.match = 설치 상태 충돌: 중단된 대상 지문이 일치하지 않습니다

journal.cli.install.status.conflict.new.in.flight.attempt.reused.attempt.id = 설치 상태 충돌: 진행 중인 새 시도가 시도 ID를 재사용했습니다

journal.cli.install.status.conflict.non.idle.install.status.requires.attempt.id = 설치 상태 충돌: 대기 중이 아닌 설치 상태에는 시도 ID가 필요합니다

journal.cli.install.status.conflict.only.in.flight.installs.can.be.interrupted = 설치 상태 충돌: 진행 중인 설치만 중단할 수 있습니다

journal.cli.install.status.conflict.stale.install.status.revision = 설치 상태 충돌: 설치 상태 리비전이 최신이 아닙니다

journal.cli.install.status.interrupted = 다운로드가 중단되었습니다

journal.cli.install.status.lock = 상태 잠금 오류: { $error }

journal.cli.install.status.malformed.file = 형식이 잘못된 설치 상태: { $path }

journal.cli.install.status.malformed.initial.install.attempt.state.must.be.in = 형식이 잘못된 설치 상태: 최초 설치 시도 상태는 진행 중이어야 합니다

journal.cli.install.status.malformed.invalid.provider = 형식이 잘못된 설치 상태: { $provider } 상태가 올바르지 않습니다

journal.cli.install.status.malformed.owner.must.be.an.object.or.null = 형식이 잘못된 설치 상태: owner 값은 객체 또는 null이어야 합니다

journal.cli.install.status.malformed.providers = 형식이 잘못된 설치 상태: 제공업체 설치 상태는 다음 중 하나여야 합니다: [{ $listed }]

journal.cli.install.status.malformed.state = 형식이 잘못된 설치 상태: 알 수 없는 설치 상태: { $state }

journal.cli.install.terminal.write = 네이티브 설치가 실패했고 상태도 쓰지 못했습니다

journal.cli.install.windows.digest.absent = 서명된 페이로드 매니페스트에 { $path } 파일의 다이제스트가 선언되어 있지 않습니다

journal.cli.install.windows.executable.location = 실행 중인 저널 실행 파일이 패키지 bin 디렉터리에 없습니다: { $path }

journal.cli.install.windows.executable.parent = 실행 중인 저널 실행 파일에 상위 디렉터리가 없습니다

journal.cli.install.windows.executable.read = 실행 중인 저널 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.install.windows.package.root = 패키지 bin 디렉터리에 패키지 루트가 없습니다

journal.cli.install.windows.package.runtime = Windows 로컬 생각 패키지 검증에는 Windows 런타임이 필요합니다

journal.cli.install.windows.payload.bytes = 바이트 수 불일치{ $line_break }  { $detail }

journal.cli.install.windows.payload.case.collision = 대소문자 충돌{ $line_break }  { $detail }

journal.cli.install.windows.payload.digest = 다이제스트 불일치{ $line_break }  { $detail }

journal.cli.install.windows.payload.empty = 비어 있음{ $line_break }  { $detail }

journal.cli.install.windows.payload.lock.digest = cargo-lock-sha256{ $line_break }  { $detail }

journal.cli.install.windows.payload.manifest = 매니페스트 오류{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing = 없음{ $line_break }  { $detail }

journal.cli.install.windows.payload.missing.member = 선언된 파일 없음{ $line_break }  { $detail }

journal.cli.install.windows.payload.not.regular = 일반 파일이 아님{ $line_break }  { $detail }

journal.cli.install.windows.payload.reparse.or.symlink = 재분석 지점 또는 심볼릭 링크{ $line_break }  { $detail }

journal.cli.install.windows.payload.schema = 지원하지 않는 스키마{ $line_break }  { $detail }

journal.cli.install.windows.payload.signature = 서명 검증을 통과하지 못함{ $line_break }  { $detail }

journal.cli.install.windows.payload.source.commit = 잘못된 소스 커밋{ $line_break }  { $detail }

journal.cli.install.windows.payload.target = 대상 불일치{ $line_break }  { $detail }

journal.cli.install.windows.payload.unexpected.member = 예기치 않은 파일{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsafe.path = 안전하지 않은 경로{ $line_break }  { $detail }

journal.cli.install.windows.payload.unsorted.or.duplicate = 정렬되지 않았거나 중복됨{ $line_break }  { $detail }

journal.cli.install.windows.platform = 지원하지 않는 Windows 플랫폼: { $key }

journal.cli.install.windows.target.different = 서명된 페이로드 대상이 { $key } 항목과 다릅니다

journal.cli.install.windows.target.unsupported = 서명된 페이로드 대상을 지원하지 않습니다

journal.cli.journal.archive.argument = 예기치 않은 인수

journal.cli.journal.archive.day.exclusive = { $day_flag } 플래그는 { $from_flag } 또는 { $to_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.journal.archive.day.invalid = { $token_day } 값은 실제로 있는 { $token_yyyymmdd } 날짜여야 합니다

journal.cli.journal.archive.day.required = { $day_flag } 플래그에는 { $token_yyyymmdd } 값이 필요합니다

journal.cli.journal.archive.encode.finish.body = 압축 파일 본문을 마무리하지 못했습니다: { $detail }

journal.cli.journal.archive.encode.finish.finalize = 압축 파일 마무리를 완료하지 못했습니다: { $detail }

journal.cli.journal.archive.encode.member = 압축 파일에 { $member } 파일을 쓰지 못했습니다: { $detail }

journal.cli.journal.archive.encode.metadata = 잘못된 압축 파일 메타데이터 { $field } { $value }: { $reason }

journal.cli.journal.archive.encode.source = 압축할 원본을 읽지 못했습니다: { $detail }

journal.cli.journal.archive.encode.write = 압축 파일을 쓰지 못했습니다: { $detail }

journal.cli.journal.archive.encode.writer = 잘못된 압축 파일 쓰기 대상: { $reason }

journal.cli.journal.archive.export.help = 사용법: { $syntax }{ $line_break }{ $line_break }설정과 자격 증명을 포함해 내 저널의 { $token_zip } 파일을 만듭니다.{ $line_break }처리 로그, 다시 만들 수 있는 색인과 캐시, 잠금 파일과 임시 파일은 제외됩니다.{ $line_break }날짜 필터를 사용하면 선택한 날짜만 포함됩니다.

journal.cli.journal.archive.export.help.v2 = 사용법: { $syntax }{ $line_break }{ $line_break }설정과 자격 증명을 포함해 다른 곳으로 옮길 수 있는 내 저널의 { $token_zip } 파일을 만듭니다.{ $line_break }처리 로그, 다시 만들 수 있는 검색 색인, 캐시, 잠금 파일과 임시 파일은 제외됩니다.{ $line_break }{ $flag_without_processed_media } 플래그를 사용하면 처리된 오디오와 동영상(가져온 오디오 포함)은 제외되며, 전사문, 요약, 사진, 미디어가 아닌 가져온 항목, 보관된 가져오기 원본, 그리고 처리되지 않았거나 처리에 실패한 미디어는 그대로 포함됩니다.{ $line_break }날짜 필터를 사용하면 선택한 날짜만 포함됩니다(설정, 자격 증명, 개체, 패싯, 가져온 항목은 제외).

journal.cli.journal.archive.exports.unsafe = 안전하지 않은 내보내기 디렉터리: { $path }

journal.cli.journal.archive.fact.archive.output.contains.a.null.byte = 압축 파일 출력에 null 바이트가 있습니다

journal.cli.journal.archive.fact.archive.output.ends.with.a.separator = 압축 파일 출력이 구분자로 끝납니다

journal.cli.journal.archive.fact.archive.output.has.no.file.name = 압축 파일 출력에 파일 이름이 없습니다

journal.cli.journal.archive.fact.archive.output.has.no.parent = 압축 파일 출력에 상위 디렉터리가 없습니다

journal.cli.journal.archive.fact.archive.output.must.be.one.file.name = 압축 파일 출력은 파일 이름 하나여야 합니다

journal.cli.journal.archive.fact.archive.output.parent.is.missing.or.unsafe = 압축 파일 출력의 상위 디렉터리가 없거나 안전하지 않습니다

journal.cli.journal.archive.fact.archive.output.path.is.not.valid.utf8 = 압축 파일 출력 경로가 올바른 { $token_utf_8 } 형식이 아닙니다

journal.cli.journal.archive.fact.archive.output.uses.an.unsupported.prefix = 압축 파일 출력이 지원하지 않는 접두사를 사용합니다

journal.cli.journal.archive.fact.archive.parent.component.is.invalid = 압축 파일 상위 경로의 구성 요소가 올바르지 않습니다

journal.cli.journal.archive.fact.block.device = 블록 장치

journal.cli.journal.archive.fact.character.device = 문자 장치

journal.cli.journal.archive.fact.could.not.determine.writer.position = 쓰기 위치를 확인하지 못했습니다

journal.cli.journal.archive.fact.could.not.read.writer.flags = 쓰기 플래그를 읽지 못했습니다

journal.cli.journal.archive.fact.could.not.stat.writer = 쓰기 대상의 상태를 조회하지 못했습니다

journal.cli.journal.archive.fact.directory = 디렉터리

journal.cli.journal.archive.fact.fifo = FIFO

journal.cli.journal.archive.fact.filesystem.root.is.not.a.directory = 파일 시스템 루트가 디렉터리가 아닙니다

journal.cli.journal.archive.fact.has.no.parent.directory = 상위 디렉터리가 없습니다

journal.cli.journal.archive.fact.must.be.a.regular.file = 일반 파일이어야 합니다

journal.cli.journal.archive.fact.must.be.empty = 비어 있어야 합니다

journal.cli.journal.archive.fact.must.be.opened.for.writing = 쓰기용으로 열려 있어야 합니다

journal.cli.journal.archive.fact.must.be.positioned.at.the.start = 위치가 맨 처음이어야 합니다

journal.cli.journal.archive.fact.must.be.valid.utf8 = 올바른 { $token_utf_8 } 형식이어야 합니다

journal.cli.journal.archive.fact.must.name.one.normal.file.leaf = 일반 파일 이름 하나를 가리켜야 합니다

journal.cli.journal.archive.fact.must.not.be.opened.in.append.mode = 추가 모드로 열려 있으면 안 됩니다

journal.cli.journal.archive.fact.must.resolve.to.an.absolute.path = 절대 경로로 확인되어야 합니다

journal.cli.journal.archive.fact.other = 기타

journal.cli.journal.archive.fact.regular.file = 일반 파일

journal.cli.journal.archive.fact.relative.archive.output.requires.an.absolute.cwd = 압축 파일 출력이 상대 경로이면 현재 디렉터리는 절대 경로여야 합니다

journal.cli.journal.archive.fact.socket = 소켓

journal.cli.journal.archive.fact.symlink = 심볼릭 링크

journal.cli.journal.archive.fact.utf8.member.path.exceeds.zip.u16.byte.limit = { $token_utf_8 } 파일 경로가 { $token_zip } { $token_u16 } 바이트 제한을 초과합니다

journal.cli.journal.archive.from.invalid = { $token_from } 값은 실제로 있는 { $token_yyyymmdd } 날짜여야 합니다

journal.cli.journal.archive.from.required = { $from_flag } 플래그에는 { $token_yyyymmdd } 값이 필요합니다

journal.cli.journal.archive.import.ambiguities = { $token_entities_ambiguities_jsonl } 경로의 종류 불일치

journal.cli.journal.archive.import.appeared = 가져오기 실행 중에 { $relative } 항목이 나타났습니다

journal.cli.journal.archive.import.busy = { $path } 경로의 압축 파일 합치기 잠금이 사용 중입니다: { $detail }

journal.cli.journal.archive.import.cleanup = 추출한 내용을 정리하지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.import.compressed = { $count ->
   *[other] 압축 파일 { $path } 크기가 { $bytes }바이트입니다. 최대 { $maximum }바이트입니다
}

journal.cli.journal.archive.import.coordinate = 계획된 구간 좌표가 올바르지 않습니다

journal.cli.journal.archive.import.directory.remains = 디렉터리가 남아 있습니다

journal.cli.journal.archive.import.encrypted.extraction = 추출 중 암호화된 압축 파일 항목을 발견했습니다: { $entry }

journal.cli.journal.archive.import.encrypted.validation = 유효성 검사 중 암호화된 압축 파일 항목을 발견했습니다: { $entry }

journal.cli.journal.archive.import.entity = { $entity_id } 개체를 합치지 못했습니다: { $detail }

journal.cli.journal.archive.import.expanded = { $count ->
   *[other] 압축을 풀면 { $bytes }바이트가 됩니다. 최대 { $maximum }바이트입니다
}

journal.cli.journal.archive.import.extract = { $archive } 파일을 { $dir } 디렉터리에 추출하지 못했습니다: { $detail }

journal.cli.journal.archive.import.facet = { $facet } 패싯을 합치지 못했습니다: { $detail }

journal.cli.journal.archive.import.handling = { $path } 경로 처리 중: { $detail }

journal.cli.journal.archive.import.hidden.archive = 이 압축 파일에서 신체 데이터를 숨긴 날을 읽을 수 없으므로 이 압축 파일을 가져올 수 없습니다

journal.cli.journal.archive.import.hidden.details = { $detail }. { $warning }

journal.cli.journal.archive.import.hidden.target = 이 저널은 신체 데이터를 숨긴 날이 언제인지 읽을 수 없으므로 이 압축 파일을 가져올 수 없습니다

journal.cli.journal.archive.import.hidden.warning = { $days ->
   *[other] 압축 파일에서 신체 데이터 { $days }일분이 숨겨져 있어 이 저널에서도 숨겼습니다. 신체 화면에서 숨김을 해제할 수 있습니다.
}

journal.cli.journal.archive.import.invalid = 잘못된 압축 파일 { $path }: { $detail }

journal.cli.journal.archive.import.kind = { $relative } 경로의 종류 불일치

journal.cli.journal.archive.import.legacy = { $token_tgz } 또는 { $token_tar_gz } 압축 파일은 지원하지 않습니다. 이전 전송용 압축 파일이라면 원래 저널에서 그 날짜를 { $token_zip } 파일로 다시 내보낸 다음 그 파일을 합치세요. 또는 이 파일을 이전 { $token_2_x } 릴리스의 비어 있는 새 저널에 합치고, 그 저널을 { $token_zip } 파일로 내보낸 다음 그 { $token_zip } 파일을 내 저널에 합치세요

journal.cli.journal.archive.import.lock = { $path } 경로에서 압축 파일 합치기를 잠그지 못했습니다: { $detail }

journal.cli.journal.archive.import.log = { $path } 경로에 결정 로그를 쓰지 못했습니다: { $detail }

journal.cli.journal.archive.import.magic = 인식할 수 없는 압축 파일 식별값

journal.cli.journal.archive.import.marker = 압축 파일의 내용은 저널에 들어 있지만, 이후 저널의 항목을 업데이트하지 못했습니다: { $detail }

journal.cli.journal.archive.import.marker.day = { $day }: { $detail }

journal.cli.journal.archive.import.merge = { $path } 경로에서 가져온 항목을 합치지 못했습니다: { $detail }

journal.cli.journal.archive.import.missing = 압축 파일을 찾지 못했습니다: { $path }

journal.cli.journal.archive.import.name = 경로 이름이 { $token_utf_8 } 형식이 아니거나 없습니다

journal.cli.journal.archive.import.owner = 잠금을 보유한 작업이 끝날 때까지 기다리거나, 오래된 것으로 확인된 소유 항목 메타데이터만 살펴보고 제거하세요: { $path }

journal.cli.journal.archive.import.path.encoding = { $path } 경로가 { $token_utf_8 } 형식이 아닙니다

journal.cli.journal.archive.import.path.outside = { $path } 경로가 저널 밖에 있습니다

journal.cli.journal.archive.import.publish = 압축 파일 합치기를 완료하지 못했습니다: { $detail }

journal.cli.journal.archive.import.redirect.entity = 이 저널은 '{ $source_id }' 항목을 '{ $survivor }' 항목에 합쳤으며 합치기는 되돌릴 수 없으므로, 이 압축 파일을 가져올 수 없습니다

journal.cli.journal.archive.import.redirect.facet = 이 저널에 있던 '{ $facet }' 패싯은 다른 패싯에 합쳐졌거나 이름이 바뀌었고 이제 그 이름은 그 패싯으로 이어지므로, 이 압축 파일을 가져올 수 없습니다

journal.cli.journal.archive.import.segment = { $path } 경로에서 구간을 합치지 못했습니다: { $detail }

journal.cli.journal.archive.import.segment.appeared = 가져오기 실행 중에 저널에 구간이 나타났습니다

journal.cli.journal.archive.import.segment.changed = 가져오기 실행 중에 구간이 변경되었습니다

journal.cli.journal.archive.import.segment.symlink = 구간 안의 심볼릭 링크

journal.cli.journal.archive.import.space = { $path } 경로의 남은 공간 부족: 사용 가능 { $available }, 필요 { $required }

journal.cli.journal.archive.import.stage = { $path } 경로에 준비 파일을 쓰지 못했습니다: { $detail }

journal.cli.journal.archive.import.stage.changed = 압축 파일 준비 작업의 상위 디렉터리가 변경되었습니다

journal.cli.journal.archive.import.stopped = 가져오기가 중지되었습니다

journal.cli.journal.archive.import.symlink = 심볼릭 링크

journal.cli.journal.archive.import.traversal = 절대 경로 또는 상위로 벗어나는 경로

journal.cli.journal.archive.import.unambiguous = 압축 파일에서 저널 루트를 하나로 정할 수 없습니다

journal.cli.journal.archive.import.undo = { $detail }. 되돌리기를 완료하지 못했습니다: { $failures }

journal.cli.journal.archive.import.undo.coordinate = 좌표 { $relative }: { $detail }

journal.cli.journal.archive.import.undo.restore = { $relative } 항목을 복원하지 못했습니다: { $detail }

journal.cli.journal.archive.import.undo.rewrite = 식별 정보 맵을 다시 쓰지 못했습니다: { $detail }

journal.cli.journal.archive.import.undo.unlink = { $relative } 항목을 삭제하지 못했습니다: { $detail }

journal.cli.journal.archive.import.unimplemented = import-sources: 구현되지 않음: { $module }

journal.cli.journal.archive.import.unsafe.extraction = 추출 중 안전하지 않은 압축 파일 항목을 발견했습니다: { $entry }: { $detail }

journal.cli.journal.archive.import.unsafe.validation = 유효성 검사 중 안전하지 않은 압축 파일 항목을 발견했습니다: { $entry }: { $detail }

journal.cli.journal.archive.incomplete = 확정 { $committed }개, 건너뜀 { $skipped }개, 실패 { $failed }개

journal.cli.journal.archive.ios = { $token_ios }에서 사용할 수 없음

journal.cli.journal.archive.merge.help = 사용법: { $syntax }

journal.cli.journal.archive.metadata.reason.invalid.calendar.date.or.time = 잘못된 날짜 또는 시각

journal.cli.journal.archive.metadata.reason.invalid.day = 잘못된 일

journal.cli.journal.archive.metadata.reason.invalid.hour = 잘못된 시

journal.cli.journal.archive.metadata.reason.invalid.minute = 잘못된 분

journal.cli.journal.archive.metadata.reason.invalid.month = 잘못된 월

journal.cli.journal.archive.metadata.reason.invalid.second = 잘못된 초

journal.cli.journal.archive.metadata.reason.must.contain.digits.in.numeric.positions = 숫자 자리에는 숫자가 있어야 합니다

journal.cli.journal.archive.metadata.reason.must.not.be.empty = 비워 둘 수 없습니다

journal.cli.journal.archive.metadata.reason.must.not.contain.ascii.control.characters = ASCII 제어 문자가 있으면 안 됩니다

journal.cli.journal.archive.metadata.reason.must.use.yyyy.mm.ddthh.mm.ssz = YYYY-MM-DDTHH:MM:SSZ 형식이어야 합니다

journal.cli.journal.archive.metadata.reason.second.must.be.in.seconds = 초는 0..=59 범위여야 합니다

journal.cli.journal.archive.metadata.reason.year.must.be.in.years = 연도는 1980..=2107 범위여야 합니다

journal.cli.journal.archive.negative.identity = 원본 식별 정보가 음수입니다

journal.cli.journal.archive.negative.size = 일반 파일 크기가 음수입니다

journal.cli.journal.archive.offload.degraded = 경고: 미디어 공간 비우기로 옮긴 기록 전체를 읽지 못했습니다. 일부 오래된 녹음 및 녹화 파일은 백업에만 있고 이 { $token_zip } 파일에는 없을 수 있습니다. 백업을 보관하고, 이 저널을 그만 쓰기 전에 도움을 받으세요.

journal.cli.journal.archive.offload.note = { $days ->
   *[other] 참고: 오래된 녹음 및 녹화 파일 { $days }일분({ $size })은 백업으로 옮겨져 이 { $token_zip } 파일에 없습니다. 확인하거나 복원하려면 내 저널에서 백업을 여세요.
}

journal.cli.journal.archive.omitted.media = { $files ->
   *[other] 처리된 오디오와 동영상 { $size } 제외됨 (파일 { $files }개)
}

journal.cli.journal.archive.out.required = { $out_flag } 플래그에는 { $token_path } 값이 필요합니다

journal.cli.journal.archive.output.parent = 압축 파일 출력에 상위 디렉터리가 없습니다

journal.cli.journal.archive.output.tree = 출력 위치가 내보내는 { $family } 트리 안에 있습니다

journal.cli.journal.archive.preview = 압축 파일 합치기 (날짜: { $days }): 확정 0개, 건너뜀 { $skipped }개, 실패 0개.

journal.cli.journal.archive.publish.cleanup = 압축 임시 파일을 정리하지 못했습니다: { $detail }

journal.cli.journal.archive.publish.createtemp = 압축 임시 파일을 만들지 못했습니다: { $detail }

journal.cli.journal.archive.publish.publish = 압축 파일을 대상 위치에 저장하지 못했습니다: { $detail }

journal.cli.journal.archive.publish.syncdirectory = 압축 파일 디렉터리를 디스크에 동기화하지 못했습니다: { $detail }

journal.cli.journal.archive.publish.synctemp = 압축 임시 파일을 디스크에 동기화하지 못했습니다: { $detail }

journal.cli.journal.archive.range = { $from_flag } 날짜는 { $to_flag } 날짜보다 늦을 수 없습니다

journal.cli.journal.archive.root.name = 저널 루트에 파일 이름이 없습니다

journal.cli.journal.archive.root.parent = 저널 루트에 상위 디렉터리가 없습니다

journal.cli.journal.archive.scratch.name = 전용 압축 임시 파일을 할당하지 못했습니다

journal.cli.journal.archive.skipped = { $token_solstone_journal_archive_export }: 건너뛴 최상위 항목: { $skipped }

journal.cli.journal.archive.skipped.symlinks = { $count ->
   *[other] 참고: 심볼릭 링크 { $count }개를 건너뛰었습니다({ $paths }). 내보내기는 심볼릭 링크를 따라가지 않습니다.
}

journal.cli.journal.archive.skipped.symlinks.more = { $more ->
   *[other] 참고: 심볼릭 링크 { $count }개를 건너뛰었습니다({ $paths } 외 { $more }개). 내보내기는 심볼릭 링크를 따라가지 않습니다.
}

journal.cli.journal.archive.source.budget = 지원하지 않는 저널 루트 { $path }: 압축할 원본이 지원되는 목록 한도를 초과합니다

journal.cli.journal.archive.source.changed = 저널 원본이 변경되었습니다: { $member }

journal.cli.journal.archive.source.io.list.journal.directory = 저널 디렉터리 목록을 표시하지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.list.journal.directory.member = 저널 디렉터리 목록을 표시하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.member = { $member } 항목에서 { $operation } 작업 실패: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing = 목록 표시를 위해 저널 디렉터리를 열지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.for.listing.member = 목록 표시를 위해 저널 디렉터리를 열지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.open.journal.directory.member = 저널 디렉터리를 열지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.open.journal.file = 저널 파일을 열지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.open.journal.file.member = 저널 파일을 열지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root = 유지된 저널 루트를 열지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.open.retained.journal.root.member = 유지된 저널 루트를 열지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file = 목록에 기록된 파일을 읽지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.read.inventoried.file.member = 목록에 기록된 파일을 읽지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size = 일반 파일 크기를 읽지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.read.regular.file.size.member = 일반 파일 크기를 읽지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.read.source.file.identity.member = 원본 파일의 식별 정보를 읽지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory = 목록에 기록된 디렉터리의 상태를 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.directory.member = 목록에 기록된 디렉터리의 상태를 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file = 목록에 기록된 파일의 상태를 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.stat.inventoried.file.member = 목록에 기록된 파일의 상태를 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry = 저널 항목의 상태를 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.stat.journal.entry.member = 저널 항목의 상태를 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory = 목록에 기록된 열린 디렉터리의 상태를 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.directory.member = 목록에 기록된 열린 디렉터리의 상태를 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file = 목록에 기록된 열린 파일의 상태를 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.stat.opened.inventoried.file.member = 목록에 기록된 열린 파일의 상태를 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory = 열린 저널 디렉터리의 상태를 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.directory.member = 열린 저널 디렉터리의 상태를 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file = 열린 저널 파일의 상태를 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.io.stat.opened.journal.file.member = 열린 저널 파일의 상태를 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.missing = { $token_source } 경로가 존재하지 않습니다: { $path }

journal.cli.journal.archive.source.regular = { $token_source } 값은 일반 파일이어야 합니다

journal.cli.journal.archive.source.required = { $token_source } 값이 필요합니다

journal.cli.journal.archive.source.unsafe = 안전하지 않은 저널 항목 { $member }: { $kind }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness = 재귀 네임스페이스 증인을 준비하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.arm.recursive.namespace.witness.member = 재귀 네임스페이스 증인을 준비하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root = 심사를 통과한 저널 루트를 빌려 쓰지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.member = 심사를 통과한 저널 루트를 빌려 쓰지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch = 심사를 통과한 저널 루트의 네임스페이스 변경 감지를 빌려 쓰지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.borrow.admitted.journal.root.namespace.watch.member = 심사를 통과한 저널 루트의 네임스페이스 변경 감지를 빌려 쓰지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness = 재귀 네임스페이스 증인을 취소하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.cancel.recursive.namespace.witness.member = 재귀 네임스페이스 증인을 취소하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness = 재귀 네임스페이스 증인을 확인하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.check.recursive.namespace.witness.member = 재귀 네임스페이스 증인을 확인하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event = 재귀 네임스페이스 증인 이벤트를 만들지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.create.recursive.namespace.witness.event.member = 재귀 네임스페이스 증인 이벤트를 만들지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness = 재귀 네임스페이스 증인의 남은 작업을 비우지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.drain.recursive.namespace.witness.member = 재귀 네임스페이스 증인의 남은 작업을 비우지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory = 유지된 디렉터리 목록을 표시하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.list.retained.directory.member = 유지된 디렉터리 목록을 표시하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry = 유지된 상대 항목을 열지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.open.retained.relative.entry.member = 유지된 상대 항목을 열지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing = 유지된 디렉터리 목록을 구문 분석하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.parse.retained.directory.listing.member = 유지된 디렉터리 목록을 구문 분석하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes = 유지된 항목의 속성을 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.attributes.member = 유지된 항목의 속성을 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity = 유지된 항목의 식별 정보를 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.identity.member = 유지된 항목의 식별 정보를 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata = 유지된 항목의 메타데이터를 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.metadata.member = 유지된 항목의 메타데이터를 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type = 유지된 항목의 유형을 조회하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.query.retained.entry.type.member = 유지된 항목의 유형을 조회하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.read.observed.file = 확인된 파일을 읽지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.read.observed.file.member = 확인된 파일을 읽지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity = 유지된 상대 디렉터리의 식별 정보를 다시 검증하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.reverify.retained.relative.directory.identity.member = 유지된 상대 디렉터리의 식별 정보를 다시 검증하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer = 확인용 읽기 버퍼의 크기를 정하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.size.checked.read.buffer.member = 확인용 읽기 버퍼의 크기를 정하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open = 유지된 상대 디렉터리 목록 열기를 점검하지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.trace.retained.relative.directory.listing.open.member = 유지된 상대 디렉터리 목록 열기를 점검하지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.source.windows.unsupported.arm.recursive.namespace.witness = 지원하지 않는 저널 루트 { $path }: 재귀 네임스페이스 증인을 준비할 수 없습니다

journal.cli.journal.archive.source.windows.unsupported.cancel.recursive.namespace.witness = 지원하지 않는 저널 루트 { $path }: 재귀 네임스페이스 증인을 취소할 수 없습니다

journal.cli.journal.archive.source.windows.unsupported.check.recursive.namespace.witness = 지원하지 않는 저널 루트 { $path }: 재귀 네임스페이스 증인을 확인할 수 없습니다

journal.cli.journal.archive.source.windows.unsupported.drain.recursive.namespace.witness = 지원하지 않는 저널 루트 { $path }: 재귀 네임스페이스 증인의 남은 작업을 비울 수 없습니다

journal.cli.journal.archive.source.windows.unsupported.wait.for.recursive.namespace.witness = 지원하지 않는 저널 루트 { $path }: 재귀 네임스페이스 증인을 기다릴 수 없습니다

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness = 재귀 네임스페이스 증인을 기다리지 못했습니다: { $detail }

journal.cli.journal.archive.source.windows.wait.for.recursive.namespace.witness.member = 재귀 네임스페이스 증인을 기다리지 못했습니다 ({ $member }): { $detail }

journal.cli.journal.archive.space.overflow = 사용할 수 있는 디스크 공간 값이 범위를 초과했습니다

journal.cli.journal.archive.space.platform = 이 플랫폼에서는 디스크 공간 검사를 지원하지 않습니다

journal.cli.journal.archive.stopped.try.again = 다시 시도하세요. 또 중지되면 도움을 받으세요.

journal.cli.journal.archive.summary = 압축 파일 합치기: 확정 { $committed }개, 건너뜀 { $skipped }개, 실패 { $failed }개.

journal.cli.journal.archive.target.changed = 내보내는 동안 압축 파일 출력 경로가 변경되었습니다: { $path }

journal.cli.journal.archive.target.collision = 압축 파일 출력이 이미 존재합니다: { $path }

journal.cli.journal.archive.target.invalid = 잘못된 압축 파일 출력 { $path }: { $reason }

journal.cli.journal.archive.target.io = { $path } 경로에서 { $operation } 작업 실패: { $detail }

journal.cli.journal.archive.target.io.open.archive.output.filesystem.root = 압축 파일 출력의 파일 시스템 루트를 열지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.io.open.archive.output.parent = 압축 파일 출력의 상위 디렉터리를 열지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.io.retain.admitted.archive.output.parent = 심사를 통과한 압축 파일 출력의 상위 디렉터리를 유지하지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.io.revalidate.admitted.archive.output.parent = 심사를 통과한 압축 파일 출력의 상위 디렉터리를 다시 검증하지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.io.stat.admitted.archive.output.parent = 심사를 통과한 압축 파일 출력의 상위 디렉터리 상태를 조회하지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.filesystem.root = 압축 파일 출력의 파일 시스템 루트 상태를 조회하지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.final.name = 압축 파일 출력의 최종 이름 상태를 조회하지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.io.stat.archive.output.parent = 압축 파일 출력의 상위 디렉터리 상태를 조회하지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.io.stat.opened.archive.output.parent = 열린 압축 파일 출력의 상위 디렉터리 상태를 조회하지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.io.stat.retained.archive.output.parent = 유지된 압축 파일 출력의 상위 디렉터리 상태를 조회하지 못했습니다 ({ $path }): { $detail }

journal.cli.journal.archive.target.unsafe = 압축 파일 출력이 안전하지 않은 항목입니다 ({ $kind }): { $path }

journal.cli.journal.archive.target.windows.changed = 압축 파일 출력이 변경되었습니다: { $path }

journal.cli.journal.archive.target.windows.io = 압축 파일 출력 { $path }: { $detail }

journal.cli.journal.archive.target.windows.unsafe = 안전하지 않은 압축 파일 출력 { $path }: { $reason }

journal.cli.journal.archive.temp.name = 고유한 압축 임시 파일 이름을 할당하지 못했습니다

journal.cli.journal.archive.to.invalid = { $token_to } 값은 실제로 있는 { $token_yyyymmdd } 날짜여야 합니다

journal.cli.journal.archive.to.required = { $to_flag } 플래그에는 { $token_yyyymmdd } 값이 필요합니다

journal.cli.journal.archive.zero.write = 비어 있지 않은 쓰기에 대해 압축 파일 쓰기 대상이 0바이트를 반환했습니다

journal.cli.journal.facet.argument.ios = { $platform }에서 사용할 수 없음

journal.cli.journal.facet.argument.unexpected = 예기치 않은 인수

journal.cli.journal.facet.content.unsafe = 안전하지 않은 패싯 내용: { $path }

journal.cli.journal.facet.doctor.adopted.heading = 등록한 선언 없는 패싯

journal.cli.journal.facet.doctor.adoption.failed = { $destination } (등록 실패: { $error })

journal.cli.journal.facet.doctor.adoption.unmerged = { $folders_remaining ->
   *[other] { $destination } (등록 실패: { $error }. 합치지 않은 폴더: { $unmerged })
}

journal.cli.journal.facet.doctor.argument.merge = { $merge_flag } 플래그에는 { $adopt_flag } 플래그가 필요합니다

journal.cli.journal.facet.doctor.collision.heading = 일반 파일 충돌

journal.cli.journal.facet.doctor.empty = 보고할 내용이 없습니다.

journal.cli.journal.facet.doctor.failed.heading = 실패한 선언 없는 패싯

journal.cli.journal.facet.doctor.fix.ios = { $platform }에서는 { $fix_flag } 플래그를 사용할 수 없습니다

journal.cli.journal.facet.doctor.folders.hidden = 이름이 점으로 시작하는 폴더는 패싯이 될 수 없으므로 다음 패싯 선언은 무시됩니다: { $folders }

journal.cli.journal.facet.doctor.group.ambiguous = { $members }: 다음 패싯들과 이름이 비슷합니다: { $facets }. 폴더 이름을 그중 하나와 같게 바꾼 다음 { $adopt_flag } { $merge_flag } 플래그로 실행하세요

journal.cli.journal.facet.doctor.group.damaged = { $members }: 다음 패싯과 이름이 비슷합니다: { $facets }. 먼저 이 패싯의 { $declaration } 파일을 복구해야 합니다

journal.cli.journal.facet.doctor.help = 사용법: { $syntax }{ $line_break }{ $retire_syntax }

journal.cli.journal.facet.doctor.history.failed = 작업 기록을 스캔하지 못했습니다: { $error }

journal.cli.journal.facet.doctor.history.merged = { $name } 패싯이 { $destination } 패싯에 합쳐짐

journal.cli.journal.facet.doctor.history.recorded = 작업 기록에 있는, 더 이상 쓰지 않는 패싯 이름을 기록했습니다:

journal.cli.journal.facet.doctor.history.renamed = { $name } 패싯의 바뀐 이름: { $destination }

journal.cli.journal.facet.doctor.history.reused = 다음 패싯들은 이전에 이름이 바뀌거나 합쳐져 없어졌고 그 이름이 나중에 새 패싯에 쓰였으므로, 그 이름이 적힌 오래된 자료가 어느 패싯의 것인지 구별할 수 없습니다. 아무것도 변경하지 않았습니다: { $names }

journal.cli.journal.facet.doctor.history.unknown = 작업 기록에 다음 이름이 있지만 어디로 갔는지는 나와 있지 않습니다: { $names }. 아직 그 이름이 적힌 자료가 있으면 { $retire_arguments } 또는 { $deleted_flag } 플래그로 기록하세요.

journal.cli.journal.facet.doctor.history.unrecorded = 작업 기록에 따르면 더 이상 쓰지 않지만 기록되지 않은 패싯 이름 (기록하려면 { $fix_flag } 플래그로 실행):

journal.cli.journal.facet.doctor.leftovers.failed = 합치기 후 남은 폴더를 읽지 못했습니다: { $error }

journal.cli.journal.facet.doctor.leftovers.kept = 패싯을 합치고 남은 폴더이며, 일부 파일의 유일한 사본이 들어 있을 수 있습니다. 삭제하지 마세요. 휴지통으로 옮기려면 { $fix_flag } 플래그로 실행하세요: { $folders }

journal.cli.journal.facet.doctor.leftovers.moved = 패싯을 합치고 남은 폴더를 그대로 휴지통으로 옮겼습니다: { $folders }

journal.cli.journal.facet.doctor.leftovers.safe = 중단된 패싯 합치기에서 남은 폴더이며, 실행 중인 합치기가 없을 때 삭제해도 안전합니다: { $folders }

journal.cli.journal.facet.doctor.link.duplicate.open = { $facet }: '{ $id }' 항목이 둘 이상의 폴더에서 연결되어 있습니다 ({ $folders })

journal.cli.journal.facet.doctor.link.duplicate.repaired = { $facet }: '{ $id }' 항목이 둘 이상의 폴더에서 연결되어 있었습니다 ({ $folders })

journal.cli.journal.facet.doctor.link.merged.open = { $folder_count ->
   *[other] { $facet }: '{ $id }' 항목은 '{ $successor }' 항목에 합쳐졌지만 아직 이 항목을 연결하는 폴더가 있습니다: { $folders }
}

journal.cli.journal.facet.doctor.link.merged.repaired = { $folder_count ->
   *[other] { $facet }: '{ $id }' 항목은 '{ $successor }' 항목에 합쳐졌는데 이 항목을 연결하는 폴더가 있었습니다: { $folders }
}

journal.cli.journal.facet.doctor.link.misnamed.open = { $facet }: '{ $id }' 항목이 이름이 '{ $id }'인 폴더가 아니라 { $folders } 폴더에서 연결되어 있습니다

journal.cli.journal.facet.doctor.link.misnamed.repaired = { $facet }: '{ $id }' 항목이 이름이 '{ $id }'인 폴더가 아니라 { $folders } 폴더에서 연결되어 있었습니다

journal.cli.journal.facet.doctor.link.unreadable = { $facet }: { $folders } 폴더에 읽거나 사용할 수 없는 연결이 있습니다

journal.cli.journal.facet.doctor.link.unreadable.check = { $facet }: { $folders } 폴더에 읽거나 사용할 수 없는 연결이 있습니다. { $fix_flag } 플래그는 이 연결을 그대로 둡니다

journal.cli.journal.facet.doctor.link.unreadable.undecided = { $facet }: { $folders } 폴더에 읽거나 사용할 수 없는 연결이 있습니다 ({ $fix_flag } 플래그는 어느 개체를 연결하는지 알 수 없어 그대로 둡니다)

journal.cli.journal.facet.doctor.links.check = 복구할 개체 연결 (복구할 수 있는 연결을 복구하려면 { $fix_flag } 플래그로 실행):

journal.cli.journal.facet.doctor.links.check.failed = 개체 연결을 확인하지 못했습니다: { $error }

journal.cli.journal.facet.doctor.links.left = 그대로 둔 개체 연결:

journal.cli.journal.facet.doctor.links.repair.failed = 개체 연결을 복구하지 못했습니다: { $error }

journal.cli.journal.facet.doctor.links.repaired = 복구한 개체 연결:

journal.cli.journal.facet.doctor.links.rescan = 색인을 새로 고치려면 '{ $rescan_command }' 명령을 실행하세요.

journal.cli.journal.facet.doctor.lock.failed = 패싯을 잠그지 못했습니다: { $error }

journal.cli.journal.facet.doctor.maintenance.heading = 확정된 합치기의 유지 관리 실패

journal.cli.journal.facet.doctor.merge.collision = { $source } -> { $destination }: { $path } (유지: { $retained })

journal.cli.journal.facet.doctor.merge.failed = { $source } -> { $destination } (확정 전에 합치기 실패: { $error })

journal.cli.journal.facet.doctor.merge.ios = { $platform }에서는 패싯을 합칠 수 없음

journal.cli.journal.facet.doctor.merged.heading = 합친 선언 없는 패싯

journal.cli.journal.facet.doctor.merged.none = 등록하거나 합친 선언 없는 패싯이 없습니다.

journal.cli.journal.facet.doctor.merges.incomplete = 선언 없는 패싯 합치기가 하나 이상 확정되었지만 유지 관리에 실패했습니다

journal.cli.journal.facet.doctor.orphans.count = { $count ->
   *[other] 선언 없는 패싯 { $count }개를 찾았습니다. 등록하려면 { $adopt_flag } 플래그로 실행하세요.
}

journal.cli.journal.facet.doctor.orphans.heading = 선언 없는 패싯:

journal.cli.journal.facet.doctor.orphans.held = 작업 기록에 따르면 다음 패싯 이름은 더 이상 쓰지 않으므로 폴더를 등록하지 않습니다. 이름을 기록하려면 { $fix_flag } 플래그로 실행하세요: { $folders }

journal.cli.journal.facet.doctor.orphans.none = 선언 없는 패싯이 없습니다.

journal.cli.journal.facet.doctor.orphans.retired = 다음 폴더에는 다른 패싯에 합쳐졌거나 다른 이름으로 바뀐 패싯 이름의 내용이 있으므로 패싯으로 등록하지 않습니다. 파일은 제자리에 그대로 둡니다: { $folders }

journal.cli.journal.facet.doctor.queue.failed = 복구는 완료했지만 검색 업데이트를 대기열에 넣지 못했습니다: { $error }

journal.cli.journal.facet.doctor.reference = - { $name }: { $count }개 ({ $first }~{ $last })

journal.cli.journal.facet.doctor.references.command = 다시 찾을 수 있게 하려면 다음 명령을 실행하세요: { $retire_command }

journal.cli.journal.facet.doctor.references.failed = 참조를 스캔하지 못했습니다: { $error }

journal.cli.journal.facet.doctor.references.missing = 구간에 다음 패싯의 이름이 있지만, 이 패싯들은 존재하지 않으며 더 이상 쓰지 않는 이름으로 기록되어 있지도 않습니다. 이 자료를 볼 수 없는 것은 선택한 패싯만 보도록 제한된 에이전트뿐입니다:

journal.cli.journal.facet.doctor.registered.none = 등록한 선언 없는 패싯이 없습니다.

journal.cli.journal.facet.doctor.registration.failed = { $slug } 패싯을 등록했지만 그 기록을 쓰지 못했습니다: { $error }

journal.cli.journal.facet.doctor.repair.failed = 더 이상 쓰지 않는 패싯 이름을 복구하지 못했습니다: { $error }

journal.cli.journal.facet.doctor.repaired.count = { $repaired ->
   *[other] 선언 없는 패싯 { $repaired }개를 복구했습니다. 검색 색인을 업데이트하고 있습니다.
}

journal.cli.journal.facet.doctor.repaired.heading = 복구한 선언 없는 패싯:

journal.cli.journal.facet.doctor.repairs.failed = 선언 없는 패싯 복구가 하나 이상 실패했습니다

journal.cli.journal.facet.doctor.repairs.failed.count = { $repaired ->
   *[other] { $failed_orphans ->
       *[other] 선언 없는 패싯 { $repaired }개를 복구했고, { $failed_orphans }개는 실패했습니다. 색인을 새로 고치려면 '{ $rescan_command }' 명령을 실행하세요.
        }
}

journal.cli.journal.facet.doctor.repairs.maintenance.count = { $repaired ->
   *[other] { $merges ->
       *[other] 선언 없는 패싯 { $repaired }개를 복구했습니다. 합치기 { $merges }건은 확정되었지만 확정 후 유지 관리 실패를 보고했습니다. 위의 '확정된 합치기의 유지 관리 실패'를 참조하세요. 색인을 새로 고치려면 '{ $rescan_command }' 명령을 실행하세요.
        }
}

journal.cli.journal.facet.doctor.retired.malformed = { $retired_path } 파일을 구문 분석할 수 없습니다 ({ $detail }). 다시 만들려면 { $fix_flag } 플래그로 실행하세요. 이 파일에 예약된 이름은 하나도 풀리지 않습니다.

journal.cli.journal.facet.doctor.retired.rebuilt = { $retired_path } 파일을 구문 분석할 수 없어 ({ $detail }) { $path } 경로로 옮기고 다시 만들었습니다.

journal.cli.journal.facet.doctor.retired.reserved = 다음 이름은 어디로 갔는지 확인하지 못해 삭제된 것으로 기록했습니다: { $names }.

journal.cli.journal.facet.doctor.retired.unreadable = { $retired_path } 파일을 읽지 못했습니다 ({ $detail }). 파일의 권한을 확인하세요. 파일은 그대로 두었습니다.

journal.cli.journal.facet.doctor.search.failed = 검색 업데이트를 대기열에 넣지 못했습니다: { $error }

journal.cli.journal.facet.doctor.search.queued = 패싯 변경 사항을 반영하도록 검색 색인을 업데이트하고 있습니다.

journal.cli.journal.facet.doctor.search.skipped = { $retired_path } 파일을 아직 사용할 수 없어 검색을 업데이트하지 않았습니다.

journal.cli.journal.facet.doctor.twins.heading = 이미 있는 패싯과 이름이 비슷한 폴더:

journal.cli.journal.facet.doctor.twins.merge = 이 폴더들은 그 패싯과 따로 등록되지 않습니다. 패싯에 합치려면 { $adopt_flag } { $merge_flag } 플래그로 실행하세요. 합치기는 영구적이며, 양쪽에 모두 있는 파일은 패싯의 사본을 유지합니다.

journal.cli.journal.facet.doctor.twins.preview = 합치면 무엇이 들어오는지 먼저 보려면: { $merge_command } { $source } { $into_flag } { $destination } { $dry_run_flag }

journal.cli.journal.facet.doctor.unclear.heading = 그대로 둔 폴더

journal.cli.journal.facet.doctor.variants.heading = 이름 변형 그룹:

journal.cli.journal.facet.doctor.variants.merge = 이 항목들은 등록하지 않았습니다. 하나로 합치려면 { $adopt_flag } { $merge_flag } 플래그로 실행하세요.

journal.cli.journal.facet.doctor.variants.register = 등록하기 전에 이름 변형을 하나로 합치려면 { $adopt_flag } { $merge_flag } 플래그로 실행하세요.

journal.cli.journal.facet.entry.unsafe = 안전하지 않은 패싯 항목: { $path }

journal.cli.journal.facet.hidden.damaged = { $path } 경로의 숨긴 이름을 읽을 수 없어 아무것도 변경하지 않았습니다: { $detail }

journal.cli.journal.facet.hidden.empty = 이름이 제공되지 않았습니다

journal.cli.journal.facet.hidden.field.text = { $key } 값이 텍스트가 아닙니다

journal.cli.journal.facet.hidden.field.unknown = 알 수 없는 필드: { $key }

journal.cli.journal.facet.hidden.names.list = { $names_field } 값이 목록이 아닙니다

journal.cli.journal.facet.hidden.row.empty = 이름이 비어 있습니다

journal.cli.journal.facet.hidden.row.error = 이름 { $index }: { $detail }

journal.cli.journal.facet.hidden.row.object = 객체가 아닙니다

journal.cli.journal.facet.json.object = { $path } 파일이 { $json_format } 객체가 아닙니다

journal.cli.journal.facet.link.conflict = 합치려는 폴더들에서 { $path } 파일의 내용이 서로 달라 아무것도 합치지 않았습니다

journal.cli.journal.facet.link.file.encoding = { $path } 파일이 { $encoding } 텍스트가 아닙니다

journal.cli.journal.facet.link.ids.exhausted = 메모에 쓸 수 있는 ID 번호가 더 이상 없습니다

journal.cli.journal.facet.link.invalid.name = '{ $name }' 값은 개체 ID로 사용할 수 없습니다

journal.cli.journal.facet.link.not.file = { $path } 경로가 파일이 아니라 폴더 또는 링크이므로 아무것도 합치지 않았습니다

journal.cli.journal.facet.link.observation.corrupt = { $source }의 손상된 관찰값: { $detail }

journal.cli.journal.facet.link.observation.malformed = { $source }의 { $line }번째 줄에 형식이 잘못된 관찰값이 있습니다: { $reason }

journal.cli.journal.facet.link.occupied = '{ $id }' 폴더에 다른 개체가 있거나 폴더를 읽을 수 없습니다

journal.cli.journal.facet.link.repair.destination = 합칠 대상 패싯에 있는 '{ $id }' 항목의 폴더에 다른 개체가 있거나 폴더를 읽을 수 없어 아무것도 변경하지 않았습니다. 무엇을 복구해야 하는지 보려면 '{ $doctor_command }' 명령을 실행하세요

journal.cli.journal.facet.link.repair.named = '{ $facet }' 패싯에 있는 '{ $id }' 항목의 폴더에 다른 개체가 있거나 폴더를 읽을 수 없어 아무것도 변경하지 않았습니다. 무엇을 복구해야 하는지 보려면 '{ $doctor_command }' 명령을 실행하세요

journal.cli.journal.facet.link.successor.missing = 이 항목이 합쳐진 개체를 찾을 수 없습니다

journal.cli.journal.facet.log.action.queue = 작업 기록의 검색 업데이트를 대기열에 넣지 못했습니다: { $error }

journal.cli.journal.facet.log.detections.queue = 패싯 감지 결과를 검색 대기열에 넣지 못했습니다 facet={ $facet } cause={ $error }

journal.cli.journal.facet.log.trash.unfinished = 휴지통 항목 { $id }: 옮겼으며 나중에 마무리합니다: { $error }

journal.cli.journal.facet.merge.argument.confirm = 합치기는 영구적이며 되돌릴 수 없습니다. { $dry_run_flag } 플래그로 검토한 다음 { $yes_flag } 플래그로 다시 실행하세요

journal.cli.journal.facet.merge.argument.dest = { $into_flag } 플래그에는 { $destination_argument } 값이 필요합니다

journal.cli.journal.facet.merge.argument.into = { $into_dest } 인수가 필요합니다

journal.cli.journal.facet.merge.argument.invalid = 잘못된 { $source_argument } 또는 { $destination_argument } 값

journal.cli.journal.facet.merge.argument.source = { $source_argument } 값이 필요합니다

journal.cli.journal.facet.merge.cleanup.failed = 합치기는 완료했지만 남은 폴더를 제거하지 못했습니다: { $error }. 정리하려면 '{ $repair_command }' 명령을 실행하세요

journal.cli.journal.facet.merge.collisions.kept = 두 패싯에 모두 다음 파일이 있었습니다. '{ $destination }' 패싯은 자체 사본을 유지했습니다. '{ $source }' 패싯의 사본도 남겨 두었으며, '{ $repair_command }' 명령을 실행하면 휴지통으로 옮겨집니다:

journal.cli.journal.facet.merge.collisions.trashed = 두 패싯에 모두 다음 파일이 있었습니다. '{ $destination }' 패싯은 자체 사본을 유지했습니다. '{ $source }' 패싯의 사본은 휴지통에 있습니다:

journal.cli.journal.facet.merge.complete = '{ $source }' 패싯을 '{ $destination }' 패싯에 합쳤습니다. 색인을 다시 만들었습니다.

journal.cli.journal.facet.merge.destination.absent = '{ $destination }' 이름의 패싯이 없습니다

journal.cli.journal.facet.merge.destination.id = '{ $destination }' 패싯에 아직 고정 ID가 없습니다. 먼저 '{ $backfill_command }' 명령을 실행하세요

journal.cli.journal.facet.merge.destination.retired = '{ $destination }' 이름은 더 이상 쓰지 않는 패싯 이름으로 기록되어 있습니다. 자세한 내용을 보려면 '{ $doctor_command }' 명령을 실행하세요

journal.cli.journal.facet.merge.detections.failed = 감지 결과를 대기열에 넣지 못했습니다

journal.cli.journal.facet.merge.failed = 패싯을 합치지 못했습니다

journal.cli.journal.facet.merge.help = 사용법: { $syntax }

journal.cli.journal.facet.merge.preview.empty = 없음.

journal.cli.journal.facet.merge.preview.entities = { $count ->
   *[other] 개체 { $count }개가 두 패싯에 모두 연결되어 있습니다. 합치면 모든 메모를 유지하면서 개체마다 연결이 하나만 남습니다.
}

journal.cli.journal.facet.merge.preview.fields = '{ $destination }' 패싯이 자체 값을 유지하게 되는, 값이 서로 다른 개체 필드:

journal.cli.journal.facet.merge.preview.files = 두 패싯에 모두 있지만 합칠 수 없는 파일. 합치면 '{ $destination }' 패싯은 자체 사본을 유지하고 '{ $source }' 패싯의 사본은 휴지통으로 이동합니다:

journal.cli.journal.facet.merge.preview.heading = 시험 실행이므로 아무것도 변경하지 않았습니다. '{ $source }' 패싯을 '{ $destination }' 패싯에 합치면 다음을 잃게 됩니다:

journal.cli.journal.facet.merge.preview.notes = { $count ->
   *[other] 메모 { $count }개가 이미 있는 메모 다음의 새 번호를 받게 됩니다.
}

journal.cli.journal.facet.merge.preview.records = ID가 같은 다른 항목이 유지되어 빠지게 되는 항목 ('{ $destination }' 패싯부터 읽어 ID마다 첫 번째 항목을 유지):

journal.cli.journal.facet.merge.preview.settings = '{ $source }' 패싯의 { $declaration } 파일에 있는 설정. 이 설정은 옮겨지지 않습니다.

journal.cli.journal.facet.merge.queue.failed = 복구는 완료했지만 검색 업데이트를 대기열에 넣지 못했습니다: { $error }

journal.cli.journal.facet.merge.scratch.failed = 시험 실행이 임시 사본을 제거하지 못했습니다 ({ $path }): { $error }. 그 밖에는 아무것도 변경하지 않았으며, 그 폴더는 삭제해도 됩니다

journal.cli.journal.facet.merge.source.absent = '{ $source }' 이름의 패싯이 없습니다

journal.cli.journal.facet.merge.source.declared = '{ $source }' 항목은 선언된 패싯이며, 선언 없는 폴더가 아닙니다

journal.cli.journal.facet.merge.source.only = 일시 중지되지 않은 패싯은 '{ $source }' 하나뿐이며, 저널에는 그런 패싯이 1개 이상 있어야 합니다. 먼저 '{ $destination }' 패싯의 일시 중지를 해제하세요

journal.cli.journal.facet.merge.source.retired = '{ $source }' 이름은 더 이상 쓰지 않는 패싯 이름입니다

journal.cli.journal.facet.merge.trash.failed = 합치기는 완료했지만 교체된 파일을 휴지통으로 옮기지 못했습니다: { $error }. 파일은 남아 있으며, '{ $repair_command }' 명령을 실행하면 휴지통으로 옮겨집니다

journal.cli.journal.facet.name.encoding = 패싯 이름이 { $encoding } 형식이 아닙니다

journal.cli.journal.facet.name.unsafe = { $slug } 패싯의 선언이 안전하지 않습니다

journal.cli.journal.facet.notify.queue = 검색 업데이트를 대기열에 넣지 못했습니다: { $error }

journal.cli.journal.facet.notify.search = 검색을 업데이트하지 않았습니다: { $reason }

journal.cli.journal.facet.path.encoding = { $path } 경로가 { $encoding } 형식이 아닙니다

journal.cli.journal.facet.path.plain = { $path } 경로가 일반 경로가 아닙니다

journal.cli.journal.facet.record.declaration.damaged = 패싯 선언이 손상되었습니다: { $detail }

journal.cli.journal.facet.record.declaration.exists = 패싯 선언이 이미 존재합니다: { $path }

journal.cli.journal.facet.record.declaration.invalid = 패싯 선언이 객체가 아닙니다: { $path }

journal.cli.journal.facet.record.declaration.missing = 패싯 선언이 없습니다: { $path }

journal.cli.journal.facet.record.declaration.unreadable = 패싯 선언을 읽지 못했습니다: { $detail }

journal.cli.journal.facet.record.id.duplicate = 형식이 올바른 패싯 식별자가 이미 디스크에 있어 중복됩니다: { $id }

journal.cli.journal.facet.record.id.entropy = 식별자에 쓸 무작위 바이트를 얻지 못했습니다: { $error }

journal.cli.journal.facet.record.id.exhausted = 고유한 패싯 식별자를 생성하는 재시도 횟수를 모두 사용했습니다

journal.cli.journal.facet.record.link.invalid = 패싯의 개체 연결이 객체가 아닙니다: { $path }

journal.cli.journal.facet.record.malformed.activity = { $path } 경로의 { $line }번째 줄에서 활동 정의를 읽을 수 없습니다: { $reason }

journal.cli.journal.facet.record.malformed.observation = 형식이 잘못된 관찰값 { $source } { $line }번째 줄: { $reason }

journal.cli.journal.facet.record.marker.invalid = 패싯 개체 연결 복구 완료 표시가 비어 있거나 형식이 잘못되었습니다: { $path }

journal.cli.journal.facet.record.minimum = 켜져 있는 패싯은 '{ $facet }' 하나뿐이며, 저널에는 1개 이상 있어야 합니다

journal.cli.journal.facet.record.missing.names = { $names_field } 객체가 없습니다

journal.cli.journal.facet.record.name.retired = '{ $name }' 이름은 합쳐졌거나 이름이 바뀐 패싯이 쓰던 것이며, 이제 그 패싯으로 이어집니다

journal.cli.journal.facet.record.not.object = { $json_format } 객체가 아닙니다

journal.cli.journal.facet.record.reason.content = 비어 있지 않은 문자열 content 필드가 있는 객체여야 합니다

journal.cli.journal.facet.record.reason.history = 잘못된 { $history_field } 필드

journal.cli.journal.facet.record.reason.id = { $id_field } 값은 부호 없는 정수여야 합니다

journal.cli.journal.facet.record.reason.json = 잘못된 { $json_format }

journal.cli.journal.facet.record.reason.object = 객체여야 합니다

journal.cli.journal.facet.record.reason.relation = 비어 있지 않은 문자열 content 또는 relation 필드가 있는 객체여야 합니다

journal.cli.journal.facet.record.reason.retired = 잘못된 { $retired_field } 필드

journal.cli.journal.facet.record.retired.conflict = 패싯 이름 '{ $name }' 항목은 더 이상 쓰지 않는 이름으로 이미 기록되어 있으며 결과가 다릅니다

journal.cli.journal.facet.record.retired.damaged = { $retired_path } 파일을 읽지 못했습니다 ({ $detail }). '{ $repair_command }' 명령을 실행하세요

journal.cli.journal.facet.record.source.snapshot = 스냅샷

journal.cli.journal.facet.retire.argument = { $retire_flag } 플래그에는 { $name_argument } 값이 필요하며, 그다음에 { $into_facet } 또는 { $deleted_flag } 플래그가 와야 합니다

journal.cli.journal.facet.retire.deleted = '{ $name }' 이름을 삭제된 것으로 기록했습니다. 검색 색인을 업데이트하고 있습니다.

journal.cli.journal.facet.retire.encoding = 이름은 { $encoding } 형식이어야 합니다

journal.cli.journal.facet.retire.folder = '{ $name }' 항목은 이 저널에 있는 폴더입니다. 더 이상 존재하지 않는 이름만 쓰지 않는 이름으로 기록할 수 있습니다

journal.cli.journal.facet.retire.merged = '{ $name }' 이름을 '{ $target }' 패싯에 합쳐진 것으로 기록했습니다. 검색 색인을 업데이트하고 있습니다.

journal.cli.journal.facet.retire.name = '{ $name }' 값은 패싯 이름이 아닙니다

journal.cli.journal.facet.retire.target = '{ $target }' 항목은 고정 ID가 있는 패싯이 아닙니다. 먼저 '{ $backfill_command }' 명령을 실행하세요

journal.cli.journal.facet.retire.trashed = '{ $name }' 항목은 휴지통에 있습니다. 설정에서 복원하거나, 쓰지 않는 이름으로 기록하려면 먼저 영구 삭제하세요

journal.cli.journal.facet.transaction.exists = 트랜잭션 경로가 이미 존재합니다: { $path }

journal.cli.journal.facet.transaction.rollback = 트랜잭션이 실패하여 이전 상태로 되돌렸습니다: { $primary }

journal.cli.journal.facet.transaction.rollback.failed = 트랜잭션이 실패했고 ({ $primary }) 이전 상태로 되돌리지도 못했습니다 ({ $rollback_error })

journal.cli.journal.facet.trash.absent = 그 항목은 더 이상 휴지통에 없습니다

journal.cli.journal.facet.trash.busy = 그 항목은 이미 복원되거나 영구 삭제되는 중입니다

journal.cli.journal.facet.trash.io = 휴지통을 변경하지 못했습니다: { $error }

journal.cli.journal.facet.trash.missing = 내 저널에 그런 항목이 없습니다: { $item }

journal.cli.journal.facet.trash.unfinished = 휴지통에 있으며, 휴지통이 나머지 정리를 마무리합니다

journal.cli.journal.facet.trash.unknown = 이 빌드는 그 항목을 복원할 수 없습니다

journal.cli.journal.help.desc.doctor = 저널 상태와 로컬 필수 조건 확인

journal.cli.journal.help.desc.down = 내 저널 중지

journal.cli.journal.help.desc.mcp = 코딩 에이전트 연결, 로컬 또는 원격 { $term } 경로 검사

journal.cli.journal.help.desc.open = 브라우저에서 내 저널 열기 (예: { $example_cmd })

journal.cli.journal.help.desc.setup = 이 컴퓨터에 내 저널 설정

journal.cli.journal.help.desc.status = 내 저널이 있는지, 며칠분을 담고 있는지 표시

journal.cli.journal.help.desc.up = 내 저널을 시작하고 준비될 때까지 대기

journal.cli.journal.help.overview = { $invocation } - 이 컴퓨터에 있는 저널{ $line_break }{ $line_break }사용법: { $syntax }{ $line_break }{ $line_break }{ $old_command } 명령이 '{ $invocation }' 명령으로 바뀌었습니다. 로컬 저널 작업에는 새 명령을 사용하세요.{ $line_break }{ $line_break }로컬 명령:{ $line_break }{ $commands }{ $line_break }{ $line_break }프로세스 명령:{ $line_break }{ $processes }{ $line_break }{ $line_break }저널 전용 명령:{ $line_break }{ $local }{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }이 도움말 표시{ $line_break }{ $syntax_continuation_17 }{ $line_break }{ $syntax_continuation_18 }


journal.cli.journal.help.path = usage: { $syntax }{ $line_break }{ $line_break }확인된 저널 경로를 출력합니다.

journal.cli.journal.help.root = usage: { $syntax }{ $line_break }{ $line_break }프로젝트 루트를 출력합니다.

journal.cli.journal.help.setup.copy = usage: { $syntax }

journal.cli.journal.help.status = usage: { $syntax }{ $line_break }{ $line_break }저널이 있는지, 며칠분을 담고 있는지 출력합니다.

journal.cli.journal.help.usage = 사용법: { $syntax }

journal.cli.journal.helper.inspect = { $code }: 네이티브 저널 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.journal.helper.missing.mac = { $code }: { $path }. 저널 앱을 다시 설치하세요.

journal.cli.journal.helper.missing.other = { $code }: { $path }. { $package } 패키지를 다시 설치하세요.

journal.cli.journal.helper.mode.mac = { $code }: { $path }. 저널 앱을 다시 설치하세요.

journal.cli.journal.helper.mode.other = { $code }: { $path }. { $package } 패키지를 다시 설치하세요.

journal.cli.journal.host.path.utf8 = 네이티브 저널 경로 확인 실패: 확인된 저널 경로가 올바른 UTF-8 형식이 아닙니다

journal.cli.journal.host.status.absent = 저널: { $path }{ $line_break }소스: { $source }{ $line_break }존재: 아니요{ $line_break }일수: { $days }

journal.cli.journal.host.status.directory = 네이티브 저널 상태 확인 실패: 저널 루트가 디렉터리가 아닙니다: { $path }

journal.cli.journal.host.status.exists = 저널: { $path }{ $line_break }소스: { $source }{ $line_break }존재: 예{ $line_break }일수: { $days }

journal.cli.journal.host.status.inspect = 네이티브 저널 상태 확인 실패: { $path } 경로를 확인하지 못했습니다: { $error }

journal.cli.journal.host.status.mark = 표식: { $mark }

journal.cli.journal.host.status.mark.unavailable = 지금은 확인할 수 없음

journal.cli.journal.host.status.utf8 = 네이티브 저널 상태 확인 실패: 확인된 저널 경로가 올바른 UTF-8 형식이 아닙니다

journal.cli.journal.indexer.argument.argument = 예기치 않은 인수

journal.cli.journal.indexer.argument.budget = { $budget_seconds_flag } 플래그에는 양수가 필요합니다

journal.cli.journal.indexer.argument.drain = { $drain_flag } 플래그에는 { $apply_flag } 플래그가 필요합니다

journal.cli.journal.indexer.argument.duplicate = 예기치 않은 인수 또는 중복된 인수

journal.cli.journal.indexer.argument.file = { $rescan_file_flag } 플래그에는 { $path } 값이 필요합니다

journal.cli.journal.indexer.argument.ios = { $ios }에서 사용할 수 없음

journal.cli.journal.indexer.argument.missing.agent = { $agent_flag } 플래그에는 { $agent } 값이 필요합니다

journal.cli.journal.indexer.argument.missing.day = { $day_flag } 플래그에는 { $day } 값이 필요합니다

journal.cli.journal.indexer.argument.missing.day.from = { $day_from_flag } 플래그에는 { $day } 값이 필요합니다

journal.cli.journal.indexer.argument.missing.day.to = { $day_to_flag } 플래그에는 { $day } 값이 필요합니다

journal.cli.journal.indexer.argument.missing.facet = { $facet_flag } 플래그에는 { $facet } 값이 필요합니다

journal.cli.journal.indexer.argument.missing.limit = { $limit_flag } 플래그에는 0 이상의 정수가 필요합니다

journal.cli.journal.indexer.argument.missing.offset = { $offset_flag } 플래그에는 0 이상의 정수가 필요합니다

journal.cli.journal.indexer.argument.missing.stream = { $stream_flag } 플래그에는 { $stream } 값이 필요합니다

journal.cli.journal.indexer.argument.missing.top = { $top_flag } 플래그에는 0 이상의 정수가 필요합니다

journal.cli.journal.indexer.argument.rescan.conflict = { $rescan_file_flag } 플래그는 { $rescan_flag } 또는 { $rescan_full_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.journal.indexer.argument.unsupported = 지원하지 않는 파일

journal.cli.journal.indexer.build.building = 빌드: 진행 중

journal.cli.journal.indexer.build.complete = 빌드: 완료

journal.cli.journal.indexer.build.unknown = 빌드: 알 수 없음

journal.cli.journal.indexer.calendar.at = { $line }번째 줄: { $reason }

journal.cli.journal.indexer.calendar.import = { $rel } 파일의 캘린더 메모를 건너뛰었습니다: { $error }

journal.cli.journal.indexer.calendar.line.repeat = 캘린더 메모 { $line }번째 줄이 앞에 나온 일정을 반복합니다

journal.cli.journal.indexer.calendar.line.skip = 캘린더 메모 { $line }번째 줄을 건너뛰었습니다: { $reason }

journal.cli.journal.indexer.calendar.segment = 캘린더 메모를 건너뛰었습니다: { $rel } 파일이 구간 안에 있지 않습니다

journal.cli.journal.indexer.calendar.settings = { $path } 파일의 캘린더 일정은 설정 파일을 읽을 수 있게 되면 목록에 표시됩니다: { $error }

journal.cli.journal.indexer.calendar.source = 캘린더 메모는 캘린더 스트림과 캘린더 가져오기에서만 읽습니다: { $rel }

journal.cli.journal.indexer.calendar.unlisted = { $path } 파일의 캘린더 메모가 목록에 표시되지 않았습니다: { $reason }

journal.cli.journal.indexer.calendar.validation.account.must.be.a.string.or.null = { $account_field } 필드는 문자열 또는 { $null_key } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.all.day.must.be.true.or.false = { $all_day_field } 필드는 { $true_key } 또는 { $false_key } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.attendee.status.must.be.a.string.or.null = 참석자의 { $status_field } 필드는 문자열 또는 { $null_key } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.attendee.you.must.be.true.or.false = 참석자의 { $you_field } 필드는 { $true_key } 또는 { $false_key } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.attendees.must.be.an.array = { $attendees_field } 필드는 배열이어야 합니다

journal.cli.journal.indexer.calendar.validation.change.must.be.added.changed.or.removed = { $change_field } 필드는 { $added_changed_or_removed_key } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.changed.at.falls.outside.the.segment.window = { $changed_at_field } 시각이 구간의 시간 범위를 벗어납니다

journal.cli.journal.indexer.calendar.validation.changed.at.must.be.a.time.with.an.offset = { $changed_at_field } 필드는 오프셋이 있는 시각이어야 합니다

journal.cli.journal.indexer.calendar.validation.each.attendee.must.be.an.object = 각 참석자는 객체여야 합니다

journal.cli.journal.indexer.calendar.validation.end.cannot.be.read.as.a.date.or.time = { $end_field } 필드를 날짜 또는 시각으로 읽을 수 없습니다

journal.cli.journal.indexer.calendar.validation.end.is.before.start = { $end_field } 값이 start 값보다 앞섭니다

journal.cli.journal.indexer.calendar.validation.end.must.be.a.string.or.null = { $end_field } 필드는 문자열 또는 { $null_key } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.event.and.occurrence.repeat.an.earlier.line = { $event_field } 값과 occurrence 값이 앞의 줄과 중복됩니다

journal.cli.journal.indexer.calendar.validation.event.must.be.a.non.empty.string = { $event_field } 필드는 비어 있지 않은 문자열이어야 합니다

journal.cli.journal.indexer.calendar.validation.expanded.must.be.true.when.present = { $expanded_field } 필드가 있으면 { $true_key } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.field.missing = { $key } 필드가 없습니다

journal.cli.journal.indexer.calendar.validation.field.type = { $key } 필드는 문자열 또는 { $null_input } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.file.encoding = 파일이 { $encoding } 형식이 아닙니다

journal.cli.journal.indexer.calendar.validation.file.holds.no.notes = 파일에 메모가 없습니다

journal.cli.journal.indexer.calendar.validation.file.lines = 파일의 메모가 5,000개를 넘습니다

journal.cli.journal.indexer.calendar.validation.file.size = 파일의 메모가 8 { $unit } 한도를 넘습니다

journal.cli.journal.indexer.calendar.validation.filename = 파일 이름은 { $prefix } 다음에 소문자 16진수 64자리와 { $suffix } 확장자가 와야 합니다

journal.cli.journal.indexer.calendar.validation.import.must.be.a.non.empty.string = { $import_field } 필드는 비어 있지 않은 문자열이어야 합니다

journal.cli.journal.indexer.calendar.validation.imported.at.must.be.a.time.with.an.offset = { $imported_at_key } 필드는 오프셋이 있는 시각이어야 합니다

journal.cli.journal.indexer.calendar.validation.line.is.empty = 줄이 비어 있습니다

journal.cli.journal.indexer.calendar.validation.line.is.not.a.json.object = 줄이 { $json_key } 객체가 아닙니다

journal.cli.journal.indexer.calendar.validation.occurrence.cannot.be.read.as.a.date.or.time = { $occurrence_field } 필드를 날짜 또는 시각으로 읽을 수 없습니다

journal.cli.journal.indexer.calendar.validation.occurrence.must.be.a.string.or.null = { $occurrence_field } 필드는 문자열 또는 { $null_key } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.organizer.must.be.an.object.or.null = { $organizer_field } 필드는 객체 또는 { $null_key } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.person.field = { $what } { $key } 필드는 문자열 또는 { $null_input } 값이어야 합니다

journal.cli.journal.indexer.calendar.validation.segment.grid = 구간은 저널의 시간 그리드에 있는 300초 범위 하나를 가리켜야 합니다

journal.cli.journal.indexer.calendar.validation.segment.must.name.a.span.on.its.day = 구간은 그 날짜에 속하는 시간 범위를 가리켜야 합니다

journal.cli.journal.indexer.calendar.validation.start.and.end.must.be.dates.exactly.when.all.day.is.true = { $start_field } 및 { $end_field } 필드는 { $all_day_field } 필드가 { $true_key } 값일 때, 그리고 그때만 날짜여야 합니다

journal.cli.journal.indexer.calendar.validation.start.and.end.must.both.carry.an.offset.or.both.have.none = { $start_field } 및 { $end_field } 필드는 둘 다 오프셋이 있거나 둘 다 없어야 합니다

journal.cli.journal.indexer.calendar.validation.start.cannot.be.read.as.a.date.or.time = { $start_field } 필드를 날짜 또는 시각으로 읽을 수 없습니다

journal.cli.journal.indexer.calendar.validation.start.is.missing = { $start_field } 필드가 없습니다

journal.cli.journal.indexer.calendar.validation.version = { $v_field } 필드는 1이어야 합니다

journal.cli.journal.indexer.chunker.activity = 지원하지 않는 데스크톱 활동 버전

journal.cli.journal.indexer.chunker.calendar = 캘린더 메모를 건너뛰었습니다: { $reason }

journal.cli.journal.indexer.chunker.lines = { $collapsed ->
   *[other] 색인 중 너무 긴 Markdown { $collapsed }줄의 공백을 줄였습니다
}

journal.cli.journal.indexer.classification.absent = 분류: 데이터베이스 없음

journal.cli.journal.indexer.classification.complete = 분류: 완료 (처리 { $processed }개, 미분류 { $unclassified }개)

journal.cli.journal.indexer.classification.incomplete = 분류: 커서 '{ $cursor }' 위치에서 사이드카 미완료 ('{ $repair }' 명령을 실행하세요)

journal.cli.journal.indexer.classification.mismatch = 분류: 커서 '{ $cursor }' 위치에서 적용 범위 불일치 (처리 { $processed }개, 남음 { $remaining }개, 누락 { $missing }개, 미분류 { $unclassified }개)

journal.cli.journal.indexer.classification.missing = { $missing ->
   *[other] 조각 분류의 적용 범위 불일치: { $missing }행 누락
}

journal.cli.journal.indexer.classification.progress = 분류: 커서 '{ $cursor }' 위치에서 진행 중 (처리 { $processed }개, 남음 { $remaining }개, 누락 { $missing }개, 미분류 { $unclassified }개)

journal.cli.journal.indexer.classification.stall = 조각 분류의 지난 데이터 채우기가 멈췄습니다: { $err }

journal.cli.journal.indexer.classification.stalled = 분류: '{ $path }' 경로에서 멈춤 (처리 { $processed }개, 남음 { $remaining }개, 누락 { $missing }개, 미분류 { $unclassified }개)

journal.cli.journal.indexer.classification.unready = 분류: 커서 '{ $cursor }' 위치에서 준비되지 않음 ('{ $repair_command }' 명령을 실행하세요)

journal.cli.journal.indexer.database.absent = 색인: 없음

journal.cli.journal.indexer.database.files = 파일: 디스크에 { $discovered }개, 색인됨 { $indexed }개, 최신 { $current }개, 최신 아님 { $stale }개, 누락 { $missing }개, 실패 { $failed }개, 파일이 없는 색인 항목 { $orphaned }개, 전체 다시 스캔 전까지 유지 { $retained }개, 더 이상 색인할 수 없지만 아직 검색됨 { $ineligible_rows }개, 읽을 수 없음 { $unreadable }개, 색인할 수 없음 { $ineligible }개

journal.cli.journal.indexer.database.present = 색인: 있음

journal.cli.journal.indexer.database.sqlite = { $sqlite } 데이터베이스가 아닙니다

journal.cli.journal.indexer.database.unreadable = 색인: 읽을 수 없음 ({ $reason })

journal.cli.journal.indexer.discovery.listing = glob 순회 실패: `{ $path }` 경로를 읽는 중 오류가 발생했습니다: { $error }

journal.cli.journal.indexer.discovery.pattern = 잘못된 glob 패턴: { $error }

journal.cli.journal.indexer.discovery.prefix = 찾은 경로 { $path }: 루트 { $root } 아래에 있지 않습니다

journal.cli.journal.indexer.discovery.relative = 찾은 경로가 올바른 { $encoding } 형식이 아닙니다: { $path }

journal.cli.journal.indexer.discovery.root = glob 루트가 올바른 { $encoding } 형식이 아닙니다: { $path }

journal.cli.journal.indexer.drain.result = { $processed ->
   *[other] 검색 업데이트 { $processed }건 적용, { $failed }건 실패, { $remaining }{ $remaining ->
       *[other] 건이
    } 대기열에 남아 있습니다.
}

journal.cli.journal.indexer.edge.blob = 연결선 행에 지원하지 않는 blob 값이 있습니다

journal.cli.journal.indexer.edge.day = 잘못된 연결선 날짜: { $day }

journal.cli.journal.indexer.edge.dst = 연결선 행에는 비어 있지 않은 문자열 { $dst_field } 값이 필요합니다

journal.cli.journal.indexer.edge.event = 이벤트 타임스탬프가 { $integer } 범위를 벗어납니다

journal.cli.journal.indexer.edge.integer = 연결선 정수 필드 { $field } 값이 { $integer } 범위를 벗어납니다

journal.cli.journal.indexer.edge.json = { $path } 파일에서 연결선 원본 { $json } 구문 분석 실패: { $error }

journal.cli.journal.indexer.edge.kind = 알 수 없는 연결선 종류: { $kind }

journal.cli.journal.indexer.edge.path = 잘못된 관찰값 경로: { $path }

journal.cli.journal.indexer.edge.payload = { $source } 페이로드는 { $json } 객체여야 합니다. 입력값: { $value_type }

journal.cli.journal.indexer.edge.refresh = { $rel } 파일의 연결선 새로 고침을 건너뜁니다: { $error }

journal.cli.journal.indexer.edge.relation = 관찰값 관계에 { $kind_field } 필드가 없습니다

journal.cli.journal.indexer.edge.segment.day = 잘못된 구간 날짜: { $day }

journal.cli.journal.indexer.edge.segment.key = 잘못된 구간 키: { $segment }

journal.cli.journal.indexer.edge.segment.time = 구간 타임스탬프가 { $integer } 범위를 벗어납니다

journal.cli.journal.indexer.edge.src = 연결선 행에는 비어 있지 않은 문자열 { $src_field } 값이 필요합니다

journal.cli.journal.indexer.edge.string = { $value_type } 유형의 { $field } 값에 대해 { $python } 결과를 재현할 수 없습니다

journal.cli.journal.indexer.edge.target = 관찰값 관계의 { $target_field } 필드는 비어 있지 않은 문자열이어야 합니다

journal.cli.journal.indexer.edge.type = { $source } 연결선 종류는 문자열이어야 합니다. 입력값: { $value_type }

journal.cli.journal.indexer.edge.unsupported = 연결선 필드 { $field }에는 { $value_type } 값을 사용할 수 없습니다

journal.cli.journal.indexer.error.file = rescan-file 실패: { $detail }

journal.cli.journal.indexer.error.rebuild = 연결선 다시 만들기 실패: { $detail }

journal.cli.journal.indexer.error.reset = 초기화 실패: { $detail }

journal.cli.journal.indexer.error.scan = 스캔 실패: { $detail }

journal.cli.journal.indexer.files.activity.membership.insert = { $rel } 파일의 활동 소속 정보를 삽입하지 못했습니다: { $error }

journal.cli.journal.indexer.files.activity.provenance.insert = { $rel } 파일의 활동 출처를 삽입하지 못했습니다: { $error }

journal.cli.journal.indexer.files.calendar.listing = { $rel } 파일의 캘린더 목록을 만들지 못했습니다: { $error }

journal.cli.journal.indexer.files.calendar.note.insert = { $rel } 파일의 캘린더 메모를 삽입하지 못했습니다: { $error }

journal.cli.journal.indexer.files.chunk.group.offset.insert = { $rel } 파일의 조각 그룹 오프셋을 삽입하지 못했습니다: { $error }

journal.cli.journal.indexer.files.chunk.insert = { $rel } 파일의 조각을 삽입하지 못했습니다: { $error }

journal.cli.journal.indexer.files.chunk.source.mapping = { $rel } 파일의 조각을 원본에 대응시키지 못했습니다: { $error }

journal.cli.journal.indexer.files.classification.insert = { $rel } 파일의 분류를 삽입하지 못했습니다: { $error }

journal.cli.journal.indexer.files.content.read = { $rel } 파일의 내용을 읽지 못했습니다: { $error }

journal.cli.journal.indexer.files.facet = { $rel } 파일의 패싯 선언을 스캔하지 못했습니다: { $error }

journal.cli.journal.indexer.files.hidden = { $rel } 파일은 지금은 검색에서 제외됩니다: { $cause }

journal.cli.journal.indexer.files.memory.chain.serialization = { $rel } 파일의 기억 체인을 직렬화하지 못했습니다: { $error }

journal.cli.journal.indexer.files.memory.missing = { $rel } 파일의 검증된 기억 원본이 없습니다

journal.cli.journal.indexer.files.memory.origin.serialization = { $rel } 파일의 기억 출처를 직렬화하지 못했습니다: { $error }

journal.cli.journal.indexer.files.memory.original.insert = { $rel } 파일의 기억 원본을 삽입하지 못했습니다: { $error }

journal.cli.journal.indexer.files.memory.utf = { $rel } 파일의 기억 원본이 { $utf } 형식이 아닙니다: { $error }

journal.cli.journal.indexer.files.partial = { $rel } 파일의 일부는 지금은 검색에서 제외됩니다: { $cause }

journal.cli.journal.indexer.files.screen.text.source.insert = { $rel } 파일의 화면 텍스트 원본을 삽입하지 못했습니다: { $error }

journal.cli.journal.indexer.generation.locked = 세대: { $generation } (이 버전은 { $known }까지 읽을 수 있음, 쓰기 가능: 아니요)

journal.cli.journal.indexer.generation.writable = 세대: { $generation } (이 버전은 { $known }까지 읽을 수 있음, 쓰기 가능: 예)

journal.cli.journal.indexer.help.drain = 사용법: { $syntax }{ $line_break }대기열에 있는 검색 업데이트를 적용합니다. { $force_flag } 플래그를 사용하면 지연된 재시도도 포함합니다.{ $line_break }{ $budget_seconds_flag } 플래그를 사용하면 N초 후에 적용을 중지합니다. 저널 전체 업데이트는 남은 시간이 300초 미만이면 시작하지 않고 대기열에 남습니다.

journal.cli.journal.indexer.help.main = 사용법: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $syntax_continuation_4 }

journal.cli.journal.indexer.help.path = 사용법: { $syntax }

journal.cli.journal.indexer.help.status = 사용법: { $syntax }

journal.cli.journal.indexer.hidden.activity = 이 활동을 숨겼는지 알 수 없습니다: { $rel } 파일을 읽을 수 없습니다: { $error }

journal.cli.journal.indexer.hidden.damaged = 이 활동을 숨겼는지 알 수 없습니다: { $path } 파일에 항목이 아닌 줄이 있습니다

journal.cli.journal.indexer.hidden.days = 신체 데이터를 숨긴 날이 언제인지 알 수 없습니다: { $path } 파일을 읽을 수 없습니다

journal.cli.journal.indexer.hidden.trash = 저널이 무엇을 다시 만들고 있는지 알 수 없습니다: { $error }

journal.cli.journal.indexer.hidden.week = 이 주간 페이지에서 무엇이 제외되는지 알 수 없습니다: { $path } 파일을 읽을 수 없습니다

journal.cli.journal.indexer.hidden.weeks = 주간 페이지에서 무엇이 제외되는지 알 수 없습니다: { $path } 파일을 읽을 수 없습니다

journal.cli.journal.indexer.merge.commit = 색인은 정확하며 압축만 되지 않았습니다: { $fts } 병합을 확정하지 못했습니다: { $error }

journal.cli.journal.indexer.merge.failed = 색인은 정확하며 압축만 되지 않았습니다: { $fts } 병합 실패: { $error }

journal.cli.journal.indexer.merge.start = 색인은 정확하며 압축만 되지 않았습니다: { $fts } 병합 트랜잭션을 시작하지 못했습니다: { $error }

journal.cli.journal.indexer.migration.child = 구간 집계 이전에서 { $rel_segment } 항목을 유지했습니다: 하위 파일이 최신이 아닙니다: { $rel }

journal.cli.journal.indexer.migration.discovery = 구간 집계 이전에서 { $rel_segment } 항목을 유지했습니다: 처리 모듈을 찾지 못했습니다: { $error }

journal.cli.journal.indexer.migration.files = 이전 후에도 색인 파일이 남아 있습니다: { $paths }

journal.cli.journal.indexer.migration.mtime = 구간 집계 이전에서 { $rel_segment } 항목을 유지했습니다: { $rel } 파일의 수정 시각을 읽지 못했습니다: { $error }

journal.cli.journal.indexer.migration.retained = 구간 집계 이전에서 { $rel } 항목을 유지했습니다: { $error }

journal.cli.journal.indexer.migration.unclassified = 구간 집계 이전에서 { $rel_segment } 항목을 유지했습니다: 분류되지 않은 처리 모듈 Markdown { $rel }

journal.cli.journal.indexer.original.incomplete = { $rel } 파일의 기억 원본이 완전하지 않습니다: { $state }

journal.cli.journal.indexer.original.retained = { $rel } 파일의 기억 원본을 확인하지 못해 캐시된 색인을 유지했습니다: { $state }

journal.cli.journal.indexer.original.state.absent = 없음

journal.cli.journal.indexer.original.state.corrupt = 손상됨

journal.cli.journal.indexer.original.state.deleted = 삭제됨

journal.cli.journal.indexer.original.state.ready = 준비됨

journal.cli.journal.indexer.original.state.staged = 처리 대기 중

journal.cli.journal.indexer.original.state.unavailable = 사용할 수 없음 ({ $detail })

journal.cli.journal.indexer.original.state.unready = 준비되지 않음

journal.cli.journal.indexer.path.ready = 경로 조회: 준비됨

journal.cli.journal.indexer.path.unready = 경로 조회: 준비되지 않음

journal.cli.journal.indexer.progress.absent = 분류: 없음

journal.cli.journal.indexer.progress.complete = 분류: 완료

journal.cli.journal.indexer.progress.incomplete = 분류: 미완료

journal.cli.journal.indexer.progress.stalled = 분류: { $path } 경로에서 멈춤

journal.cli.journal.indexer.progress.unknown = 분류: 알 수 없는 경로에서 멈춤

journal.cli.journal.indexer.query.absent = 저널 색인이 없습니다: { $path }

journal.cli.journal.indexer.query.column.agent = 에이전트

journal.cli.journal.indexer.query.column.day = 날짜

journal.cli.journal.indexer.query.column.facet = 패싯

journal.cli.journal.indexer.query.empty = 저널 색인이 비어 있습니다: { $path }

journal.cli.journal.indexer.query.error = { $command }: { $detail }

journal.cli.journal.indexer.query.input = stdin 읽기 실패: { $error }

journal.cli.journal.indexer.query.locked = 저널 색인이 잠겨 있습니다 ({ $path }): { $detail }

journal.cli.journal.indexer.query.more = ... 외 { $remaining }개

journal.cli.journal.indexer.query.none = 결과가 없습니다

journal.cli.journal.indexer.query.output = stdout 쓰기 실패: { $error }

journal.cli.journal.indexer.query.owner = 연결 조회는 소유자만 실행할 수 있습니다

journal.cli.journal.indexer.query.prompt = 검색>

journal.cli.journal.indexer.query.showing = { $total ->
   *[other] 결과 { $total }개 중 { $first }-{ $last } 표시
}

journal.cli.journal.indexer.query.total = { $total ->
   *[other] 합계: 조각 { $total }개
}

journal.cli.journal.indexer.query.unreadable = 저널 색인을 읽을 수 없습니다 ({ $path }): { $detail }

journal.cli.journal.indexer.receipt.absent = 마지막 스캔: 정보 없음

journal.cli.journal.indexer.receipt.full.finished = 마지막 스캔: { $time } 전체 스캔, 색인 { $indexed }개, 색인에서 제외 { $removed }개, 실패 { $failed }개

journal.cli.journal.indexer.receipt.full.stopped = 마지막 스캔: { $time } 전체 스캔 중지됨: { $error }

journal.cli.journal.indexer.receipt.light.finished = 마지막 스캔: { $time } 간단한 스캔, 색인 { $indexed }개, 색인에서 제외 { $removed }개, 실패 { $failed }개

journal.cli.journal.indexer.receipt.light.stopped = 마지막 스캔: { $time } 간단한 스캔 중지됨: { $error }

journal.cli.journal.indexer.rel.absolute = { $rel }: { $rel } 값은 저널 기준 상대 경로여야 합니다

journal.cli.journal.indexer.rel.backslash = { $rel } 값에는 { $posix } 구분자를 사용해야 합니다

journal.cli.journal.indexer.rel.empty = { $rel } 값은 비워 둘 수 없습니다

journal.cli.journal.indexer.rel.invalidcomponent = { $rel } 값에는 빈 구성 요소, { $current_component } 또는 { $parent_component } 구성 요소가 있으면 안 됩니다

journal.cli.journal.indexer.rel.trash = { $rel } 값은 휴지통을 가리키면 안 됩니다

journal.cli.journal.indexer.scan.calendar.invites = 캘린더 초대를 아직 연결하지 못했습니다: { $error }

journal.cli.journal.indexer.scan.connections = 이번 다시 스캔에서 추가된 새 연관성이 없습니다. 아직 대기 중인 연관성을 지금 최신 상태로 만들려면 { $rebuild_command } 명령을 실행하세요.

journal.cli.journal.indexer.scan.connections.failed = 연관성을 개체 변경 사항과 대조하지 못했습니다: { $error }

journal.cli.journal.indexer.scan.deferred = 전체 검색 작업이 이미 이 변경 사항을 처리하고 있어 이번 확인은 그 작업에 맡겼습니다. 자세한 내용은 { $status_command } 명령을 실행하세요.

journal.cli.journal.indexer.scan.edge.skip = { $rel } 파일의 연결선 추출을 건너뜁니다: { $error }

journal.cli.journal.indexer.scan.failed = { $indexed ->
   *[other] 파일 { $indexed }개 색인, { $removed }개 색인에서 제외, { $skipped }개 건너뜀, { $failed }개 실패
}

journal.cli.journal.indexer.scan.failure = { $failed ->
   *[other] { $command }: 업데이트 { $failed }건을 색인하지 못했습니다. 위의 경고를 참조하세요
}

journal.cli.journal.indexer.scan.invalid.segment = { $rel } 파일의 연결선 추출을 건너뜁니다: 잘못된 구간 키 { $segment }

journal.cli.journal.indexer.scan.mtime = { $rel } 파일의 수정 시각을 읽지 못했습니다: { $error }

journal.cli.journal.indexer.scan.retained = { $count ->
   *[other] 간단한 스캔이 { $day } 날짜의 오래된 { $count }행을 유지했습니다. 그 날짜의 파일을 찾지 못했습니다. 이 행을 색인에서 제외하려면 { $full_flag } 플래그로 다시 실행하세요
}

journal.cli.journal.indexer.scan.summary = { $indexed ->
   *[other] 파일 { $indexed }개 색인, { $removed }개 색인에서 제외, { $skipped }개 건너뜀
}

journal.cli.journal.indexer.speaker.duplicate = { $composite_id } 항목의 화자 연결선 전사문에 중복된 { $field } { $sentence }

journal.cli.journal.indexer.speaker.missing = { $composite_id } 항목의 화자 연결선 전사문이 없습니다

journal.cli.journal.indexer.speaker.unresolved = { $composite_id } 항목의 화자 연결선 전사문을 확인하지 못했습니다

journal.cli.journal.indexer.status.check = 마지막 검색 확인: { $time }, 색인 { $indexed }개, 색인에서 제외 { $removed }개

journal.cli.journal.indexer.status.check.absent = 마지막 검색 확인: 정보 없음

journal.cli.journal.indexer.status.check.overdue = 마지막 검색 확인: 예정보다 늦음. 그 후 실행되었지만 완료되지 않았습니다

journal.cli.journal.indexer.status.failure = 실패: { $reason }

journal.cli.journal.indexer.status.health = 상태: { $state } ({ $description })

journal.cli.journal.indexer.status.queued = 대기열: { $queued }

journal.cli.journal.indexer.status.removals = 아직 대기 중인 색인 제외 작업: { $removals }

journal.cli.journal.indexer.status.wait.days = 가장 오래된 대기 항목: { $days }일 { $hours }시간 대기 중

journal.cli.journal.indexer.status.wait.hours = 가장 오래된 대기 항목: { $hours }시간 { $minutes }분 대기 중

journal.cli.journal.indexer.status.wait.minutes = 가장 오래된 대기 항목: { $minutes }분 대기 중

journal.cli.journal.indexer.status.wait.seconds = 가장 오래된 대기 항목: { $seconds }초 대기 중

journal.cli.journal.indexer.store.admission = { $operation } 작업의 색인 쓰기 진입 심사 실패: { $cause }

journal.cli.journal.indexer.store.busy = { $operation } 작업에 필요한 색인 쓰기가 이미 사용 중입니다: { $cause }

journal.cli.journal.indexer.store.encoding = 경로가 올바른 { $encoding } 형식이 아닙니다: { $path }

journal.cli.journal.indexer.store.generation = 검색 색인이 더 새로운 버전의 { $brand }에서 작성되었으므로(색인 세대 { $found }, 이 버전은 { $known }까지 읽을 수 있음) 이 버전은 색인을 변경하지 않습니다

journal.cli.journal.indexer.store.lookup.cause = { $lookup_command }: { $cause }

journal.cli.journal.indexer.store.missing = 파일을 찾지 못했습니다: { $path }

journal.cli.journal.indexer.store.original = { $path } 경로의 기억 원본을 확인하지 못해 캐시된 색인을 유지했습니다. 원본을 읽을 수 있게 되면 다시 시도하세요: { $detail }

journal.cli.journal.indexer.store.outside = 파일이 저널 디렉터리 밖에 있습니다: { $path }

journal.cli.journal.indexer.stream.json = { $path } 파일의 스트림 표시 { $syntax } 처리 실패: { $error }

journal.cli.journal.indexer.stream.path = { $rel_segment } 구간의 스트림 표시 경로를 확인하지 못했습니다: { $error }

journal.cli.journal.indexer.stream.read = { $path } 파일의 스트림 표시를 읽지 못했습니다: { $error }

journal.cli.journal.indexer.warning = 경고: { $warning }

journal.cli.journal.init.already.done = 내 저널은 이미 설정되어 있습니다. 확인하려면 { $cmd } 명령을 실행하세요.

journal.cli.journal.init.cancelled = 초기 설정을 취소했습니다.

journal.cli.journal.init.error.request = 초기 설정 요청 실패: { $message }

journal.cli.journal.init.error.utf8 = { $cmd } 명령의 인수는 올바른 UTF-8 형식이어야 합니다.

journal.cli.journal.init.finalized = 초기 설정이 완료되었습니다.

journal.cli.journal.init.help = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }브라우저를 열지 않고 터미널에서 새 저널을 설정합니다.{ $line_break }{ $line_break }하위 명령:{ $line_break }  { $sub_status }    현재 초기 설정 진행 상황과 표식 표시{ $line_break }  { $sub_mark }      표식 제안 표시 또는 다시 생성{ $line_break }  { $sub_lock }      제안된 표식을 영구적으로 잠금{ $line_break }  { $sub_thinking }  생각 선택 저장({ $choices }){ $line_break }  { $sub_finalize }  초기 설정 마치기({ $flag_tz } 선택 사항){ $line_break }{ $line_break }생각 선택지:{ $line_break }  { $tok_local }         이 컴퓨터에서 모델 실행{ $line_break }  { $tok_byo }           내 모델 사용{ $line_break }  { $tok_conf }  기밀 컴퓨팅 사용{ $line_break }  { $tok_later }         나중에 선택{ $line_break }{ $line_break }옵션:{ $line_break }  { $flag_accept }      현재 표식 제안 또는 새로 생성한 표식 제안을 잠금{ $line_break }  { $flag_prop }  특정 제안 ID를 잠금{ $line_break }  { $flag_think }     생각 선택({ $choices }){ $line_break }  { $flag_tz }     IANA 시간대 이름 설정{ $line_break }  { $flag_json }             컴퓨터가 읽을 수 있는 출력

journal.cli.journal.init.help.v2 = usage: { $cmd_flow }{ $line_break }       { $cmd_sub }{ $line_break }{ $line_break }브라우저를 열지 않고 터미널에서 새 저널을 설정합니다.{ $line_break }{ $line_break }하위 명령:{ $line_break }  { $sub_status }    현재 초기 설정 진행 상황, 이름, 표식 표시{ $line_break }  { $sub_name }      저널이 나를 부르는 이름 저장{ $line_break }  { $sub_mark }      표식 제안 표시 또는 다시 생성{ $line_break }  { $sub_lock }      제안된 표식을 영구적으로 잠금{ $line_break }  { $sub_thinking }  생각 선택 저장({ $choices }){ $line_break }  { $sub_finalize }  초기 설정 마치기({ $flag_name }, { $flag_tz } 선택 사항){ $line_break }{ $line_break }생각 선택지:{ $line_break }  { $tok_local }         이 컴퓨터에서 모델 실행{ $line_break }  { $tok_byo }           내 모델 사용{ $line_break }  { $tok_conf }  기밀 컴퓨팅 사용{ $line_break }  { $tok_later }         나중에 선택{ $line_break }{ $line_break }옵션:{ $line_break }  { $flag_name }          저널이 나를 부르는 이름 설정{ $line_break }  { $flag_accept }      현재 표식 제안 또는 새로 생성한 표식 제안을 잠금{ $line_break }  { $flag_prop }  특정 제안 ID를 잠금{ $line_break }  { $flag_think }     생각 선택({ $choices }){ $line_break }  { $flag_tz }     IANA 시간대 이름 설정{ $line_break }  { $flag_json }             컴퓨터가 읽을 수 있는 출력

journal.cli.journal.init.mark.already.locked = 내 저널의 표식은 이미 잠겨 있어 다시 생성할 수 없습니다.

journal.cli.journal.init.mark.conflict = 이 표식 제안은 더 이상 최신이 아닙니다. 현재 제안 ID를 보려면 { $cmd } 명령을 실행하세요.

journal.cli.journal.init.mark.locked = 잠근 표식: { $mark }

journal.cli.journal.init.mark.locked.mismatch = 내 저널의 표식은 이미 다른 ID({ $current })로 잠겨 있습니다.

journal.cli.journal.init.name.error.invalid = 이름을 일반 텍스트로 입력하세요.

journal.cli.journal.init.name.error.path = 파일 경로가 아니라 이름을 입력하세요.

journal.cli.journal.init.name.error.placeholder = 일반적인 호칭이 아니라 평소 쓰는 이름을 입력하세요. 내 저널은 이 이름으로 나를 다른 사람과 구별합니다.

journal.cli.journal.init.name.error.required = 저널에서 사용할 이름을 입력하세요.

journal.cli.journal.init.name.saved = 저장한 이름: { $name }

journal.cli.journal.init.noninteractive.mark = 내 저널의 표식이 아직 잠겨 있지 않습니다. { $flag_a } 또는 { $flag_b } 옵션을 전달하거나 먼저 { $cmd } 명령을 실행하세요.

journal.cli.journal.init.noninteractive.name = 아직 확인된 이름이 없습니다. { $flag } 옵션을 전달하거나 먼저 { $cmd } 명령을 실행하세요.

journal.cli.journal.init.noninteractive.thinking = 아직 저장된 생각 선택이 없습니다. { $flag } 옵션을 전달하세요.

journal.cli.journal.init.partial.mark.locked = 참고: 내 저널의 표식은 이미 영구적으로 잠겨 있습니다({ $mark }).

journal.cli.journal.init.prompt.mark = 이 표식을 잠그거나, 새로 생성하거나, 종료하시겠습니까? { $keys }:

journal.cli.journal.init.prompt.mark.invalid = 잠그려면 { $lock }, 다시 생성하려면 { $regen }, 종료하려면 { $quit } 키를 입력하세요.

journal.cli.journal.init.prompt.name.default = 이름 [{ $default }] (그대로 두려면 Enter 키를 누르세요):

journal.cli.journal.init.prompt.name.required = 이름(평소 불리는 이름):

journal.cli.journal.init.prompt.thinking = 생각 선택({ $tok_local }, { $tok_byo }, { $tok_conf }, { $tok_later }):

journal.cli.journal.init.prompt.timezone = 시간대(IANA 이름, 현재 값을 유지하려면 Enter 키를 누르세요):

journal.cli.journal.init.recovery.paused = 내 저널이 복구 중 일시 중지되었습니다. 확인하려면 { $cmd } 명령을 실행하세요.

journal.cli.journal.init.status.done = 초기 설정: 완료

journal.cli.journal.init.status.mark.locked = 표식(잠김): { $mark }

journal.cli.journal.init.status.mark.proposed = 표식(제안됨): { $mark }

journal.cli.journal.init.status.mark.unavailable = 표식: 지금은 확인할 수 없음

journal.cli.journal.init.status.mark.uncommitted = 표식: 아직 설정되지 않음

journal.cli.journal.init.status.name.confirmed = 이름: { $name }

journal.cli.journal.init.status.name.suggested = 이름: 아직 확인되지 않음(제안: { $name })

journal.cli.journal.init.status.name.unset = 이름: 아직 설정되지 않음

journal.cli.journal.init.status.pending = 초기 설정: 완료되지 않음

journal.cli.journal.init.status.proposal = 제안 ID: { $id }

journal.cli.journal.init.status.recovery = 초기 설정: 복구 중 일시 중지됨({ $state })

journal.cli.journal.init.status.thinking.saved = 생각: { $choice }

journal.cli.journal.init.status.thinking.unset = 생각: 아직 선택하지 않음

journal.cli.journal.init.thinking.download.failed = 생각 선택 { $local } 항목을 저장했지만 모델 다운로드가 시작되지 않았습니다: { $detail }

journal.cli.journal.init.thinking.label.byo = 내 모델

journal.cli.journal.init.thinking.label.confidential = 기밀 컴퓨팅

journal.cli.journal.init.thinking.local.unavailable = 이 컴퓨터에서는 로컬 생각을 사용할 수 없습니다. { $tok_byo }(내 모델), { $tok_conf }(기밀 컴퓨팅), { $tok_later } 중에서 하나를 선택하세요.

journal.cli.journal.init.thinking.saved = 저장한 생각 선택: { $choice }

journal.cli.journal.init.usage.flags.conflict = { $flag_a } 또는 { $flag_b } 중 하나만 선택하세요.

journal.cli.journal.init.usage.invalid.thinking = 알 수 없는 생각 옵션 '{ $choice }'. 사용할 수 있는 옵션: { $tok_local }, { $tok_byo }(내 모델), { $tok_conf }(기밀 컴퓨팅), { $tok_later }.

journal.cli.journal.init.usage.missing.name = { $cmd } 명령 뒤에 이름을 전달하세요(예: { $example }).

journal.cli.journal.init.usage.missing.proposal = { $cmd } 명령에서 얻은 제안 ID를 전달하세요.

journal.cli.journal.init.usage.missing.thinking = 생각 옵션을 선택하세요: { $tok_local }, { $tok_byo }(내 모델), { $tok_conf }(기밀 컴퓨팅), { $tok_later }.

journal.cli.journal.init.usage.missing.value = { $flag } 플래그의 값이 없습니다.

journal.cli.journal.init.usage.unknown = { $cmd } 명령의 알 수 없는 옵션 또는 인수: { $arg }

journal.cli.journal.local.directory = 실제 디렉터리가 아닙니다: { $path }

journal.cli.journal.local.failure = { $invocation } { $token }: { $message }

journal.cli.journal.local.resolution.config = 저널 확인 실패: 설정을 디코딩하지 못했습니다

journal.cli.journal.local.resolution.home = 저널 확인 실패: 홈 디렉터리를 사용할 수 없습니다

journal.cli.journal.local.unknown = 알 수 없는 로컬 작업

journal.cli.journal.lock.argument = 예기치 않은 인수

journal.cli.journal.lock.failed = 대시보드 PIN을 삭제하지 못했습니다. 다시 시도하세요.

journal.cli.journal.lock.help = 사용법: { $syntax }{ $line_break }{ $line_break }이 저널의 대시보드 PIN을 삭제합니다.

journal.cli.journal.lock.off = 대시보드 PIN이 꺼져 있습니다.

journal.cli.journal.notify.error.facet = { $invocation }: 오류: { $option } 옵션은 더 이상 지원하지 않습니다. 패싯 선택은 { $action_flag } 값에 넣으세요. 예: { $action_flag } { $example }

journal.cli.journal.notify.error.integer = { $invocation }: 오류: 인수 { $auto_dismiss_flag }: 잘못된 정수 값: '{ $value }'

journal.cli.journal.notify.error.message = { $invocation }: 오류: 다음 인수가 필요합니다: { $positional }

journal.cli.journal.notify.error.unknown = { $invocation }: 오류: 인식할 수 없는 인수: { $token }

journal.cli.journal.notify.error.value = { $invocation }: 오류: 인수 { $option }: 인수 1개가 필요합니다

journal.cli.journal.notify.failed = 알림을 보내지 못했습니다 ({ $channel } 프로세스가 실행 중인지 확인하세요)

journal.cli.journal.notify.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                  { $message_options }{ $line_break }{ $line_break }{ $channel } 채널로 알림을 보냅니다{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $positional }알림 메시지 텍스트{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $title_option }{ $gap_9 }알림 제목{ $line_break }{ $indent_2 }{ $icon_option }{ $gap_11 }{ $icon_set } 아이콘 이름 (기본값: { $mailbox }){ $line_break }{ $indent_2 }{ $event_option }{ $gap_9 }이벤트 이름 (기본값: { $default_show }{ $line_break }{ $indent_2 }{ $action_option }{ $gap_7 }클릭하면 열 URL 경로{ $line_break }{ $indent_2 }{ $app_option }{ $gap_13 }원본 앱 이름{ $line_break }{ $indent_2 }{ $badge_option }{ $gap_9 }배지 텍스트 또는 숫자{ $line_break }{ $syntax_continuation_18 }{ $line_break }                        N밀리초 후 자동으로 닫기{ $line_break }{ $indent_2 }{ $no_dismiss_option }{ $gap_10 }알림을 닫을 수 없게 설정{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }자세한 출력 사용{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }디버그 로깅 사용

journal.cli.journal.notify.sent = 알림을 보냈습니다

journal.cli.journal.notify.utf8 = 네이티브 저널 알림 실패: 소유자가 입력한 인수가 올바른 UTF-8 형식이 아닙니다

journal.cli.journal.process.admission = 저널 프로세스 진입 심사 실패: { $detail }

journal.cli.journal.process.body = 네이티브 저널 프로세스 실행 실패: { $token } 명령의 네이티브 본문이 없습니다

journal.cli.journal.process.launch = 네이티브 저널 프로세스 실행 실패: { $error }

journal.cli.journal.recovery.error.creds.field = 저장소 자격 증명 파일의 '{ $field }' 필드가 없거나 올바르지 않습니다.

journal.cli.journal.recovery.error.creds.json = 저장소 자격 증명 파일을 { $json } 객체로 읽지 못했습니다.

journal.cli.journal.recovery.error.creds.read = 저장소 자격 증명 파일을 읽지 못했습니다({ $reason }).

journal.cli.journal.recovery.error.key.cancelled = 복구 키 입력을 취소했습니다.

journal.cli.journal.recovery.error.key.empty = 복구 키는 비워 둘 수 없습니다.

journal.cli.journal.recovery.error.key.large = 입력한 복구 키가 너무 큽니다.

journal.cli.journal.recovery.error.key.read = 복구 키를 읽지 못했습니다({ $reason }).

journal.cli.journal.recovery.error.key.tty = 복구 키를 숨겨서 입력받을 수 있는 대화형 터미널이 없습니다. { $flag_a } 또는 { $flag_b } 옵션을 전달하세요.

journal.cli.journal.recovery.error.request = 복구 요청 실패: { $message }

journal.cli.journal.recovery.error.utf8 = { $cmd } 명령의 인수는 올바른 UTF-8 형식이어야 합니다.

journal.cli.journal.recovery.help = usage: { $cmd }{ $line_break }{ $line_break }일시 중지된 저널 복구를 페어링된 기기 없이 이 컴퓨터에서 확인, 재시도 또는 중지합니다.{ $line_break }{ $line_break }하위 명령:{ $line_break }  { $sub_status }  내 저널이 복구 중 일시 중지되었는지 표시{ $line_break }  { $sub_retry }   대기 중인 저널 복구 재시도{ $line_break }  { $sub_stop }    진행 중인 저널 복구 중지{ $line_break }{ $line_break }retry 옵션:{ $line_break }  { $flag_file }     파일에서 복구 키 읽기{ $line_break }  { $flag_stdin }           표준 입력에서 복구 키 읽기{ $line_break }  { $flag_snap }              예상 스냅샷 ID 확인{ $line_break }  { $flag_sub }          예상 하위 트리 확인{ $line_break }  { $flag_byo }  직접 운영하는 저장소의 자격 증명을 파일에서 읽기{ $line_break }  { $flag_broker }       저장된 백업 자격 증명을 새로 고칠 서비스 포털 URL 확인{ $line_break }  { $flag_json }                         컴퓨터가 읽을 수 있는 출력

journal.cli.journal.recovery.not.paused = 내 저널은 복구 중 일시 중지된 상태가 아닙니다.

journal.cli.journal.recovery.retry.accepted = 저널 복구가 완료되었습니다.

journal.cli.journal.recovery.retry.prompt = 복구 키:

journal.cli.journal.recovery.retry.storage.needed = 이 복원은 직접 운영하는 저장소에서 복사해 오는데, 내 저널에 그 저장소의 자격 증명이 없습니다. 브라우저에서 내 저널을 열고 자격 증명을 입력하세요. 또는 처음에 사용한 저장소 정보를 `repository`, `backend` 및 `credentials` 항목이 있는 JSON 파일에 넣고, `--byo-credentials-file` 옵션과 파일 경로를 붙여 다시 실행하세요.

journal.cli.journal.recovery.status.active.no = 진행 중: 아니요

journal.cli.journal.recovery.status.active.unknown = 진행 중: 알 수 없음

journal.cli.journal.recovery.status.active.yes = 진행 중: 예

journal.cli.journal.recovery.status.snapshot = 스냅샷: { $snapshot }

journal.cli.journal.recovery.status.source.byo = 원본: 직접 운영하는 저장소({ $backend }, { $repository })

journal.cli.journal.recovery.status.source.hosted = 원본: 암호화 백업({ $company } 운영)

journal.cli.journal.recovery.status.state = 복구: { $state }

journal.cli.journal.recovery.status.subtree = 하위 트리: { $subtree }

journal.cli.journal.recovery.stop.done = 복구를 중지했습니다.

journal.cli.journal.recovery.usage.key.argv = 복구 키는 명령줄에 쓰지 말고 { $flag_a } 옵션, { $flag_b } 옵션 또는 숨김 입력 프롬프트로 전달하세요.

journal.cli.journal.recovery.usage.key.conflict = { $flag_a } 또는 { $flag_b } 중 하나만 선택하세요.

journal.cli.journal.recovery.usage.missing.value = { $flag } 플래그의 값이 없습니다.

journal.cli.journal.recovery.usage.unknown = { $cmd } 명령의 알 수 없는 옵션 또는 인수: { $arg }

journal.cli.journal.resolution.config = 네이티브 저널 확인 실패: 설정을 디코딩하지 못했습니다

journal.cli.journal.resolution.home = 네이티브 저널 확인 실패: 홈 디렉터리를 사용할 수 없습니다

journal.cli.journal.root.inspect = 네이티브 저널 프로젝트 루트 확인 실패: 현재 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.journal.root.package = 네이티브 저널 프로젝트 루트 확인 실패: { $path } 경로에서 소스 체크아웃 또는 설치된 { $product } 패키지를 찾지 못했습니다

journal.cli.oauth.callback.failure = 로그인을 마치지 못했습니다. 내 저널로 돌아가 다시 시도하세요

journal.cli.oauth.callback.success = 로그인했습니다. 이 탭을 닫고 내 저널로 돌아가면 됩니다

journal.cli.oauth.oura.callback.allowed = Oura에서 허용했습니다. 이 탭은 닫아도 됩니다. 연결되면 터미널에 표시됩니다.

journal.cli.oauth.oura.callback.declined = Oura가 연결되지 않았습니다. 이 탭은 닫아도 됩니다.

journal.cli.oauth.oura.callback.rejected = Oura 승인이 거부되었습니다.

journal.cli.path.create = 저널 디렉터리를 만들지 못했습니다 ({ $source }): { $path }: { $error }

journal.cli.path.home = journal-path 실패: 홈 디렉터리를 확인하지 못했습니다

journal.cli.path.utf8 = journal-path 실패: 설정이 올바른 { $encoding } 형식이 아닙니다

journal.cli.social.failed = 완료하지 못했습니다: { $detail }

journal.cli.social.follow.done = { $sharer } 님이 공유한 스페이스를 팔로우합니다.

journal.cli.social.receive.added = { $activity_quantity ->
   *[other] { $sharer } 님이 새 활동 { $activities }개를 공유했습니다.
}

journal.cli.social.receive.failed = { $sharer } 님이 공유한 스페이스를 읽지 못했습니다: { $detail }

journal.cli.social.receive.none = { $sharer } 님이 새로 공유한 내용이 없습니다.

journal.cli.social.receive.nothing = 아직 팔로우하는 스페이스가 없습니다.

journal.cli.social.receive.removed = { $activity_quantity ->
   *[other] { $sharer } 님이 공유를 중지한 활동 { $activities }개가 내 저널에서 사라졌습니다.
}

journal.cli.social.receive.updated = { $activity_quantity ->
   *[other] { $sharer } 님이 자신이 공유한 활동 { $activities }개를 업데이트했습니다.
}

journal.cli.social.resolve.done = { $account } 계정: { $did }, 호스트: { $host }.

journal.cli.social.share.done = "{ $title }" 활동을 공유했습니다. 공유한 사람들에게 이 스페이스 주소를 보내면 그 사람들의 저널이 팔로우할 수 있습니다:{ $line_break }{ $space }

journal.cli.social.signed.out = 로그인되어 있지 않습니다. 다음 명령으로 시작하세요: { $sign_in }

journal.cli.social.signin.declined = 로그인이 거부되어 아무것도 변경되지 않았습니다.

journal.cli.social.signin.done = { $account } 계정으로 로그인했습니다.

journal.cli.social.signin.expired = 제시간에 로그인을 마치지 않았습니다. 처음부터 다시 하려면 다시 실행하세요.

journal.cli.social.signin.open = 로그인하려면 브라우저에서 이 주소를 여세요:{ $line_break }{ $address }

journal.cli.social.status.account = { $host } 호스트의 { $account } 계정으로 로그인되어 있습니다.

journal.cli.social.status.memories = { $memory_quantity ->
   *[other] 다른 사람이 공유한 활동 { $memories }개를 보관하고 있습니다.
}

journal.cli.social.status.shares = { $share_quantity ->
   *[other] 활동 { $shares }개를 공유하고 있습니다.
}

journal.cli.social.status.spaces = { $space_quantity ->
   *[other] 스페이스 { $spaces }개를 팔로우하고 있습니다.
}

journal.cli.social.sync.current = 공유한 모든 활동이 최신 상태입니다.

journal.cli.social.sync.removed = { $activity_quantity ->
   *[other] 내 저널에 더 이상 없는 공유 활동 { $activities }개를 제거했습니다.
}

journal.cli.social.sync.updated = { $activity_quantity ->
   *[other] 공유한 활동 { $activities }개를 업데이트했습니다.
}

journal.cli.social.unshare.done = 이 활동의 공유를 중지했으며, 공유했던 모든 스페이스에서 사라졌습니다.

journal.cli.social.unshare.unknown = 이 활동은 공유되어 있지 않습니다.

journal.cli.social.usage = usage: { $syntax }{ $line_break }{ $line_break }내 Atmosphere 계정의 스페이스를 통해 내 저널의 활동을 선택한 사람들과 공유하고, 다른 사람이 공유한 스페이스를 팔로우합니다. 내 저널은 다른 사람이 공유한 내용을 내 기억과 따로 보관합니다.

journal.cli.stats.arguments = usage: { $syntax }{ $line_break }{ $command }: 오류: 인식할 수 없는 인수: { $argument }

journal.cli.stats.cause.facet = 패싯 저장소 오류: { $detail }

journal.cli.stats.cause.invalid.day = 잘못된 날짜 { $day }. { $date_format } 형식의 실제 날짜가 필요합니다

journal.cli.stats.cause.io = { $path } 경로에 접근할 수 없습니다: { $detail }

journal.cli.stats.cause.path = 저널 경로 오류: { $detail }

journal.cli.stats.cause.read = 저널 읽기 오류: { $detail }

journal.cli.stats.cause.schema = 통계 검증 실패: { $schema } 값이 { $actual }입니다. 예상 { $expected }

journal.cli.stats.cause.timestamp = 통계 검증 실패: { $timestamp } 값은 비워 둘 수 없습니다

journal.cli.stats.cause.validation = 통계 검증 실패: { $detail }

journal.cli.stats.cause.write = 저널 원자적 쓰기 오류: { $detail }

journal.cli.stats.configuration = 저널의 일별 설정을 불러오지 못했습니다: { $error }

journal.cli.stats.day.cache = { $day } 날짜의 캐시를 저장하지 못했습니다: { $error }

journal.cli.stats.enumerate = 저널의 날짜 목록을 만들지 못했습니다: { $error }

journal.cli.stats.help = usage: { $syntax }{ $line_break }{ $line_break }{ $brand } 저널을 스캔하여 통계를 생성합니다{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $no_cache_option }{ $gap_5 }날짜별 캐시 사용 안 함(모든 날짜 강제로 다시 스캔){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }자세한 출력 사용{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }디버그 로깅 사용

journal.cli.stats.overrides = 통계 검증 실패: { $path } 파일에서 처리 모듈 재정의를 읽지 못했습니다

journal.cli.stats.publication.durable = 반영됨, 디스크에 저장되었는지 확실하지 않음: { $source }

journal.cli.stats.publication.observed = 반영됨, 결과를 확인했는지 확실하지 않음: { $source }

journal.cli.stats.roots = journal-stats 실패: { $error }

journal.cli.stats.saved = { $path } 파일에 통계를 저장했습니다

journal.cli.stats.tokens.directory = 토큰 디렉터리를 읽지 못했습니다: { $path }

journal.cli.stats.tokens.json = { $path } 파일의 잘못된 토큰 { $json_format }: { $error }

journal.cli.stats.tokens.load = { $path } 파일의 토큰 캐시를 불러오지 못했습니다: { $error }

journal.cli.stats.tokens.read = { $path } 파일의 토큰을 읽지 못했습니다: { $error }

journal.cli.stats.tokens.save = { $path } 파일의 토큰 캐시를 저장하지 못했습니다: { $error }

journal.cli.stats.validate = { $filename } 파일을 검증하지 못했습니다: { $error }

journal.cli.stats.write = { $filename } 파일을 쓰지 못했습니다: { $error }

journal.cli.stats.written = { $days ->
   *[other] { $days }일분의 통계를 { $path } 파일에 썼습니다
}

journal.cli.transcribe.audio.directory = 오디오 파일은 구간 디렉터리({ $pattern }) 안에 있어야 합니다. 현재 상위 디렉터리: { $parent }

journal.cli.transcribe.audio.format = 지원하지 않는 오디오 형식: { $extension }. 지원하는 형식: { $formats }

journal.cli.transcribe.audio.missing = 오디오 파일을 찾지 못했습니다.{ $line_break }  확인한 절대 경로:      { $absolute }{ $line_break }  확인한 저널 상대 경로: { $relative }

journal.cli.transcribe.backend.choice = 인수 { $backend_flag }: 잘못된 선택: '{ $backend }' (다음 중에서 선택하세요: { $choices })

journal.cli.transcribe.backend.duplicate = 인수 { $backend_flag }: 한 번만 지정할 수 있습니다

journal.cli.transcribe.batch.day = { $count ->
   *[other] { $verb }: { $count }일분을 읽지 못했습니다
}

journal.cli.transcribe.batch.day.record = { $verb }: { $count }일분을 읽지 못했습니다

journal.cli.transcribe.batch.failed = 전사: { $failed }개 실패

journal.cli.transcribe.claim.input.cancelled = 처리할 입력의 검증이 취소되었습니다

journal.cli.transcribe.claim.input.changed.commit = 반영하기 전에 처리할 입력이 변경되었습니다

journal.cli.transcribe.claim.input.changed.open = 여는 동안 처리할 입력이 변경되었습니다

journal.cli.transcribe.claim.input.changed.read = 읽는 동안 처리할 입력이 변경되었습니다

journal.cli.transcribe.claim.input.no.attempt = 입력에 해당하는 출력 시도가 없습니다

journal.cli.transcribe.claim.input.not.file = 처리할 입력이 일반 파일이 아닙니다

journal.cli.transcribe.claim.lock.entry.wrong.kind = { $kind ->
    [directory] 지속 잠금 항목은 일반 파일이어야 하지만 디렉터리입니다: { $path }
    [symlink] 지속 잠금 항목은 일반 파일이어야 하지만 심볼릭 링크입니다: { $path }
    [fifo] 지속 잠금 항목은 일반 파일이어야 하지만 명명된 파이프입니다: { $path }
    [socket] 지속 잠금 항목은 일반 파일이어야 하지만 소켓입니다: { $path }
    [reparse_point] 지속 잠금 항목은 일반 파일이어야 하지만 재분석 지점입니다: { $path }
   *[other] 지속 잠금 항목이 일반 파일이 아닙니다: { $path }
}

journal.cli.transcribe.claim.lock.invalid = 잘못된 지속 잠금 항목 { $name }

journal.cli.transcribe.claim.lock.missing = 지속 잠금의 상위 디렉터리가 없습니다: { $path }

journal.cli.transcribe.claim.lock.mode = 지속 잠금 항목의 모드 불일치: 예상 600, 실제 { $mode }: { $path }

journal.cli.transcribe.claim.lock.namespace = 잠금을 획득하는 동안 지속 잠금 항목이 변경되었습니다: { $path }

journal.cli.transcribe.claim.lock.parent.changed = 잠금을 획득하는 동안 지속 잠금의 상위 디렉터리가 변경되었습니다: { $path }

journal.cli.transcribe.claim.lock.parent.wrong.kind = { $kind ->
    [regular_file] 지속 잠금의 상위 항목은 디렉터리여야 하지만 일반 파일입니다: { $path }
    [symlink] 지속 잠금의 상위 항목은 디렉터리여야 하지만 심볼릭 링크입니다: { $path }
    [fifo] 지속 잠금의 상위 항목은 디렉터리여야 하지만 명명된 파이프입니다: { $path }
    [socket] 지속 잠금의 상위 항목은 디렉터리여야 하지만 소켓입니다: { $path }
    [reparse_point] 지속 잠금의 상위 항목은 디렉터리여야 하지만 재분석 지점입니다: { $path }
   *[other] 지속 잠금의 상위 항목이 디렉터리가 아닙니다: { $path }
}

journal.cli.transcribe.claim.parent.missing = 상위 디렉터리가 없습니다

journal.cli.transcribe.claim.root.absent = 저널 루트가 존재하지 않습니다

journal.cli.transcribe.claim.root.absolute = 저널 루트는 절대 경로여야 합니다

journal.cli.transcribe.claim.root.ancestor = 표준 저널 루트의 상위 경로에 UTF-8 형식이 아닌 부분이 있습니다

journal.cli.transcribe.claim.root.canonical.absolute = 표준 저널 루트가 절대 경로가 아닙니다

journal.cli.transcribe.claim.root.changed = 잠금을 획득하는 동안 저널 원본이 변경되었습니다

journal.cli.transcribe.claim.root.component = 표준 저널 루트에 마지막 구성 요소가 없습니다

journal.cli.transcribe.claim.root.directory = 저널 루트가 디렉터리가 아닙니다

journal.cli.transcribe.claim.root.invalid = 잘못된 저널 루트 { $path }: { $detail }

journal.cli.transcribe.claim.root.io = { $operation }: { $reason }

journal.cli.transcribe.claim.root.unsupported = 지원하지 않는 저널 루트 { $path }: { $detail }

journal.cli.transcribe.claim.segment.not.covered = 이 구간은 해당 출력 시도에 포함되지 않습니다

journal.cli.transcribe.claim.target.name = 잠금 대상 이름이 없습니다

journal.cli.transcribe.config.backend = 저널 설정의 잘못된 { $key } 값. 다음 중 하나를 선택하세요: { $backends }

journal.cli.transcribe.error.asset.absent = 비어 있지 않은 모델 자산 { $asset } 파일을 찾지 못했습니다. 찾아본 경로: { $paths }

journal.cli.transcribe.error.asset.digest = 모델 자산 { $asset } ({ $path })의 { $code_sha256 } 불일치: 실제 { $actual }, 예상 { $expected }

journal.cli.transcribe.error.asset.executable = 현재 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.transcribe.error.asset.override = { $code_solstone_transcribe_model_assets_dir }={ $directory } 디렉터리에 비어 있지 않은 모델 자산 { $asset } 파일이 없습니다

journal.cli.transcribe.error.audio.budget = { $path } 파일에서 디코딩한 샘플이 한도 { $limit }개를 초과했습니다

journal.cli.transcribe.error.audio.corrupt = 손상된 오디오 입력 { $path }: { $detail }

journal.cli.transcribe.error.audio.empty = 오디오 입력이 비어 있습니다: { $path }

journal.cli.transcribe.error.audio.ffmpeg = { $path } 파일의 { $code_ffmpeg } 오류: { $detail }

journal.cli.transcribe.error.audio.flush = { $iterations ->
    *[other] { $flushed ->
        *[other] { $path } 파일의 리샘플러 비우기가 { $iterations }회 반복 후에도 끝나지 않았습니다 (샘플 { $flushed }개 비움, { $remaining }개 아직 지연됨)
    }
}

journal.cli.transcribe.error.audio.io = { $path } 파일의 { $code_i_o } 오류: { $error }

journal.cli.transcribe.error.audio.sample.rate = 잘못된 { $code_wav } 샘플 속도: { $rate }

journal.cli.transcribe.error.audio.samples = { $path } 파일에서 디코딩된 오디오 샘플이 없습니다

journal.cli.transcribe.error.audio.sidecar.create = { $code_f32le } 사이드카 { $path } 파일을 만들 수 없습니다: { $error }

journal.cli.transcribe.error.audio.sidecar.sync = { $code_f32le } 사이드카 { $path } 파일을 디스크에 동기화할 수 없습니다: { $error }

journal.cli.transcribe.error.audio.sidecar.write = { $code_f32le } 사이드카 { $path } 파일을 쓸 수 없습니다: { $error }

journal.cli.transcribe.error.audio.stream = { $path } 파일에 오디오 스트림이 없습니다

journal.cli.transcribe.error.audio.wav.size = { $samples ->
   *[other] WAV 데이터가 { $riff_u32 } 필드에 담기에는 너무 큽니다: 샘플 { $samples }개
}

journal.cli.transcribe.error.backend.memory = 사용할 수 있는 { $code_stt } 백엔드가 없습니다 (사용 가능한 메모리: { $available }, 로컬 최솟값: { $floor })

journal.cli.transcribe.error.backend.platform = 이 호스트 플랫폼에서는 { $code_stt } 백엔드를 사용할 수 없습니다: { $backend }

journal.cli.transcribe.error.cancelled = 반영하기 전에 내장 전사가 취소되었습니다

journal.cli.transcribe.error.claim = { $path } 파일의 전사 소유권을 얻지 못했습니다: { $detail }

journal.cli.transcribe.error.confidential.confidential.audio.handling.is.disabled = 기밀 컴퓨팅 오디오 처리가 꺼져 있습니다

journal.cli.transcribe.error.confidential.confidential.lane.blocks.stt.backend.backend.raw.audio = 기밀 컴퓨팅 방식은 { $code_stt } 백엔드 { $backend } 사용을 차단합니다. 원본 오디오는 로컬에 있어야 합니다

journal.cli.transcribe.error.confidential.failure = 기밀 컴퓨팅 전사 { $reason }: { $detail }

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.status = 호스팅 { $code_stt } 서비스가 { $code_http } { $status } 상태를 반환했습니다

journal.cli.transcribe.error.confidential.hosted.stt.returned.http.unauthorized = 호스팅 { $code_stt } 서비스가 { $code_http } 401 상태를 반환했습니다

journal.cli.transcribe.error.confidential.the.confidential.admission.probe.failed = 기밀 컴퓨팅 진입 심사 점검에 실패했습니다

journal.cli.transcribe.error.confidential.the.confidential.attestation.channel.is.not.ready = 기밀 컴퓨팅 원격 증명 채널이 준비되지 않았습니다

journal.cli.transcribe.error.confidential.the.confidential.endpoint.has.no.credential = 기밀 컴퓨팅 엔드포인트에 자격 증명이 없습니다

journal.cli.transcribe.error.confidential.the.confidential.lane.has.no.confidential.byo.endpoint = 기밀 컴퓨팅 방식에 기밀 컴퓨팅 { $code_byo } 엔드포인트가 없습니다

journal.cli.transcribe.error.confidential.the.confidential.lane.is.no.longer.active = 기밀 컴퓨팅 방식이 더 이상 활성 상태가 아닙니다

journal.cli.transcribe.error.confidential.word.a.word.entry.was.blank = 단어 항목이 비어 있었습니다

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.a.required.key = 단어 항목에 필수 키가 없었습니다

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.end = 단어 항목에 `end` 키가 없었습니다

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.start = 단어 항목에 `start` 키가 없었습니다

journal.cli.transcribe.error.confidential.word.a.word.entry.was.missing.word = 단어 항목에 `word` 키가 없었습니다

journal.cli.transcribe.error.confidential.word.a.word.entry.was.not.an.object = 단어 항목이 객체가 아니었습니다

journal.cli.transcribe.error.confidential.word.contract = 호스팅 { $code_stt } 응답이 상세 { $code_json } 규약을 위반했습니다: { $detail }

journal.cli.transcribe.error.confidential.word.response.had.no.words.array = 응답에 words 배열이 없었습니다

journal.cli.transcribe.error.confidential.word.response.had.text.but.no.word.timings = 응답에 텍스트는 있지만 단어별 시각이 없었습니다

journal.cli.transcribe.error.confidential.word.response.was.not.an.object = 응답이 객체가 아니었습니다

journal.cli.transcribe.error.confidential.word.response.was.not.json = 응답이 { $code_json } 형식이 아니었습니다

journal.cli.transcribe.error.confidential.word.word.key.was.not.a.finite.number.found = 단어의 `{ $key }` 값이 유한한 숫자가 아니었습니다 (실제 { $found })

journal.cli.transcribe.error.coreml.failure = { $code_parakeet } { $code_coreml } { $reason }: { $detail }

journal.cli.transcribe.error.coreml.helper.json.was.not.an.object = 보조 프로그램의 { $code_json } 응답이 객체가 아니었습니다

journal.cli.transcribe.error.coreml.helper.response.has.invalid.key = 보조 프로그램 응답의 { $key } 값이 올바르지 않습니다

journal.cli.transcribe.error.coreml.helper.response.missing.key = 보조 프로그램 응답에 { $key } 값이 없습니다

journal.cli.transcribe.error.coreml.helper.response.missing.token.timings = 보조 프로그램 응답에 { $code_token_timings } 값이 없습니다

journal.cli.transcribe.error.coreml.helper.returned.transcript.text.without.token.timings = 보조 프로그램이 토큰별 시각 없이 전사 텍스트를 반환했습니다

journal.cli.transcribe.error.coreml.helper.token.timings.collapsed.to.no.words = 보조 프로그램의 토큰별 시각을 합쳤지만 단어가 하나도 나오지 않았습니다

journal.cli.transcribe.error.coreml.helper.version.json.was.not.an.object = 보조 프로그램의 버전 { $code_json } 응답이 객체가 아니었습니다

journal.cli.transcribe.error.coreml.helper.version.response.missing.field = 보조 프로그램의 버전 응답에 { $field } 필드가 없습니다

journal.cli.transcribe.error.coreml.missing.stderr.pipe = { $code_stderr } 파이프가 없습니다

journal.cli.transcribe.error.coreml.missing.stdout.pipe = { $code_stdout } 파이프가 없습니다

journal.cli.transcribe.error.coreml.name.reader.panicked = { $name } 읽기 스레드가 비정상 종료되었습니다

journal.cli.transcribe.error.coreml.parakeet.coreml.model.is.not.installed.yet.path = { $code_parakeet } { $code_coreml } 모델이 아직 설치되지 않았습니다: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.exited.with.status = { $code_parakeet } 보조 프로그램이 종료되었습니다: { $status }

journal.cli.transcribe.error.coreml.parakeet.helper.is.missing.path = { $code_parakeet } 보조 프로그램이 없습니다: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.a.file.path = { $code_parakeet } 보조 프로그램이 파일이 아닙니다: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.is.not.executable.path = { $code_parakeet } 보조 프로그램을 실행할 수 없습니다: { $path }

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out = { $code_parakeet } 보조 프로그램 시간 초과

journal.cli.transcribe.error.coreml.parakeet.helper.timed.out.after.seconds.s = { $code_parakeet } 보조 프로그램 시간 초과: { $seconds }초

journal.cli.transcribe.error.coreml.publication.busy = { $code_parakeet } { $code_coreml } 반영 잠금이 사용 중입니다

journal.cli.transcribe.error.coreml.token.timing.must.be.an.object = 토큰별 시각은 객체여야 합니다

journal.cli.transcribe.error.cpp.device.must.be.one.of.auto.cpu = 장치는 다음 중 하나여야 합니다: { $code_auto_cpu }

journal.cli.transcribe.error.cpp.failure = { $code_parakeet_cpp } { $reason }: { $detail }

journal.cli.transcribe.error.cpp.parakeet.cpp.is.only.supported.on.linux.and = { $code_parakeet_cpp } 엔진은 linux와 windows에서만 지원됩니다

journal.cli.transcribe.error.cpp.parakeet.server.is.not.ready.yet = { $code_parakeet } 보조 프로그램이 아직 준비되지 않았습니다.

journal.cli.transcribe.error.cpp.response.has.text.but.no.word.timings = 응답에 텍스트는 있지만 단어별 시각이 없습니다

journal.cli.transcribe.error.cpp.word.timing.contains.invalid.numeric.value = 단어별 시각에 잘못된 숫자 값이 있습니다

journal.cli.transcribe.error.cpp.word.timing.text.was.blank = 단어별 시각의 텍스트가 비어 있었습니다

journal.cli.transcribe.error.input.inspect = 입력 { $path } 파일을 확인하지 못했습니다: { $detail }

journal.cli.transcribe.error.orphan = 짝이 없는 { $code_npz } { $path } 파일을 제거하지 못했습니다: { $detail }

journal.cli.transcribe.error.payload.parent = 전사문 저장 위치에 상위 디렉터리가 없습니다

journal.cli.transcribe.error.process.admission = 호스팅 실행 진입 심사 실패: { $reason }

journal.cli.transcribe.error.process.capability = 호스트 기능을 사용할 수 없습니다: { $needed }

journal.cli.transcribe.error.process.command = 빈 명령은 실행할 수 없습니다

journal.cli.transcribe.error.process.confirm = 실행 후 pid { $pid } 확인 실패: { $error }

journal.cli.transcribe.error.process.explicit = 이 권한 주체는 소유 주체 없음으로 명시되어 있지 않습니다

journal.cli.transcribe.error.process.identity = 실행된 pid { $pid } 프로세스의 시작 시점 식별 정보를 얻지 못했습니다

journal.cli.transcribe.error.process.log = 운영 로그를 준비하지 못했습니다: { $error }

journal.cli.transcribe.error.process.output = 하위 프로세스의 출력을 사용할 수 없습니다

journal.cli.transcribe.error.process.spawn = 하위 프로세스를 실행하지 못했습니다: { $error }

journal.cli.transcribe.error.process.terminate = 하위 프로세스를 종료하지 못했습니다: { $error }

journal.cli.transcribe.error.process.unowned.reason = { $code_explicitlyunowned } 이유는 비워 둘 수 없습니다

journal.cli.transcribe.error.speaker.analysis = 화자 분석 실패: { $stage }/{ $reason }

journal.cli.transcribe.error.statement.field = 전체 전사문의 발언에 올바른 { $field } 필드가 없습니다

journal.cli.transcribe.error.terminal.payload = 최종 상태 페이로드를 준비하지 못했습니다: { $detail }

journal.cli.transcribe.error.terminal.payload.path = 최종 상태 페이로드 { $path } 파일을 준비하거나 제거하지 못했습니다: { $detail }

journal.cli.transcribe.error.terminal.request = 최종 상태 쓰기 요청을 직렬화하지 못했습니다: { $detail }

journal.cli.transcribe.error.transcript.payload = 전사문 페이로드를 준비하지 못했습니다: { $detail }

journal.cli.transcribe.error.transcript.payload.path = 전사문 페이로드 { $path } 파일을 준비하거나 제거하지 못했습니다: { $detail }

journal.cli.transcribe.error.transcript.request = 전사문 쓰기 요청을 직렬화하지 못했습니다: { $detail }

journal.cli.transcribe.error.vad.contract.exit = { $code_vad } 보조 프로그램 규약 오류 (종료 코드 { $code }): { $detail }

journal.cli.transcribe.error.vad.contract.exit.stderr = { $code_vad } 보조 프로그램 규약 오류 (종료 코드 { $code }): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.contract.signal = { $code_vad } 보조 프로그램 규약 오류 (종료 코드 없음): { $detail }

journal.cli.transcribe.error.vad.contract.signal.stderr = { $code_vad } 보조 프로그램 규약 오류 (종료 코드 없음): { $detail }: { $stderr }

journal.cli.transcribe.error.vad.could.not.create.vad.input.directory.error = { $code_vad } 입력 디렉터리를 만들지 못했습니다: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.error = { $code_vad } 입력 디렉터리를 제거하지 못했습니다: { $error }

journal.cli.transcribe.error.vad.could.not.remove.vad.input.directory.input.remains.in = { $code_vad } 입력 디렉터리를 제거하지 못했습니다: 입력이 아직 사용 중입니다

journal.cli.transcribe.error.vad.could.not.send.vad.request.error = { $code_vad } 요청을 보내지 못했습니다: { $error }

journal.cli.transcribe.error.vad.could.not.serialize.vad.request.error = { $code_vad } 요청을 직렬화하지 못했습니다: { $error }

journal.cli.transcribe.error.vad.error.empty = { $code_vad } 오류 응답이 비어 있었습니다

journal.cli.transcribe.error.vad.error.many = { $code_vad } 오류 응답이 한 줄을 넘었습니다

journal.cli.transcribe.error.vad.error.utf8 = { $code_vad } 오류 응답이 { $code_utf_8 } 형식이 아니었습니다: { $error }

journal.cli.transcribe.error.vad.helper = { $code_vad } 보조 프로그램 { $reason } (종료 코드 { $code }): { $detail }

journal.cli.transcribe.error.vad.launch.failed = { $code_vad } 보조 프로그램 { $path } 파일을 실행하지 못했습니다: { $detail }

journal.cli.transcribe.error.vad.response.empty = { $code_vad } 응답이 비어 있었습니다

journal.cli.transcribe.error.vad.response.many = { $code_vad } 응답이 한 줄을 넘었습니다

journal.cli.transcribe.error.vad.response.utf8 = { $code_vad } 응답이 { $code_utf_8 } 형식이 아니었습니다: { $error }

journal.cli.transcribe.error.vad.vad.error.response.lacks.schema.reason.or.detail = { $code_vad } 오류 응답에 스키마, 이유 또는 세부 정보가 없습니다

journal.cli.transcribe.error.vad.vad.error.response.must.be.an.object = { $code_vad } 오류 응답은 객체여야 합니다

journal.cli.transcribe.error.vad.vad.error.response.violates.its.schema = { $code_vad } 오류 응답이 스키마를 위반합니다

journal.cli.transcribe.error.vad.vad.error.response.was.not.json.error = { $code_vad } 오류 응답이 { $code_json } 형식이 아니었습니다: { $error }

journal.cli.transcribe.error.vad.vad.helper.stdin.was.unavailable = { $code_vad } 보조 프로그램의 { $code_stdin } 입력을 사용할 수 없었습니다

journal.cli.transcribe.error.vad.vad.helper.terminated.without.an.exit.code = { $code_vad } 보조 프로그램이 종료 코드 없이 종료되었습니다

journal.cli.transcribe.error.vad.vad.response.has.an.unknown.schema = { $code_vad } 응답의 스키마를 알 수 없습니다

journal.cli.transcribe.error.vad.vad.response.has.no.boolean.has.speech = { $code_vad } 응답에 불린 { $code_has_speech } 값이 없습니다

journal.cli.transcribe.error.vad.vad.response.has.no.non.empty.field = { $code_vad } 응답에 비어 있지 않은 { $field } 필드가 없습니다

journal.cli.transcribe.error.vad.vad.response.has.no.non.negative.finite.field = { $code_vad } 응답에 0 이상의 유한한 { $field } 필드가 없습니다

journal.cli.transcribe.error.vad.vad.response.has.no.speech.array = { $code_vad } 응답에 음성 배열이 없습니다

journal.cli.transcribe.error.vad.vad.response.must.be.an.object = { $code_vad } 응답은 객체여야 합니다

journal.cli.transcribe.error.vad.vad.response.was.not.json.error = { $code_vad } 응답이 { $code_json } 형식이 아니었습니다: { $error }

journal.cli.transcribe.error.vad.vad.speech.entry.ends.before.it.starts = { $code_vad } 음성 항목의 끝이 시작보다 앞섭니다

journal.cli.transcribe.error.vad.vad.speech.entry.has.no.valid.field.sample.index = { $code_vad } 음성 항목에 올바른 { $field } 샘플 인덱스가 없습니다

journal.cli.transcribe.error.vad.vad.speech.entry.must.be.an.object = { $code_vad } 음성 항목은 객체여야 합니다

journal.cli.transcribe.error.vad.wait.failed = { $code_vad } 보조 프로그램의 종료를 기다리지 못했습니다: { $detail }

journal.cli.transcribe.error.vad.write = { $code_vad } 입력을 쓰지 못했습니다: { $detail }

journal.cli.transcribe.error.voice.wait = 내 목소리만 남기는 전사가 대기 중입니다: { $detail }

journal.cli.transcribe.error.windows.admission.deadline.exceeded = 제한된 보조 프로그램의 진입 심사가 제한 시간 안에 완료되지 않았습니다

journal.cli.transcribe.error.windows.blocked = { $detail }. 이전 보조 프로그램의 정리가 새 실행을 막고 있습니다: { $blockers }

journal.cli.transcribe.error.windows.cancelled = 제한된 보조 프로그램이 취소되었습니다

journal.cli.transcribe.error.windows.cleanup = { $detail }. 반환 시점에 정리가 완료되지 않았습니다: { $cleanup }

journal.cli.transcribe.error.windows.cleanup.blocked = { $detail }. 반환 시점에 정리가 완료되지 않았습니다: { $cleanup }. 이전 보조 프로그램의 정리가 새 실행을 막고 있습니다: { $blockers }

journal.cli.transcribe.error.windows.cleanup.contended = 제한된 보조 프로그램의 정리 진입을 두고 다른 작업과 경합 중입니다

journal.cli.transcribe.error.windows.cleanup.pending = 이전에 실행한 제한된 보조 프로그램의 정리가 새 실행을 막고 있습니다

journal.cli.transcribe.error.windows.current.directory.not.directory = 제한된 보조 프로그램의 현재 디렉터리가 디렉터리가 아닙니다

journal.cli.transcribe.error.windows.current.directory.outside.package = 제한된 보조 프로그램의 현재 디렉터리가 패키지 루트 밖에 있습니다

journal.cli.transcribe.error.windows.current.directory.unavailable = 제한된 보조 프로그램의 현재 디렉터리를 표준 경로로 변환하지 못했습니다

journal.cli.transcribe.error.windows.deadline.exceeded = 제한된 보조 프로그램이 제한 시간 안에 완료되지 않았습니다

journal.cli.transcribe.error.windows.executable.not.file = 제한된 보조 프로그램의 실행 파일이 일반 파일이 아닙니다

journal.cli.transcribe.error.windows.executable.outside.package = 제한된 보조 프로그램의 실행 파일이 패키지 루트 밖에 있습니다

journal.cli.transcribe.error.windows.executable.unavailable = 제한된 보조 프로그램의 실행 파일을 표준 경로로 변환하지 못했습니다

journal.cli.transcribe.error.windows.input.limit.exceeded = 제한된 보조 프로그램의 입력이 선언된 바이트 제한을 초과합니다

journal.cli.transcribe.error.windows.input.write.failed = 제한된 보조 프로그램의 입력을 쓰지 못했습니다

journal.cli.transcribe.error.windows.io.worker.start.failed = 제한된 보조 프로그램의 { $stream } { $code_i_o } 작업자를 시작하지 못했습니다

journal.cli.transcribe.error.windows.job.not.quiescent = 제한된 보조 프로그램이 완료되었지만 Job의 모든 작업이 멈췄는지 확인하지 못했습니다

journal.cli.transcribe.error.windows.launch.failed = 소유한 하위 프로세스의 식별 정보를 얻기 전에 제한된 보조 프로그램이 실패했습니다

journal.cli.transcribe.error.windows.launch.finalization.failed = 네이티브 실행 마무리 실패: { $detail }

journal.cli.transcribe.error.windows.missing.system.root = 제한된 보조 프로그램의 환경에는 비어 있지 않은 { $code_systemroot } 값이 있어야 합니다

journal.cli.transcribe.error.windows.output.limit.exceeded = 제한된 보조 프로그램의 { $stream } 출력이 선언된 바이트 제한을 초과했습니다

journal.cli.transcribe.error.windows.output.read.failed = 제한된 보조 프로그램의 { $stream } 출력을 읽지 못했습니다

journal.cli.transcribe.error.windows.package.root.unavailable = 제한된 보조 프로그램의 패키지 루트를 표준 경로로 변환하지 못했습니다

journal.cli.transcribe.error.windows.path.environment.refused = 제한된 보조 프로그램의 환경에는 { $code_path } 값이 있으면 안 됩니다

journal.cli.transcribe.error.windows.path.not.representable = 제한된 보조 프로그램의 경로를 관리되는 Windows 명령 형식으로 나타낼 수 없습니다

journal.cli.transcribe.error.windows.process.observation.failed = 제한된 보조 프로그램의 프로세스 상태를 확인하지 못했습니다

journal.cli.transcribe.error.windows.zero.limit = 제한된 보조 프로그램의 { $stream } 바이트 제한은 0이 아니어야 합니다

journal.cli.transcribe.error.windows.zero.timeout = 제한된 보조 프로그램의 제한 시간은 0이 아니어야 합니다

journal.cli.transcribe.error.writer.base.time.us.of.day.is.outside.a.day = { $code_base_time_us_of_day } 값이 하루 범위를 벗어납니다

journal.cli.transcribe.error.writer.byte.count.does.not.match.shape = { $code_byte_count } 값이 배열 형태와 일치하지 않습니다

journal.cli.transcribe.error.writer.byte.count.is.too.large = { $code_byte_count } 값이 너무 큽니다

journal.cli.transcribe.error.writer.cancelled = 진입 심사 전에 전사문 반영이 취소되었습니다

journal.cli.transcribe.error.writer.destination = 대상 위치가 이미 존재합니다: { $path }

journal.cli.transcribe.error.writer.dtype.must.be.float32.le = { $code_dtype } 값은 { $code_float32_le } 형식이어야 합니다

journal.cli.transcribe.error.writer.duration.and.noisy.must.be.provided.together = duration 값과 noisy 값은 함께 제공해야 합니다

journal.cli.transcribe.error.writer.durations.s.count.does.not.match.shape = { $code_durations_s } 개수가 배열 형태와 일치하지 않습니다

journal.cli.transcribe.error.writer.durations.s.must.be.finite.f32.values = { $code_durations_s } 값은 유한한 { $code_f32 } 값이어야 합니다

journal.cli.transcribe.error.writer.encoder.must.be.nonempty = 인코더는 비워 둘 수 없습니다

journal.cli.transcribe.error.writer.field.must.be.a.boolean = { $field } 필드는 불린이어야 합니다

journal.cli.transcribe.error.writer.field.must.be.a.finite.number = { $field } 필드는 유한한 숫자여야 합니다

journal.cli.transcribe.error.writer.field.must.be.a.string = { $field } 필드는 문자열이어야 합니다

journal.cli.transcribe.error.writer.field.must.be.an.array = { $field } 필드는 배열이어야 합니다

journal.cli.transcribe.error.writer.field.must.be.an.integer = { $field } 필드는 정수여야 합니다

journal.cli.transcribe.error.writer.field.must.be.an.unsigned.integer = { $field } 필드는 부호 없는 정수여야 합니다

journal.cli.transcribe.error.writer.header.numbers.must.be.finite = 헤더의 숫자는 유한해야 합니다

journal.cli.transcribe.error.writer.id.range = ID는 { $code_1_i32_max } 범위에 있어야 합니다

journal.cli.transcribe.error.writer.invalid.f32.payload.chunk = 잘못된 { $code_f32 } 페이로드 조각

journal.cli.transcribe.error.writer.jsonl.path.and.npz.path.must.be.sibling.files = { $code_jsonl_path } 및 { $code_npz_path } 경로는 같은 디렉터리에 있고 확장자를 뺀 이름이 같은 파일이어야 합니다

journal.cli.transcribe.error.writer.missing.required.field.key = 필수 필드 { $key } 누락

journal.cli.transcribe.error.writer.noisy.s.is.required.when.noisy.rms.is.present = { $code_noisy_rms } 값이 있으면 { $code_noisy_s } 값이 필요합니다

journal.cli.transcribe.error.writer.npz.cancelled = 취소됨

journal.cli.transcribe.error.writer.npz.count = { $code_npz } 안의 파일 개수가 예상과 다릅니다

journal.cli.transcribe.error.writer.npz.members = { $code_npz } 안의 파일이 전사문 사이드카 규약과 일치하지 않습니다

journal.cli.transcribe.error.writer.npz.missing = { $code_npz } 안에 { $name } 파일이 없습니다

journal.cli.transcribe.error.writer.npz.parent = npz 저장 위치에 상위 디렉터리가 없습니다

journal.cli.transcribe.error.writer.npz.readback = { $code_npz } 안의 { $name } 파일을 다시 읽은 내용이 쓴 내용과 다릅니다

journal.cli.transcribe.error.writer.output.path.has.no.parent = 출력 경로에 상위 디렉터리가 없습니다

journal.cli.transcribe.error.writer.output.paths.must.be.nonempty = 출력 경로는 비워 둘 수 없습니다

journal.cli.transcribe.error.writer.payload.finite = 임베딩 페이로드의 { $row }행 { $column }열 값이 유한하지 않습니다

journal.cli.transcribe.error.writer.payload.format.must.be.raw.f32le.row.major.v1 = { $code_payload_format } 값은 { $code_raw_f32le_row_major_v1 } 형식이어야 합니다

journal.cli.transcribe.error.writer.payload.size.does.not.match.byte.count = 페이로드 크기가 { $code_byte_count } 값과 일치하지 않습니다

journal.cli.transcribe.error.writer.prior.jsonl.snapshot.is.missing = 이전 jsonl 스냅샷이 없습니다

journal.cli.transcribe.error.writer.prior.npz.snapshot.is.missing = 이전 npz 스냅샷이 없습니다

journal.cli.transcribe.error.writer.prior.restore.refused = 이전 상태 복원이 거부되었습니다

journal.cli.transcribe.error.writer.private.stage.is.missing = 내부 준비 디렉터리가 없습니다

journal.cli.transcribe.error.writer.private.transcript.copy.did.not.match.the.staged.file = 내부 전사문 사본이 준비 파일과 일치하지 않았습니다

journal.cli.transcribe.error.writer.private.transcript.jsonl.is.missing = 내부 전사문 jsonl 파일이 없습니다

journal.cli.transcribe.error.writer.rounded.header.number.is.not.json.representable = 반올림한 헤더 숫자를 { $code_json } 형식으로 나타낼 수 없습니다

journal.cli.transcribe.error.writer.schema = 알 수 없는 스키마: { $schema }

journal.cli.transcribe.error.writer.segment.meta.must.be.an.object = { $code_segment_meta } 값은 객체여야 합니다

journal.cli.transcribe.error.writer.shape.byte.count.overflows = 배열 형태로 계산한 바이트 수가 범위를 초과합니다

journal.cli.transcribe.error.writer.shape.must.be.row.count.width = 배열 형태는 { $code_row_count_256 } 형식이어야 합니다

journal.cli.transcribe.error.writer.shape.row.count.is.too.large = 배열 형태의 행 개수가 너무 큽니다

journal.cli.transcribe.error.writer.speaker.evidence.multi.fraction.is.required.with.speaker.evidence = { $code_speaker_evidence } 값에는 { $code_speaker_evidence_multi_fraction } 값이 필요합니다

journal.cli.transcribe.error.writer.speaker.evidence.version.is.required.with.speaker.evidence = { $code_speaker_evidence } 값에는 { $code_speaker_evidence_version } 값이 필요합니다

journal.cli.transcribe.error.writer.speaker.must.be.a.string.integer.null.or.absent = speaker 값은 문자열, 정수 또는 null이거나 없어야 합니다

journal.cli.transcribe.error.writer.speech.loud.windows.is.required.when.loud.windows.is = { $code_loud_windows } 값이 양수이면 { $code_speech_loud_windows } 값이 필요합니다

journal.cli.transcribe.error.writer.stage.path.already.exists = 준비 경로가 이미 존재합니다

journal.cli.transcribe.error.writer.stage.path.is.a.symlink = 준비 경로가 심볼릭 링크입니다

journal.cli.transcribe.error.writer.stage.path.is.not.a.private.directory = 준비 경로가 내부 디렉터리가 아닙니다

journal.cli.transcribe.error.writer.stale.npz.unlink.refused = 오래된 npz 파일 삭제가 거부되었습니다

journal.cli.transcribe.error.writer.statement = 발언 { $index }: { $detail }

journal.cli.transcribe.error.writer.statement.duplicate = 발언 { $index }의 ID { $id } 중복

journal.cli.transcribe.error.writer.statement.id.is.not.a.transcript.statement.id = 발언 ID가 전사문 발언 ID가 아닙니다

journal.cli.transcribe.error.writer.statement.id.is.outside.i32 = 발언 ID가 { $code_i32 } 범위를 벗어납니다

journal.cli.transcribe.error.writer.statement.id.missing = 발언 { $index }에 ID가 없습니다

journal.cli.transcribe.error.writer.statement.ids.count.does.not.match.shape = { $code_statement_ids } 개수가 배열 형태와 일치하지 않습니다

journal.cli.transcribe.error.writer.statement.ids.must.be.unique = 발언 ID는 서로 달라야 합니다

journal.cli.transcribe.error.writer.statement.text.ended.before.its.trimmed.length = 발언 텍스트가 앞뒤 공백을 뺀 길이보다 먼저 끝났습니다

journal.cli.transcribe.error.writer.statement.text.is.not.valid.utf8 = 발언 텍스트가 올바른 { $code_utf_8 } 형식이 아닙니다

journal.cli.transcribe.error.writer.text.must.be.a.nonempty.string = 텍스트는 비어 있지 않은 문자열이어야 합니다

journal.cli.transcribe.error.writer.turn.audio.duration.s.must.be.non.negative = { $code_audio_duration_s } 값은 0 이상이어야 합니다

journal.cli.transcribe.error.writer.turn.boundary.suspect.must.be.true.if.present = { $code_turn_boundary_suspect } 필드가 있으면 true여야 합니다

journal.cli.transcribe.error.writer.turn.expected.version.expected.got.version = 버전 불일치: 예상 { $expected }, 실제 { $version }

journal.cli.transcribe.error.writer.turn.field.is.missing = { $field } 필드가 없습니다

journal.cli.transcribe.error.writer.turn.field.must.be.finite = { $field } 필드는 유한한 값이어야 합니다

journal.cli.transcribe.error.writer.turn.invalid = 잘못된 { $code_speaker_turn_evidence }: { $detail }

journal.cli.transcribe.error.writer.turn.range.index.end.s.end.s.exceeds.audio = 범위 { $index }의 { $code_end_s } { $end_s } 값이 { $code_audio_duration_s } { $audio_duration_s } 값을 초과합니다

journal.cli.transcribe.error.writer.turn.range.index.has.unexpected.keys = 범위 { $index }에 예기치 않은 키가 있습니다

journal.cli.transcribe.error.writer.turn.range.index.is.an.exact.duplicate = 범위 { $index } 항목이 다른 범위와 완전히 같습니다

journal.cli.transcribe.error.writer.turn.range.index.is.inverted.start.s.start.s = 범위 { $index }의 시작과 끝이 뒤바뀌었습니다: { $code_start_s } { $start_s } > { $code_end_s } { $end_s }

journal.cli.transcribe.error.writer.turn.range.index.must.be.an.object = 범위 { $index } 항목은 객체여야 합니다

journal.cli.transcribe.error.writer.turn.range.index.start.s.must.be.non.negative = 범위 { $index }의 { $code_start_s } 값은 0 이상이어야 합니다

journal.cli.transcribe.error.writer.turn.ranges.must.be.an.array = 범위는 배열이어야 합니다

journal.cli.transcribe.error.writer.turn.ranges.must.be.sorted.range.index.is.out = 범위는 정렬되어 있어야 합니다: 범위 { $index }의 순서가 잘못되었습니다

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.has.unexpected.keys = 화자 차례 근거에 예기치 않은 키가 있습니다

journal.cli.transcribe.error.writer.turn.speaker.turns.evidence.must.be.an.object = 화자 차례 근거는 객체여야 합니다

journal.cli.transcribe.error.writer.turn.version.must.be.a.string = 버전은 문자열이어야 합니다

journal.cli.transcribe.error.writer.zip.central.extra.at.extra.at.error = 위치 { $extra_at }의 중앙 추가 필드: { $error }

journal.cli.transcribe.error.writer.zip.central.header.at.central.header.start.error = 위치 { $central_header_start }의 중앙 헤더: { $error }

journal.cli.transcribe.error.writer.zip.central.name.at.name.at.error = 위치 { $name_at }의 중앙 이름: { $error }

journal.cli.transcribe.error.writer.zip.central.record.extends.beyond.archive = 중앙 항목이 압축 파일의 끝을 벗어납니다

journal.cli.transcribe.error.writer.zip.central.signature.at.central.header.start = 위치 { $central_header_start }의 중앙 서명

journal.cli.transcribe.error.writer.zip.cp437.scalar = { $code_cp437 } 스칼라 값

journal.cli.transcribe.error.writer.zip.flagged.name.is.not.utf8 = 플래그가 지정된 이름이 { $code_utf_8 } 형식이 아닙니다

journal.cli.transcribe.error.writer.zip.local.header.at.header.start.error = 위치 { $header_start }의 로컬 헤더: { $error }

journal.cli.transcribe.error.writer.zip.local.signature.at.header.start = 위치 { $header_start }의 로컬 서명

journal.cli.transcribe.error.writer.zip.raw.and.exposed.central.populations.disagree = 원시 중앙 항목과 제공된 중앙 항목의 구성이 서로 다릅니다

journal.cli.transcribe.error.writer.zip.raw.central.member.was.lost.from.the.zip = 원시 중앙 항목이 ZIP 색인에서 빠졌습니다

journal.cli.transcribe.error.writer.zip.repeated.exposed.central.coordinate = 제공된 중앙 좌표가 반복됩니다

journal.cli.transcribe.error.writer.zip.unicode.path.extra.crc.mismatch = 유니코드 경로 추가 필드의 crc 불일치

journal.cli.transcribe.error.writer.zip.unicode.path.extra.is.not.utf8 = 유니코드 경로 추가 필드가 { $code_utf_8 } 형식이 아닙니다

journal.cli.transcribe.error.writer.zip.unicode.path.extra.too.small = 유니코드 경로 추가 필드가 너무 작습니다

journal.cli.transcribe.error.writer.zip.unproved = zip 항목 { $index }의 이름을 입증하지 못했습니다: { $detail }

journal.cli.transcribe.error.writer.zip.unreadable = zip 압축 파일을 읽을 수 없습니다: { $detail }

journal.cli.transcribe.error.writer.zip.zip.member.name.collision.name = zip 항목 이름 충돌: { $name }

journal.cli.transcribe.feed.failure = { $path } 파일을 화자 후보 모음에 넣지 못했습니다: { $detail }

journal.cli.transcribe.feed.parse = 전사문을 구문 분석하지 못했습니다: { $detail }

journal.cli.transcribe.feed.pool.lock = 후보 모음 잠금 실패: { $detail }

journal.cli.transcribe.feed.pool.read = 후보 모음 읽기 실패: { $detail }

journal.cli.transcribe.feed.pool.width = 후보 모음의 중심점 너비 불일치

journal.cli.transcribe.feed.pool.write = 후보 모음 쓰기 실패: { $detail }

journal.cli.transcribe.feed.read = 전사문을 읽지 못했습니다: { $detail }

journal.cli.transcribe.feed.unreadable = 완료된 전사문 또는 임베딩을 읽지 못했습니다

journal.cli.transcribe.file.failed = { $file }: 전사 실패 ({ $reason }). 세부 정보: { $output }

journal.cli.transcribe.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $line_break }교체 가능한 { $stt } 엔진과 네이티브 화자 분석으로 오디오 파일을 전사합니다{ $line_break }{ $line_break }위치 인수:{ $line_break }  { $input }            저널 구간 디렉터리에 있는 오디오 파일 경로. 예:{ $line_break }                        { $sample }{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $all_option }{ $gap_17 }저널에서 아직 처리하지 않은 모든 오디오 구간을{ $line_break }                        한꺼번에 전사{ $line_break }{ $indent_2 }{ $redo_option }{ $gap_16 }파일을 다시 처리하고 기존 출력을 덮어쓰기{ $line_break }{ $syntax_continuation_16 }{ $line_break }                        사용할 { $stt } 백엔드 (설정과 리소스에 따른 자동{ $line_break }                        기본값보다 우선){ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }자세한 출력 사용{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }디버그 로깅 사용

journal.cli.transcribe.installation.capability.mismatch = 세대 실행 권한이 현재 설치와 일치하지 않습니다

journal.cli.transcribe.installation.coded = { $code }: { $detail }

journal.cli.transcribe.installation.fd.platform = { $fd }: 지원하지 않는 플랫폼

journal.cli.transcribe.installation.grant.kind = 예기치 않은 세대 권한 종류

journal.cli.transcribe.installation.grant.required = 인증된 세대 권한이 없거나 중복되었습니다

journal.cli.transcribe.installation.helper.parent = { $helper }: 현재 실행 파일에 상위 디렉터리가 없습니다

journal.cli.transcribe.installation.id.encoding = { $unicode } 형식이 아닌 세대 ID

journal.cli.transcribe.installation.lock.kind = 세대 잠금이 일반 파일이 아닙니다

journal.cli.transcribe.installation.metadata.malformed = 형식이 잘못된 세대 메타데이터

journal.cli.transcribe.installation.metadata.partial = 일부만 있는 세대 메타데이터

journal.cli.transcribe.installation.metadata.required = 세대 메타데이터가 없습니다

journal.cli.transcribe.installation.metadata.unverified = 세대 메타데이터에 인증된 실행 권한이 없습니다

journal.cli.transcribe.installation.obsolete = 더 이상 쓰지 않는 { $windows } 세대 설명자 표시

journal.cli.transcribe.installation.platform = { $code }: { $platform }/{ $architecture }

journal.cli.transcribe.installation.provenance = 세대 실행 출처가 이 루트와 일치하지 않습니다

journal.cli.transcribe.installation.stamp = { $code }: { $path }: { $error }

journal.cli.transcribe.installation.token.encoding = { $unicode } 형식이 아닌 세대 토큰

journal.cli.transcribe.owner.running = 내 저널이 실행 중이며 녹음 파일을 직접 전사합니다. 대신 '{ $import }' 명령으로 녹음 파일을 가져오세요.

journal.cli.transcribe.owner.stopped = 내 저널이 실행 중이 아닙니다. '{ $up }' 명령으로 시작한 다음 '{ $import }' 명령으로 녹음 파일을 가져오세요. 전사는 내 저널이 합니다.

journal.cli.transcribe.selection.conflict = { $all_flag } 및 { $input } 인수는 함께 사용할 수 없습니다

journal.cli.transcribe.selection.missing = { $input } 또는 { $all_flag } 인수를 제공하세요

journal.cli.transcribe.sound.all.windows.failed = 모든 시간 범위에서 소리 태그 지정 실패: { $detail }

journal.cli.transcribe.sound.engine.absent = ced 엔진이 설치되어 있지 않습니다

journal.cli.transcribe.sound.failed = 소리 태그 지정 실패: { $error }

journal.cli.transcribe.sound.helper.executable = ced 보조 프로그램 바이너리를 실행할 수 없습니다: { $path }

journal.cli.transcribe.sound.helper.exit.code = ced 보조 프로그램이 종료 코드 { $code } 상태로 종료되었습니다: { $stderr }

journal.cli.transcribe.sound.helper.exit.stopped = ced 보조 프로그램이 완료되기 전에 중지되었습니다: { $stderr }

journal.cli.transcribe.sound.helper.io = ced 보조 프로그램 I/O 실패: { $detail }

journal.cli.transcribe.sound.helper.large = ced 응답이 64 MiB를 초과했습니다

journal.cli.transcribe.sound.helper.missing = ced 보조 프로그램 바이너리가 없습니다: { $path }

journal.cli.transcribe.sound.helper.parent = 현재 실행 파일에 상위 디렉터리가 없습니다

journal.cli.transcribe.sound.helper.response = ced 보조 프로그램의 응답이 올바른 JSON 형식이 아니었습니다: { $detail }

journal.cli.transcribe.sound.helper.spawn = ced 보조 프로그램을 시작하지 못했습니다: { $detail }

journal.cli.transcribe.sound.helper.timeout.seconds = ced 보조 프로그램이 { $seconds }초 안에 종료되지 않았습니다

journal.cli.transcribe.sound.helper.unresolved = ced 보조 프로그램을 확인하지 못했습니다: { $detail }

journal.cli.transcribe.sound.helper.windows = CED에는 Windows 호스트 호출자가 필요합니다

journal.cli.transcribe.sound.package.platform = 지원하지 않는 CED 플랫폼 { $os }/{ $arch }

journal.cli.transcribe.sound.package.windows.runtime = Windows CED 패키지 검증에는 Windows 런타임이 필요합니다

journal.cli.transcribe.sound.prepare = 소리 태그 지정에 쓸 오디오를 준비하지 못했습니다: { $error }

journal.cli.transcribe.sound.probe.helper.exit.code = ced 점검용 보조 프로그램이 종료 코드 { $code } 상태로 종료되었습니다: { $stderr }

journal.cli.transcribe.sound.probe.helper.exit.stopped = ced 점검용 보조 프로그램이 완료되기 전에 중지되었습니다: { $stderr }

journal.cli.transcribe.sound.probe.helper.unexpected = ced 점검용 보조 프로그램이 예기치 않은 응답을 반환했습니다: { $response }

journal.cli.transcribe.sound.probe.unexpected = ced 점검이 예기치 않은 응답을 반환했습니다: { $response }

journal.cli.transcribe.sound.schema = 소리 태그 지정이 예기치 않은 응답 스키마를 반환했습니다

journal.cli.transcribe.sound.unsupported = 소리 태그 지정이 꺼져 있습니다: { $os }/{ $arch } 환경에서는 ced 자산을 지원하지 않습니다

journal.cli.transcribe.sound.window.count = 소리 태그 지정이 예기치 않은 개수의 시간 범위를 반환했습니다

journal.cli.transcribe.sound.window.ok = 소리 태그 지정이 반환한 시간 범위에 { $field } 필드가 없습니다

journal.cli.transcribe.sound.windows.launch = CED 보조 프로그램 실행 실패: { $error }

journal.cli.transcribe.sound.windows.library = CED 요청 라이브러리가 서명된 패키지와 일치하지 않습니다

journal.cli.transcribe.sound.windows.package.bin = 실행 중인 실행 파일이 패키지 bin 디렉터리에 없습니다

journal.cli.transcribe.sound.windows.package.member = 서명된 CED 앱 페이로드가 { $member } 파일을 거부합니다: { $error }

journal.cli.transcribe.sound.windows.package.parent = 실행 중인 실행 파일에 상위 디렉터리가 없습니다

journal.cli.transcribe.sound.windows.package.root = 패키지 bin 디렉터리에 패키지 루트가 없습니다

journal.cli.transcribe.sound.windows.probe = CED 보조 프로그램이 잘못된 점검 응답을 반환했습니다

journal.cli.transcribe.sound.windows.root = { $variable } 값이 설정되지 않았습니다

journal.cli.transcribe.sound.windows.signed = Windows CED에는 서명된 패키지 보조 프로그램과 그 프로그램에 선언된 명령이 필요합니다

journal.cli.transcribe.stage.confidential.cap = 오디오 길이는 { $seconds }초이며 { $bytes }바이트를 보내게 됩니다. 기밀 컴퓨팅 STT는 최대 { $limit }바이트까지 받습니다

journal.cli.transcribe.stage.confidential.verification.clear = { $path } 파일의 기밀 컴퓨팅 전사 검증 결과를 지우지 못했습니다: { $error }

journal.cli.transcribe.stage.confidential.verification.record = { $path } 파일의 기밀 컴퓨팅 전사 검증 결과를 저장하지 못했습니다: { $error }

journal.cli.transcribe.stage.embedded.missing.draft = 인식 처리에 초안 디스크 대기열이 없습니다

journal.cli.transcribe.stage.embedded.range.missing = 합쳐진 차례의 범위가 없습니다

journal.cli.transcribe.stage.embedded.scratch = 내장 전사용 임시 파일을 만들지 못했습니다: { $error }

journal.cli.transcribe.stage.output.parent = 전사문 경로에 상위 디렉터리가 없습니다

journal.cli.transcribe.stage.owner.deleted.unrecorded = 내 목소리만 남기는 전사의 원본을 삭제했지만 삭제 이벤트가 저장되지 않았습니다

journal.cli.transcribe.stage.owner.helper.outdated = 화자 분석 보조 프로그램이 겹침 범위 또는 화자 차례를 지원하기 전의 버전입니다

journal.cli.transcribe.stage.owner.not.deleted = 내 목소리만 남기는 전사의 원본을 지금 삭제하지 않았습니다: { $outcome }

journal.cli.transcribe.stage.owner.save.or.disable = 화자 페이지에서 목소리를 저장하거나 { $setting } 설정을 끄세요

journal.cli.transcribe.stage.owner.save.to.finish = 내 목소리만 남기는 이 녹음 파일의 처리를 마치려면 화자 페이지에서 목소리를 저장하세요

journal.cli.transcribe.summary = { $processed }개 처리됨, { $skipped }개 건너뜀(이미 전사됨)

journal.cli.transcribe.summary.deferred = { $processed }개 처리됨, { $skipped }개 건너뜀(이미 전사됨), { $deferred }개 나중으로 미룸(제공업체가 준비되지 않아 다시 시도 예정)

journal.cli.transcribe.summary.deferred.failed = { $processed }개 처리됨, { $skipped }개 건너뜀(이미 전사됨), { $deferred }개 나중으로 미룸(제공업체가 준비되지 않아 다시 시도 예정), { $failed }개 실패

journal.cli.transcribe.summary.failed = { $processed }개 처리됨, { $skipped }개 건너뜀(이미 전사됨), { $failed }개 실패

journal.cli.transcribe.usage.error = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $syntax_continuation_3 }{ $line_break }{ $command }: 오류: { $message }

journal.cli.journal.help.overview.v3 = { $invocation } - 이 컴퓨터에 있는 저널{ $line_break }{ $line_break }usage: { $syntax }{ $line_break }{ $line_break }자주 쓰는 명령:{ $line_break }{ $common }{ $line_break }{ $line_break }로컬 및 유지 관리 명령:{ $line_break }{ $local }{ $line_break }{ $line_break }서비스 및 파이프라인 명령:{ $line_break }{ $processes }{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_4 }이 도움말 표시{ $line_break }{ $indent_2 }{ $version_option }{ $gap_1 }버전 표시{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_1 }자세한 출력 활성화

journal.cli.journal.archive.import.hidden.choices = 내보낸 저널에서 직접 숨긴 장소나 이름은 여기에서도 숨겨집니다.

journal.cli.journal.archive.import.hidden.partial = 저널 내보내기 파일에 있는 장소나 이름 중 일부가 이제 여기에서 숨겨져 있습니다.

journal.cli.journal.archive.space.short = 이 사본은 선택한 디스크에 다 들어가지 않을 수 있습니다. 내보내기는 그대로 실행됩니다.

journal.cli.journal.archive.space.floor = 이 사본을 만들면 내 저널에 남는 공간이 너무 적을 수 있습니다. 내보내기는 그대로 실행됩니다.

journal.cli.transcribe.parakeet.not.installed = Parakeet 음성 인식 파일이 이 컴퓨터에 없습니다. { $command } 명령으로 다운로드한 다음 이 작업을 다시 실행하세요.
