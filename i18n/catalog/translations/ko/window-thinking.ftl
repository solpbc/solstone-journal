journal.setup.installer.cleanup.failed = 설치 프로그램 진입 심사 정리 실패: { $error }

journal.setup.installer.control.timed.out = 설치 프로그램 제어 시간 초과

journal.setup.installer.control.unavailable = 설치 프로그램 제어를 사용할 수 없음

journal.setup.installer.directory.unavailable = 설치 프로그램 디렉터리를 사용할 수 없음

journal.setup.installer.exited = 진입 심사 전에 설치 프로그램이 종료됨({ $code })

journal.setup.installer.identity.unavailable = 설치 프로그램 식별 정보를 사용할 수 없음

journal.setup.installer.job.authority = 설치 프로그램 Job 권한 주체를 사용할 수 없음

journal.setup.installer.job.cleanup = 설치 프로그램 Job 정리 실패: { $error }

journal.setup.installer.lease.busy = 설치 잠금이 사용 중입니다

journal.setup.installer.process.identity.invalid = 설치 프로그램 프로세스 식별 정보가 잘못됨

journal.setup.installer.process.identity.unavailable = 설치 프로그램 프로세스 식별 정보를 사용할 수 없음

journal.setup.installer.process.observation.unavailable = 설치 프로그램 프로세스 관찰값을 사용할 수 없음

journal.setup.installer.registry.unavailable = 실행 중인 설치 프로그램 목록을 사용할 수 없음

journal.setup.installer.still.running = 설치 프로그램이 아직 실행 중입니다

journal.setup.installer.stopped = 설치 프로그램이 중지되었습니다

journal.setup.installer.timed.out = 설치 프로그램 진입 심사 시간 초과

journal.setup.installer.tree.not.reaped = 프로세스 트리가 정리되지 않음: { $reason }; survivors={ $survivors }

journal.setup.service.failed = 서비스 시작 실패(종료 코드 { $status })

journal.setup.step.exit = { $step } 단계 종료, 종료 코드: { $status }

journal.setup.step.failed = 단계 실패

journal.setup.step.timeout = { $step } 단계가 { $seconds }초 뒤에 시간 초과되었습니다

journal.setup.step.warning = 단계 경고

journal.setup.welcome.body = { $platform_name } 앱은 앱에 공유한 것을 받으며, 그 모두가 내 저널에 들어갑니다.

journal.setup.welcome.speech.waits = { $language } 음성을 텍스트로 변환하는 기능은 아직 준비되지 않았으므로, 모든 녹음 파일은 내 저널에서 대기합니다. 이 기능이 내 저널에서 준비되면 녹음 파일은 자동으로 전사됩니다.

journal.setup.welcome.title = { $platform_name }에 오신 것을 환영합니다.

journal.window.describe.notification.blocked.chatgpt.not.eligible = 이 ChatGPT 계정은 생각에 사용할 수 없습니다. 생각 페이지에서 다른 제공업체를 선택하세요

journal.window.describe.notification.blocked.chatgpt.sign.in.required = ChatGPT에서 로그아웃되었습니다. 생각 페이지에서 다시 로그인하세요

journal.window.describe.notification.blocked.confidential.access.ended = 이 저널에서는 기밀 컴퓨팅이 활성 상태가 아닙니다. 이유를 보려면 생각 페이지를 여세요

journal.window.describe.notification.blocked.provider.key.invalid = AI 제공업체가 키를 거부했습니다. 생각 페이지에서 확인하세요

journal.window.describe.notification.blocked.provider.key.missing = AI 제공업체에 키가 필요합니다. 생각 페이지에서 추가하세요

journal.window.describe.notification.blocked.title = 화면 설명이 일시 중지되었습니다

journal.window.location.day.area.unnamed = 근처에 이름 있는 도시나 마을이 없는 곳({ $area })

journal.window.location.day.checkin = { $location } 체크인, 게시 시각: { $time }.

journal.window.location.day.empty = 위치는 보관되었지만, 이름을 붙일 수 있는 위치 지점이 없었습니다.

journal.window.location.day.heading = { $date }의 위치

journal.window.location.day.instant = { $time }

journal.window.location.day.moment = { $date } { $clock }

journal.window.location.day.nearby.list = { $leading } 및 { $last } 근처

journal.window.location.day.place.context = { $specific }, { $broader }

journal.window.location.day.place.inside = { $inside } 안의 { $place }

journal.window.location.day.place.named = { $owner_name }(직접 이름을 붙인 장소), { $location }

journal.window.location.day.readings.area = { $quantity ->
   *[other] { $area } 위치 지점, { $when }: { $device }에서 { $count }개.
}

journal.window.location.day.readings.area.approximate = { $quantity ->
   *[other] { $area } 대략적인 위치, { $when }: { $device }에서 { $count }개.
}

journal.window.location.day.readings.unlocated = { $quantity ->
   *[other] 위치 지점, { $when }: { $device }에서 { $count }개.
}

journal.window.location.day.readings.unlocated.approximate = { $quantity ->
   *[other] 대략적인 위치, { $when }: { $device }에서 { $count }개.
}

journal.window.location.day.stay = 내 저널이 { $device }의 위치 지점 { $count }개로 추정한 머문 곳, { $location }: 첫 지점 { $first }, 마지막 지점 { $last }.

journal.window.location.day.visit = { $device }에서 보고한 방문, { $location }: { $arrival }, { $departure }.

journal.window.mcp.owner.diagnostic.activity.path = 활동 로그를 읽지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.facet.id = { $name } 패싯에 고정 ID가 없습니다. { $command_solstone_journal_backfill_facet_ids } 명령을 실행하세요

journal.window.mcp.owner.diagnostic.facet.read = { $name } 패싯을 읽지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.facet.unknown = 알 수 없는 패싯: { $name }

journal.window.mcp.owner.diagnostic.facets.list = 선언된 패싯 목록을 가져오지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.label.ascii.control = { $literal_ascii } 제어 바이트는 허용되지 않습니다

journal.window.mcp.owner.diagnostic.label.boundary = 레이블은 영문자나 숫자로 시작하고 끝나야 합니다

journal.window.mcp.owner.diagnostic.label.disallowed.byte = { $literal_ascii } 문자, 숫자, 공백, '.', '_', '-'만 사용할 수 있습니다

journal.window.mcp.owner.diagnostic.label.empty = 레이블은 비워 둘 수 없습니다

journal.window.mcp.owner.diagnostic.label.too.long = 레이블은 64바이트 이하여야 합니다

journal.window.mcp.owner.diagnostic.oauth.binding.mismatch = { $literal_oauth } 요청이 바인딩된 트랜잭션과 일치하지 않습니다

journal.window.mcp.owner.diagnostic.oauth.client.not.found = { $literal_oauth } 클라이언트를 찾지 못했습니다

journal.window.mcp.owner.diagnostic.oauth.code.expired = { $literal_oauth } 승인 코드가 만료되었습니다

journal.window.mcp.owner.diagnostic.oauth.directory = { $literal_mcp } { $literal_oauth } 디렉터리를 준비하지 못했습니다

journal.window.mcp.owner.diagnostic.oauth.entry.too.large = { $literal_oauth } 저장소 항목이 크기 제한을 초과합니다

journal.window.mcp.owner.diagnostic.oauth.invalid.grant = { $literal_oauth } 권한 부여가 잘못되었습니다

journal.window.mcp.owner.diagnostic.oauth.invalid.token = { $literal_oauth } 토큰이 잘못되었습니다

journal.window.mcp.owner.diagnostic.oauth.lock = { $literal_mcp } { $literal_oauth } 저장소를 잠그지 못했습니다

journal.window.mcp.owner.diagnostic.oauth.malformed = { $literal_mcp } { $literal_oauth } 저장소의 형식이 잘못되었습니다

journal.window.mcp.owner.diagnostic.oauth.no.active.pairing = 활성 페어링 코드가 없습니다

journal.window.mcp.owner.diagnostic.oauth.pairing.locked = 페어링 코드가 잠겨 있습니다

journal.window.mcp.owner.diagnostic.oauth.pairing.mismatch = 페어링 코드가 잘못되었습니다

journal.window.mcp.owner.diagnostic.oauth.permission = 선택한 권한을 저장하지 못했습니다

journal.window.mcp.owner.diagnostic.oauth.quota = { $literal_oauth } 저장소 할당량에 도달했습니다

journal.window.mcp.owner.diagnostic.oauth.randomness = 완전한 { $literal_oauth } 난수를 얻지 못했습니다

journal.window.mcp.owner.diagnostic.oauth.read = { $literal_mcp } { $literal_oauth } 저장소를 읽지 못했습니다

journal.window.mcp.owner.diagnostic.oauth.refresh.reused = { $literal_oauth } 새로 고침 토큰이 재사용되었습니다

journal.window.mcp.owner.diagnostic.oauth.state.too.large = { $literal_oauth } 저장소가 크기 제한을 초과합니다

journal.window.mcp.owner.diagnostic.oauth.transaction.exhausted = { $literal_oauth } 승인 트랜잭션이 소진되었습니다

journal.window.mcp.owner.diagnostic.oauth.transaction.expired = { $literal_oauth } 승인 트랜잭션이 만료되었습니다

journal.window.mcp.owner.diagnostic.oauth.transaction.not.found = { $literal_oauth } 승인 트랜잭션을 찾지 못했습니다

journal.window.mcp.owner.diagnostic.oauth.unsupported.schema = { $literal_mcp } { $literal_oauth } 저장소의 스키마는 지원되지 않습니다

journal.window.mcp.owner.diagnostic.oauth.write = { $literal_mcp } { $literal_oauth } 저장소에 쓰지 못했습니다

journal.window.mcp.owner.diagnostic.permission.agent.state.fault = 에이전트 상태의 일시 중지 여부를 확인하지 못했습니다

journal.window.mcp.owner.diagnostic.permission.connection.not.found = 연결을 찾지 못했습니다: { $key }

journal.window.mcp.owner.diagnostic.permission.directory = 권한 디렉터리를 준비하지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.permission.invalid.connection.key = 잘못된 연결 키 형식: { $key }

journal.window.mcp.owner.diagnostic.permission.lock = 권한 저장소를 잠그지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.permission.malformed = { $path } 경로의 권한 형식이 잘못되었습니다: { $reason }

journal.window.mcp.owner.diagnostic.permission.read = { $path } 경로의 권한을 읽지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.permission.unsupported.schema = 지원되지 않는 스키마 버전 { $schema }, 경로: { $path }

journal.window.mcp.owner.diagnostic.permission.write = 권한을 쓰지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.token.directory = { $literal_mcp } 토큰 디렉터리를 준비하지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.token.duplicate.label = { $label } 레이블의 베어러 토큰이 이미 있습니다

journal.window.mcp.owner.diagnostic.token.invalid.label = 잘못된 토큰 레이블: { $error }

journal.window.mcp.owner.diagnostic.token.invalid.token = 베어러 토큰이 잘못되었습니다

journal.window.mcp.owner.diagnostic.token.lock = { $literal_mcp } 토큰 저장소를 잠그지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.token.malformed = { $literal_mcp } 토큰 저장소의 형식이 잘못되었습니다: { $path }

journal.window.mcp.owner.diagnostic.token.not.found = { $label } 레이블의 베어러 토큰이 없습니다

journal.window.mcp.owner.diagnostic.token.randomness = 완전한 베어러 토큰 난수를 얻지 못했습니다

journal.window.mcp.owner.diagnostic.token.read = { $path } 경로를 읽지 못했습니다: { $error }

journal.window.mcp.owner.diagnostic.token.unsupported.schema = { $literal_mcp } 토큰 저장소의 스키마 { $schema } 버전은 지원되지 않습니다: { $path }

journal.window.mcp.owner.diagnostic.token.write = { $literal_mcp } 토큰 저장소에 쓰지 못했습니다: { $error }

journal.window.more.agents.count = { $quantity ->
   *[other] { $count }개 연결됨
}

journal.window.more.coverage.start = { $date }부터 있음

journal.window.more.dock.pins = 하단 막대에는 가장 먼저 고정한 화면 2개가 표시됩니다.

journal.window.more.entities.count = { $quantity ->
   *[other] { $count }개 보관 중
}

journal.window.more.field.label.filter.views = 화면 필터

journal.window.more.field.placeholder.type.to.filter.views = 필터링할 화면 이름 입력

journal.window.more.group.runs = 작동 방식

journal.window.more.group.shape = 직접 다듬는 것

journal.window.more.imports.count = { $quantity ->
   *[other] 가져오기 { $count }건
}

journal.window.more.items.count = { $quantity ->
   *[other] 항목 { $count }개
}

journal.window.more.page.heading.more = 더 보기

journal.window.more.pin.status.action.pin = { $view ->
    [agents] 사이드 레일에 에이전트 고정
    [activities] 사이드 레일에 활동 고정
    [backup] 사이드 레일에 백업 고정
    [body] 사이드 레일에 신체 고정
    [curation] 사이드 레일에 제안 고정
    [entities] 사이드 레일에 개체 고정
    [health] 사이드 레일에 상태 고정
    [home] 사이드 레일에 오늘 고정
    [import] 사이드 레일에 가져오기 고정
    [map] 사이드 레일에 지도 고정
    [more] 사이드 레일에 더 보기 고정
    [network] 사이드 레일에 네트워크 고정
    [search] 사이드 레일에 검색 고정
    [settings] 사이드 레일에 설정 고정
    [sources] 사이드 레일에 소스 고정
    [speakers] 사이드 레일에 화자 고정
    [stats] 사이드 레일에 통계 고정
    [support] 사이드 레일에 지원 고정
    [thinking] 사이드 레일에 생각 고정
    [transcripts] 사이드 레일에 전사문 고정
    [year] 사이드 레일에 연도 고정
   *[other] 사이드 레일에 { $view_name } 고정
}

journal.window.more.pin.status.action.unpin = { $view ->
    [agents] 사이드 레일에서 에이전트 고정 해제
    [activities] 사이드 레일에서 활동 고정 해제
    [backup] 사이드 레일에서 백업 고정 해제
    [body] 사이드 레일에서 신체 고정 해제
    [curation] 사이드 레일에서 제안 고정 해제
    [entities] 사이드 레일에서 개체 고정 해제
    [health] 사이드 레일에서 상태 고정 해제
    [home] 사이드 레일에서 오늘 고정 해제
    [import] 사이드 레일에서 가져오기 고정 해제
    [map] 사이드 레일에서 지도 고정 해제
    [more] 사이드 레일에서 더 보기 고정 해제
    [network] 사이드 레일에서 네트워크 고정 해제
    [search] 사이드 레일에서 검색 고정 해제
    [settings] 사이드 레일에서 설정 고정 해제
    [sources] 사이드 레일에서 소스 고정 해제
    [speakers] 사이드 레일에서 화자 고정 해제
    [stats] 사이드 레일에서 통계 고정 해제
    [support] 사이드 레일에서 지원 고정 해제
    [thinking] 사이드 레일에서 생각 고정 해제
    [transcripts] 사이드 레일에서 전사문 고정 해제
    [year] 사이드 레일에서 연도 고정 해제
   *[other] 사이드 레일에서 { $view_name } 고정 해제
}

journal.window.more.review.count = { $quantity ->
   *[other] 검토할 항목 { $count }개
}

journal.window.more.suggestions.pending = 검토할 항목{ $slot1 }{ $count }개

journal.window.more.text.no.devices.yet = 아직 기기 없음

journal.window.more.text.none.yet = 아직 없음

journal.window.more.text.not.set.up.yet = 아직 설정되지 않음

journal.window.more.text.nothing.to.review = 검토할 항목 없음

journal.window.more.text.nothing.yet = 아직 아무것도 없음

journal.window.more.tiles.state.counts = { $quantity ->
   *[other] 타일 { $count }개
}

journal.window.more.tiles.state.empty = 아직 없음

journal.window.more.tiles.state.suggested = { $quantity ->
   *[other] { $count }개 대기 중
}

journal.window.more.tiles.state.updates = { $quantity ->
   *[other] 업데이트 { $count }개
}

journal.window.more.tooltip.always.in.the.side.rail = 사이드 레일에 항상 표시

journal.window.more.unfinished.heading = 중단한 곳부터 이어서 하기

journal.window.more.unfinished.position = { $of }개 중 { $at }번째

journal.window.more.visible.text.couldn.t.save.that.try.again = 저장하지 못했습니다. 다시 시도하세요.

journal.window.more.visible.text.every.view.your.journal.has.what = 내 저널의 모든 화면: 각 화면에 표시되는 내용과 그 내용의 출처입니다.

journal.window.more.visible.text.no.views.match.that = 일치하는 화면이 없습니다.

journal.window.more.window.explanation.fix.and.tidy.what.it.keeps = 내 저널이 보관하는 것을 바로잡고 정리하기

journal.window.more.window.explanation.set.it.up.and.keep.it = 설정하고 계속 실행되게 하기

journal.window.more.window.explanation.what.your.journal.keeps = 내 저널이 보관하는 것

journal.window.more.window.explanation.your.days.as.your.journal.holds = 내 저널이 담고 있는 하루하루

journal.window.speakers.accessible.name.apply.assignment = 지정 적용

journal.window.speakers.accessible.name.apply.correction = 수정 적용

journal.window.speakers.accessible.name.assign.speaker = 화자 지정

journal.window.speakers.accessible.name.correct.attribution = 화자 지정 수정

journal.window.speakers.accessible.name.dismiss = 닫기

journal.window.speakers.accessible.name.find.a.voice.by.name = 이름으로 목소리 찾기

journal.window.speakers.accessible.name.segments = 구간

journal.window.speakers.accessible.name.sort.voices = 목소리 정렬

journal.window.speakers.attribution.attribution.response.a.required.field.is.missing = 필수 입력란이 비어 있습니다.

journal.window.speakers.attribution.attribution.response.detail.attribution.is.not.medium.confidence = 화자 지정의 신뢰도가 중간이 아닙니다

journal.window.speakers.attribution.attribution.response.detail.choose.two.different.speakers = 서로 다른 화자 두 명을 선택하세요.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.hidden = '{ $speaker }' 개체가 숨겨져 있습니다

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.is.not.a.person = '{ $speaker }' 개체가 사람이 아닙니다. 숨겨지지 않은 기존 사람을 선택하세요.

journal.window.speakers.attribution.attribution.response.detail.entity.speaker.not.found = '{ $speaker }' 개체를 찾을 수 없습니다

journal.window.speakers.attribution.attribution.response.detail.invalid.day.format = 잘못된 날짜 형식

journal.window.speakers.attribution.attribution.response.detail.invalid.segment.key.or.stream = 잘못된 구간 키 또는 스트림

journal.window.speakers.attribution.attribution.response.detail.invalid.stream = 잘못된 스트림

journal.window.speakers.attribution.attribution.response.detail.invalid.stream.layout = 잘못된 스트림 레이아웃

journal.window.speakers.attribution.attribution.response.detail.missing.required.fields = 필수 입력란이 비어 있습니다

journal.window.speakers.attribution.attribution.response.detail.no.data.provided = 제공된 데이터가 없습니다

journal.window.speakers.attribution.attribution.response.detail.no.speaker.labels.found = 화자 이름표를 찾을 수 없습니다

journal.window.speakers.attribution.attribution.response.detail.pick.a.different.sentence.with.an = 임베딩이 있는 다른 문장을 선택하세요.

journal.window.speakers.attribution.attribution.response.detail.pick.a.sentence.without.a.speaker = 화자가 없는 문장을 선택하세요.

journal.window.speakers.attribution.attribution.response.detail.regex.input.was.not.a.string = 정규식 입력이 문자열이 아니었습니다

journal.window.speakers.attribution.attribution.response.detail.request.body.must.be.a.json = 요청 본문은 JSON 객체여야 합니다

journal.window.speakers.attribution.attribution.response.detail.sentence.embedding.not.found = 문장 임베딩을 찾을 수 없습니다

journal.window.speakers.attribution.attribution.response.detail.sentence.has.no.speaker.assignment.yet = 문장에 아직 지정된 화자가 없습니다

journal.window.speakers.attribution.attribution.response.detail.sentence.not.found.in.labels = 이름표에서 문장을 찾을 수 없습니다

journal.window.speakers.attribution.attribution.response.detail.source.was.not.a.string = 소스가 문자열이 아니었습니다

journal.window.speakers.attribution.attribution.response.detail.unknown.owner.contamination.reason.reason = 알 수 없는 소유자 목소리 섞임 사유:{ $slot1 }{ $reason }

journal.window.speakers.attribution.attribution.response.detail.use.a.valid.day.stream.and = 올바른 날짜, 스트림, 구간을 사용한 다음 문장을 선택하세요.

journal.window.speakers.attribution.attribution.response.detail.use.one.file.name.without.a = 경로 없이 파일 이름 하나만 사용하세요

journal.window.speakers.attribution.attribution.response.one.of.those.values.couldn.t = 그 값 중 하나를 사용하지 못했습니다.

journal.window.speakers.attribution.attribution.response.source.name.is.invalid = 소스 이름이 잘못되었습니다.

journal.window.speakers.attribution.attribution.response.that.change.couldn.t.be.applied = 문장이 적절한 상태가 아니어서 그 변경을 적용하지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.day.couldn.t.be.used = 그 날짜를 사용하지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.json.request.couldn.t.be = 그 JSON 요청을 읽지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.request.didn.t.finish = 그 요청이 끝나지 않았습니다.

journal.window.speakers.attribution.attribution.response.that.request.had.no.data.in = 그 요청에 데이터가 없었습니다.

journal.window.speakers.attribution.attribution.response.that.segment.or.stream.couldn.t = 그 구간이나 스트림을 사용하지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.sentence.couldn.t.be.found = 그 문장을 찾지 못했습니다. 페이지를 새로 고쳐 보세요.

journal.window.speakers.attribution.attribution.response.that.speaker.command.can.t.run = 소유자 목소리를 설정해야 그 화자 명령을 실행할 수 있습니다.

journal.window.speakers.attribution.attribution.response.that.speaker.command.couldn.t.run = 설정된 소유자 신원을 확인해야 하므로 그 화자 명령을 실행하지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.speaker.command.didn.t.finish = 그 화자 명령이 끝나지 않았습니다.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.found = 그 화자를 찾지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used = 숨겨진 화자이므로 사용하지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.speaker.couldn.t.be.used.variant2 = 그 화자는 사람이 아니므로 사용하지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.speaker.review.couldn.t.be = 그 화자 검토 내용을 불러오지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved = 그 목소리는 내 목소리와 너무 비슷해서 저장하지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.saved.variant2 = 소유자 목소리 기준을 확인해야 하므로 그 목소리를 저장하지 못했습니다.

journal.window.speakers.attribution.attribution.response.that.voice.couldn.t.be.updated = 그 목소리가 사용 중이어서 지금은 업데이트하지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.speakers.attribution.attribution.response.those.speaker.attributions.couldn.t.be = 그 화자 지정이 사용 중이어서 지금은 업데이트하지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.speakers.button.label.all = 전체

journal.window.speakers.button.label.confirm = 확인 ✓

journal.window.speakers.button.label.corrections = 수정한 항목

journal.window.speakers.button.label.load.more.segments = 구간 더 불러오기

journal.window.speakers.button.label.look.for.new.voices = 이름 없는 목소리 찾기

journal.window.speakers.button.label.needs.review = 검토 필요

journal.window.speakers.button.label.show.sentences.and.details = 문장과 세부 정보 보기

journal.window.speakers.cli.owner.candidate.guidance = 내 목소리가 맞으면 이 후보를 확인하세요.

journal.window.speakers.cli.suggest.candidate.pair = 화자 후보 쌍: 유사도 { $similarity }(음성 구간 { $source_intervals }개와 { $target_intervals }개)

journal.window.speakers.cli.suggest.empty = 화자 다듬기 제안이 없습니다.

journal.window.speakers.cli.suggest.import.linkable = { $meetings_quantity ->
   *[other] 연결할 준비가 됨: { $name }({ $entity_id }), 회의 { $meetings }건에서 언급됨
        날짜: { $days }
}

journal.window.speakers.cli.suggest.low.confidence = 낮은 신뢰도 검토: { $day }/{ $segment_key } — 이름표 { $total }개 중 { $medium }개가 중간이거나 확인되지 않음

journal.window.speakers.confidence.accessible = { $confidence ->
    [high] 높은 신뢰도
   *[medium] 중간 신뢰도
}

journal.window.speakers.confidence.label = { $confidence ->
    [high] 높음
   *[medium] 중간
}

journal.window.speakers.copy.action.not.now = 지금 안 함

journal.window.speakers.copy.action.retry = 다시 시도

journal.window.speakers.copy.action.set.aside = 따로 두기

journal.window.speakers.copy.action.who.is.this = 누구입니까?

journal.window.speakers.copy.anchor = 내 저널에 있음

journal.window.speakers.copy.anchor.has.voice = 내 저널에 있음 · 이 사람의 목소리도 이미 있음

journal.window.speakers.copy.check.name.error = 이 이름을 확인하지 못했습니다. 다시 시도하세요.

journal.window.speakers.copy.correct.scope = 이 줄을 수정했습니다.

journal.window.speakers.copy.discovery.error = 지금은 이름 없는 목소리를 찾아보지 못했습니다.

journal.window.speakers.copy.exit.not.person = 사람이 아님

journal.window.speakers.copy.exit.off.list = 이 목소리를 목록에서 빼기

journal.window.speakers.copy.filter.by.prefix = 필터 기준:

journal.window.speakers.copy.filter.no.segments.today = 이날 이 화자의 구간이 없습니다

journal.window.speakers.copy.grid.activity.one = 개 구간, 검토할 것 없음

journal.window.speakers.copy.grid.activity.other = 개 구간, 검토할 것 없음

journal.window.speakers.copy.grid.body = 아직 이름을 붙이거나 살펴봐야 할 줄이 있는 날

journal.window.speakers.copy.grid.title = 검토할 구간

journal.window.speakers.copy.grid.unit.none = 조용한 날

journal.window.speakers.copy.grid.unit.one = 개 구간 검토 필요

journal.window.speakers.copy.grid.unit.other = 개 구간 검토 필요

journal.window.speakers.copy.keep.separate.confirm = 예, 새로운 사람입니다

journal.window.speakers.copy.load.error = 이 목소리를 불러오지 못했습니다. 다시 시도하세요.

journal.window.speakers.copy.near.match.band = 이미 내 저널에 있는 사람입니까?

journal.window.speakers.copy.not.person.off.list.done = 사람이 아닌 것으로 처리했습니다. 이 목소리를 목록에서 뺐으며, 훨씬 더 많이 나오면 목록에 다시 나타납니다.

journal.window.speakers.copy.off.list.done = 이 목소리를 목록에서 뺐습니다. 훨씬 더 많이 나오면 목록에 다시 나타납니다.

journal.window.speakers.copy.overview.card.last.heard.prefix = 내 저널에 마지막으로 나온 때

journal.window.speakers.copy.overview.card.samples.label = 샘플

journal.window.speakers.copy.overview.card.segments.label = 구간

journal.window.speakers.copy.overview.card.streams.prefix = 스트림

journal.window.speakers.copy.overview.cohesion.labels.item1 = 학습 중

journal.window.speakers.copy.overview.cohesion.labels.item2 = 초기

journal.window.speakers.copy.overview.cohesion.labels.item3 = 나아지는 중

journal.window.speakers.copy.overview.cohesion.labels.item4 = 좋음

journal.window.speakers.copy.overview.cohesion.labels.item5 = 강함

journal.window.speakers.copy.overview.cohesion.labels.item6 = 안정됨

journal.window.speakers.copy.overview.cohesion.unmeasured = 아직 측정되지 않음

journal.window.speakers.copy.overview.known.voices.empty = 아직 다른 사람의 목소리를 익히지 않았습니다. 같은 목소리가 몇 개의 구간에 나오면 그 사람이 여기에 표시됩니다. 어느 구간에서든 목소리에 직접 태그를 붙일 수도 있습니다.

journal.window.speakers.copy.overview.known.voices.header = 아는 목소리

journal.window.speakers.copy.overview.known.voices.quality.hint = 점은 저장된 샘플이 서로 얼마나 비슷하게 들리는지 나타냅니다.

journal.window.speakers.copy.overview.known.voices.sorts.item1 = 최근순

journal.window.speakers.copy.overview.known.voices.sorts.item2 = 샘플 많은 순

journal.window.speakers.copy.overview.known.voices.sorts.item3 = 가나다순

journal.window.speakers.copy.overview.new.voices.header = 이름 없는 목소리

journal.window.speakers.copy.overview.owner.build.from.tags.label = 내 목소리 저장

journal.window.speakers.copy.overview.owner.built.prefix = 만든 날짜

journal.window.speakers.copy.overview.owner.built.unknown = 알 수 없음

journal.window.speakers.copy.overview.owner.cohesion.label = 일관성

journal.window.speakers.copy.overview.owner.help.label = 내 목소리 알려 주기

journal.window.speakers.copy.overview.owner.progress.unknown = 학습 진행 상황을 알 수 없음

journal.window.speakers.copy.overview.owner.refreshed.prefix = 새로 고친 날짜

journal.window.speakers.copy.overview.owner.samples.cap.suffix = (샘플 한도)

journal.window.speakers.copy.overview.owner.samples.label = 목소리 샘플

journal.window.speakers.copy.overview.owner.status.error = 목소리 상태를 불러오지 못했습니다

journal.window.speakers.copy.overview.owner.streams.label = 이 목소리가 나오는 곳

journal.window.speakers.copy.overview.owner.streams.unknown = 아직 파악되지 않음

journal.window.speakers.copy.overview.quality.error.heading = 목소리 품질을 불러오지 못했습니다

journal.window.speakers.copy.overview.quality.header = 목소리 품질

journal.window.speakers.copy.overview.quality.high.label = 이름 있음

journal.window.speakers.copy.overview.quality.medium.label = 제안된 이름, 확인 필요

journal.window.speakers.copy.overview.quality.prebootstrap = 내 목소리를 아직 익히는 중입니다

journal.window.speakers.copy.overview.quality.unlabeled.label = 아직 이름 없음

journal.window.speakers.copy.overview.quality.unreadable.warning = 일부 로컬 화자 파일을 읽지 못했습니다

journal.window.speakers.copy.overview.today.link.label = 오늘의 검토 →

journal.window.speakers.copy.overview.your.voice.confirmed = 확인됨

journal.window.speakers.copy.overview.your.voice.header = 내 목소리

journal.window.speakers.copy.overview.your.voice.learning = 아직 확인되지 않음

journal.window.speakers.copy.owner.build.failed = 내 목소리를 저장하지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.speakers.copy.owner.candidate.effect = 본인이 맞으면 지난 대화에서 내가 말한 줄이 "나"로 표시됩니다. 오늘과 지난 7일의 활동은 사람과 이야기를 그에 맞게 다시 쓰고, 더 오래된 활동은 쓰인 그대로 남습니다.

journal.window.speakers.copy.owner.candidate.title = 본인 목소리입니까?

journal.window.speakers.copy.owner.choose.heading = 저장된 목소리에 이상이 있습니까?

journal.window.speakers.copy.owner.confirm.label = 예, 본인입니다

journal.window.speakers.copy.owner.confirmed.summary = 내 저널은 저장된 목소리를 사용해 지난 대화와 새 대화에서 내가 말한 줄에 이름표를 붙입니다.

journal.window.speakers.copy.owner.identity.needed = 어떤 목소리가 본인의 것인지 내 저널이 알 수 있도록 설정에 이름을 추가하세요.

journal.window.speakers.copy.owner.identity.needed.label = 내 이름 추가

journal.window.speakers.copy.owner.not.ready.needs.more = 내 저널은 매일 내 목소리를 찾아보고, 찾으면 본인인지 묻습니다. 지금 알려 줄 수도 있습니다.

journal.window.speakers.copy.owner.not.ready.short.or.mixed = 지금까지 내 발언은 대부분 짧거나 다른 목소리와 섞여 있어, 목소리를 알려 주는 것이 가장 도움이 됩니다.

journal.window.speakers.copy.owner.redo.body = 내가 말한 긴 발언을 표시한 다음 "내 목소리 업데이트"를 선택하세요. 새로 알려 준 줄이 저장된 목소리와 충분히 비슷하고 품질 검사를 통과할 때만 저장된 목소리가 바뀝니다.

journal.window.speakers.copy.owner.redo.done = 내 목소리가 업데이트되었습니다

journal.window.speakers.copy.owner.redo.label = 내 목소리 다시 알려 주기

journal.window.speakers.copy.owner.redo.not.enough = 긴 발언을 몇 개 더 알려 준 다음 내 목소리를 업데이트하세요.

journal.window.speakers.copy.owner.redo.refused = 알려 준 줄이 저장된 목소리와 충분히 비슷하지 않아 내 저널이 저장된 목소리를 유지했습니다. 다른 사람의 목소리가 저장되었거나 내 목소리가 바뀌었다면, 먼저 저장된 목소리를 제거한 다음 다시 알려 주세요.

journal.window.speakers.copy.owner.redo.refused.quality = 알려 준 줄이 저장된 목소리를 교체하기 위한 품질 검사를 통과하지 못해 내 저널이 저장된 목소리를 유지했습니다. 나 혼자 말하는 긴 줄을 더 골라 다시 시도하세요.

journal.window.speakers.copy.owner.redo.refused.title = 저장된 목소리는 바뀌지 않았습니다

journal.window.speakers.copy.owner.redo.save.label = 내 목소리 업데이트

journal.window.speakers.copy.owner.redo.title = 목소리 다시 알려 주기

journal.window.speakers.copy.owner.redo.unchanged = 내 목소리가 이미 알려 준 내용과 일치하여 아무것도 바뀌지 않았습니다.

journal.window.speakers.copy.owner.refine.desc = 다시 알려 주면 더 정확해집니다. 알려 준 내용이 충분히 비슷하고 품질 검사를 통과할 때만 저장된 목소리가 바뀝니다.

journal.window.speakers.copy.owner.refine.title = 저장된 목소리는 내 목소리가 맞지만 자주 놓칩니다

journal.window.speakers.copy.owner.reject.label = 아니요, 본인이 아닙니다

journal.window.speakers.copy.owner.relabel.done = 이제 지난 대화에 어떤 줄이 내가 말한 것인지 표시됩니다.

journal.window.speakers.copy.owner.relabel.scope = 오늘과 지난 7일의 활동은 사람과 이야기를 그에 맞게 다시 쓰고, 더 오래된 활동은 쓰인 그대로 남습니다. 이제부터 새 대화에서는 내가 말한 줄이 "나"로 표시됩니다.

journal.window.speakers.copy.owner.relabel.started = 내 목소리를 저장했습니다. 지금 내 저널이 모든 달의 지난 대화에 이름표를 다시 붙이고 있으며, 이 페이지를 떠나도 됩니다.

journal.window.speakers.copy.owner.relabel.waiting = 지난 대화는 하루 안에 업데이트됩니다.

journal.window.speakers.copy.owner.replace.desc = 먼저 저장된 목소리를 제거한 다음 내 목소리를 알려 주세요. 새 목소리를 알려 줄 때까지 자동 화자 이름표가 지워집니다.

journal.window.speakers.copy.owner.replace.title = 다른 사람의 목소리가 저장되었거나, 처음부터 다시 하고 싶습니다

journal.window.speakers.copy.owner.reveal.close.label = 계속

journal.window.speakers.copy.owner.reveal.title = 내 목소리가 확인되었습니다

journal.window.speakers.copy.owner.teach.body = 내가 말한 긴 발언에 태그를 붙이세요. 발언이 품질 검사를 통과하면 내 목소리가 자동으로 저장되고, 모든 달의 지난 대화에 이름표를 다시 붙이기 시작합니다.

journal.window.speakers.copy.owner.teach.busy = 목소리 업데이트가 사용 중입니다. 잠시 뒤에 다음 발언으로 시도하세요

journal.window.speakers.copy.owner.teach.empty = 지난 2주 동안의 내용 중 아직 알려 줄 준비가 된 것이 없습니다

journal.window.speakers.copy.owner.teach.exhausted.title = 지금은 여기까지입니다

journal.window.speakers.copy.owner.teach.failed = 목소리 업데이트가 끝나지 않았습니다. 잠시 뒤에 다른 발언으로 시도하세요

journal.window.speakers.copy.owner.teach.instead.label = 대신 내 목소리 알려 주기

journal.window.speakers.copy.owner.teach.loading = 알려 줄 수 있는 발언을 찾는 중…

journal.window.speakers.copy.owner.teach.mine.label = 본인입니다

journal.window.speakers.copy.owner.teach.not.me.label = 나 아님

journal.window.speakers.copy.owner.teach.not.me.response = 확인했습니다. 다음으로 넘어갑니다

journal.window.speakers.copy.owner.teach.partial = 최근 녹음 파일 일부를 포함하지 못했습니다

journal.window.speakers.copy.owner.teach.pause.label = 일시 중지

journal.window.speakers.copy.owner.teach.paused = 목소리 알려 주기 일시 중지됨

journal.window.speakers.copy.owner.teach.refused.title = 아직 준비되지 않음

journal.window.speakers.copy.owner.teach.skip.label = 지금은 건너뛰기

journal.window.speakers.copy.owner.teach.start.label = 알려 주기 시작

journal.window.speakers.copy.owner.teach.title = 목소리 알려 주기

journal.window.speakers.copy.owner.undo.cancel.label = 저장된 목소리 유지

journal.window.speakers.copy.owner.undo.confirm.body = 이렇게 하면 저장된 목소리가 영구 제거되고, 새 목소리를 알려 줄 때까지 다른 사람의 이름표를 포함해 지난 대화 전체의 자동 화자 이름표가 지워집니다.

journal.window.speakers.copy.owner.undo.confirm.label = 저장된 목소리 제거

journal.window.speakers.copy.owner.undo.confirm.safe = 내 녹음 파일, 직접 붙인 이름표, 다른 사람의 저장된 목소리는 그대로 남습니다. 다음에 내 목소리를 알려 주면 모든 달에서 목소리로 일치시킨 줄에 자동으로 이름표를 다시 붙입니다.

journal.window.speakers.copy.owner.undo.confirm.title = 저장된 목소리를 제거하시겠습니까?

journal.window.speakers.copy.owner.undo.done = 저장된 목소리를 제거했습니다. 지금 내 목소리를 알려 주면 내 저널이 모든 달에서 목소리로 일치시킨 줄에 자동으로 이름표를 다시 붙입니다.

journal.window.speakers.copy.owner.undo.failed = 내 목소리를 제거하지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.speakers.copy.owner.undo.fold.item1 = 내 저널은 제거한 목소리를 다시 자동으로 제안하지 않습니다.

journal.window.speakers.copy.owner.undo.fold.item2 = 저장된 목소리 없이 말한 내용에서 추정한 이름은 그 날짜를 다시 처리하지 않는 한 지워진 상태로 남습니다.

journal.window.speakers.copy.owner.undo.fold.item3 = 오늘과 지난 7일의 활동 정리 글은 스스로 업데이트됩니다. 더 오래된 정리 글은 그 날짜를 다시 처리하지 않는 한 쓰인 그대로 남습니다.

journal.window.speakers.copy.owner.undo.fold.item4 = 먼저 내보낼 필요는 없습니다. 여기서는 녹음 파일이나 전사문을 전혀 제거하지 않으며, 내보낸 파일을 가져오면 내 저널이 이전 상태로 돌아가는 것이 아니라 내용이 더해집니다.

journal.window.speakers.copy.owner.undo.fold.summary = 이전 정리 글, 추정한 이름, 내보낸 파일

journal.window.speakers.copy.owner.undo.hold.note = 이 작업이 끝나면 "내 목소리 알려 주기"를 다시 사용할 수 있으며, 지우는 동안 이 페이지를 떠나도 됩니다.

journal.window.speakers.copy.owner.undo.label = 저장된 목소리 제거

journal.window.speakers.copy.owner.undo.running.heading = 자동 화자 이름표를 지우는 중

journal.window.speakers.copy.play.from.here.label = 여기부터 재생

journal.window.speakers.copy.preview.back = 뒤로

journal.window.speakers.copy.preview.body.fresh = 지금부터 앞으로도, 이 목소리가 나온 모든 대화의 모든 곳에 적용됩니다.

journal.window.speakers.copy.receipt.undo = 실행 취소

journal.window.speakers.copy.sample.unavailable = 이 샘플을 사용할 수 없습니다

journal.window.speakers.copy.sample.unverified.evidence = 검증되지 않은 근거

journal.window.speakers.copy.search.error = 사람을 검색하지 못했습니다. 다시 시도하세요.

journal.window.speakers.copy.search.label = 다른 사람

journal.window.speakers.copy.search.placeholder = 사람 검색

journal.window.speakers.copy.sheet.title = 계속 나오는 사람이 있습니다

journal.window.speakers.copy.shelf.candidates = 이 목소리 주변에 있던 사람들:

journal.window.speakers.copy.shelf.mentions = 이 목소리 주변에 나온 이름으로 찾은 다른 사람:

journal.window.speakers.copy.shelf.no.evidence = 이 목소리 주변에 다른 사람은 없었습니다. 사람을 검색하세요:

journal.window.speakers.copy.this.is.me = 본인입니다

journal.window.speakers.copy.this.is.me.guidance = 내 목소리는 이 페이지의 "내 목소리" 카드에서 다른 사람의 목소리와 따로 알려 줍니다.

journal.window.speakers.copy.this.is.me.jump = 내 목소리로 이동

journal.window.speakers.copy.tr.not.in.new.voices = 이 목소리는 아직 "이름 없는 목소리"에 없습니다. 몇 번 더 나와야 합니다.

journal.window.speakers.copy.undo.done = 실행을 취소했습니다. 이 목소리가 "이름 없는 목소리"로 돌아갔습니다.

journal.window.speakers.copy.view.voice.samples = 목소리 샘플 보기

journal.window.speakers.day.discovery.more = { $count_quantity ->
   *[other] { $count }개 더 보기
}

journal.window.speakers.day.discovery.pattern.count = { $count_quantity ->
   *[other] 이름을 붙인 누구와도 일치하지 않고 반복해서 나오는 목소리 패턴이 { $count }개 있습니다. 샘플 몇 개를 듣고 이름을 붙이세요.
}

journal.window.speakers.day.discovery.unnamed.count = { $count_quantity ->
   *[other] 내 저널 전체의 이름 없는 목소리({ $count }개)
}

journal.window.speakers.day.up = 화자 페이지로 돌아가기

journal.window.speakers.disclosure.label.why.not.yet = 아직 안 되는 이유

journal.window.speakers.discovery.invalid.embeddings = 일부 목소리 샘플은 사용할 수 없어서 건너뛰었습니다.

journal.window.speakers.discovery.labels.busy = 다른 업데이트가 실행 중이어서 화자 이름표를 업데이트하지 못했습니다.

journal.window.speakers.discovery.not.ran = 아직 이름 없는 목소리를 찾아본 적이 없습니다. 시작하려면 위의 "이름 없는 목소리 찾기"를 사용하세요.

journal.window.speakers.discovery.owner.identity.invalid = 설정된 소유자 신원을 확인해야 하므로 이름 없는 목소리 찾기를 시작하지 못했습니다.

journal.window.speakers.discovery.owner.voice.unavailable = 이름 없는 목소리 찾기를 시작하려면 먼저 내 목소리를 설정해야 합니다.

journal.window.speakers.discovery.sample.count = { $count_quantity ->
   *[other] 샘플 { $count }개
}

journal.window.speakers.discovery.segment.count = { $count_quantity ->
   *[other] 구간 { $count }개
}

journal.window.speakers.discovery.unlabeled.count = { $count_quantity ->
   *[other] 목소리 { $count }개
}

journal.window.speakers.discovery.unused.samples = { $samples_quantity ->
   *[other] 사용하지 못한 목소리 샘플이 있습니다({ $samples }개)
}

journal.window.speakers.discovery.voice.changed = 이 페이지를 불러온 뒤에 그 목소리가 변경되었습니다. 페이지를 새로 고쳐 보세요.

journal.window.speakers.discovery.voice.not.found = 그 목소리를 찾지 못했습니다. 페이지를 새로 고쳐 보세요.

journal.window.speakers.discovery.voice.owner.unavailable = 내 목소리에 다른 사람의 이름이 붙지 않도록, 먼저 내 목소리를 설정해야 합니다.

journal.window.speakers.discovery.voice.principal = 내 목소리는 여기가 아닌 다른 곳에서 따로 설정합니다.

journal.window.speakers.discovery.voiceprint.busy = 다른 업데이트가 실행 중이어서 그 목소리를 업데이트하지 못했습니다.

journal.window.speakers.error.attribution.owner.identity.invalid = 설정된 소유자 신원을 확인해야 하므로 그 화자 지정을 변경하지 못했습니다.

journal.window.speakers.error.change.conflict = 지금은 그 화자 변경을 실행할 수 없습니다.

journal.window.speakers.error.change.not.found = 그 화자 변경을 찾지 못했습니다.

journal.window.speakers.error.change.one.way = 목소리에 이름을 붙이는 작업은 되돌릴 수 없습니다.

journal.window.speakers.error.change.recoverable = 그 화자 변경이 끝나지 않았습니다. 잠시 뒤에 다시 시도하세요.

journal.window.speakers.error.change.repair.required = 그 화자 변경이 도중에 중지되어 아직 끝낼 수 없습니다.

journal.window.speakers.error.configured.owner.identity.is.not.admitted = 설정된 소유자 신원이 통과되지 않았습니다

journal.window.speakers.error.embedding.too.similar.to.owner.voice.cannot.save = 임베딩이 소유자 목소리와 너무 비슷하여 저장할 수 없습니다

journal.window.speakers.error.files.busy = 화자 파일이 사용 중입니다. 잠시 뒤에 다시 시도하세요.

journal.window.speakers.error.invalid.day.format = 잘못된 날짜 형식

journal.window.speakers.error.invalid.limit.offset.parameter = 잘못된 limit/offset 매개변수

journal.window.speakers.error.invalid.month.format.expected.yyyymm = 잘못된 월 형식입니다. YYYYMM 형식이어야 합니다

journal.window.speakers.error.invalid.sort.parameter = 잘못된 정렬 매개변수

journal.window.speakers.error.invalid.speaker.parameter = 잘못된 화자 매개변수

journal.window.speakers.error.naming.needs.request.id = 이 작업에는 명령을 실행한 컴퓨터에 더 새로운 버전의 solstone이 필요합니다. 그 컴퓨터에서 solstone을 업데이트하거나, --request-id 옵션과 이전에 사용한 적 없는 값을 붙여 명령을 다시 실행하세요.

journal.window.speakers.error.no.transcript.found = 전사문을 찾을 수 없습니다

journal.window.speakers.error.one.of.those.values.couldn.t.be.used = 그 값 중 하나를 사용하지 못했습니다.

journal.window.speakers.error.owner.confirm.identity.invalid = 설정된 소유자 신원을 확인해야 하므로 그 소유자 목소리를 확인하지 못했습니다.

journal.window.speakers.error.owner.confirm.review.required = 브라우저의 화자 페이지에서 이 후보를 확인하세요.

journal.window.speakers.error.speaker.quality.couldn.t.be.loaded.because.your.configured.owner.identity = 설정된 소유자 신원을 확인해야 하므로 화자 품질을 불러오지 못했습니다.

journal.window.speakers.error.status.owner.identity.invalid = 설정된 소유자 신원을 확인해야 하므로 화자 상태를 불러오지 못했습니다.

journal.window.speakers.error.task.conflict = 그 화자 작업이 이미 다른 옵션으로 실행 중입니다.

journal.window.speakers.error.task.not.found = 그 화자 작업을 찾지 못했습니다.

journal.window.speakers.error.that.day.couldn.t.be.used = 그 날짜를 사용하지 못했습니다.

journal.window.speakers.error.that.month.couldn.t.be.used = 그달을 사용하지 못했습니다.

journal.window.speakers.error.that.request.couldn.t.be.used = 그 요청을 사용하지 못했습니다.

journal.window.speakers.error.that.request.didn.t.finish = 그 요청이 끝나지 않았습니다.

journal.window.speakers.error.that.speaker.command.didn.t.finish = 그 화자 명령이 끝나지 않았습니다.

journal.window.speakers.error.that.speaker.review.couldn.t.be.loaded = 그 화자 검토 내용을 불러오지 못했습니다.

journal.window.speakers.error.voice.sentence.id.must.be.an.integer = voice_sentence_id 값은 정수여야 합니다

journal.window.speakers.error.wipe.busy = 지금 내 저널이 녹음 파일을 처리하고 있습니다. 잠시 뒤에 다시 시도하세요.

journal.window.speakers.error.wipe.held = 지금은 내 저널의 목소리를 영구 삭제하지 못했으며, 영구 삭제된 것은 없습니다.

journal.window.speakers.error.your.owner.voice.couldn.t.be.loaded.because.your.configured.owner.identity = 설정된 소유자 신원을 확인해야 하므로 소유자 목소리를 불러오지 못했습니다.

journal.window.speakers.field.placeholder.find.a.voice.by.name = 이름으로 목소리 찾기

journal.window.speakers.filter.clear = 모든 화자 보기

journal.window.speakers.grid.all.named.count = { $quantity ->
   *[other] 구간 { $count }개, 검토할 것 없음
}

journal.window.speakers.grid.to.name.count = { $quantity ->
   *[other] 검토할 구간 { $count }개
}

journal.window.speakers.heading.couldn.t.load.review = 검토 내용을 불러오지 못했습니다

journal.window.speakers.heading.couldn.t.load.segments = 구간을 불러오지 못했습니다

journal.window.speakers.heading.couldn.t.load.speakers = 화자를 불러오지 못했습니다

journal.window.speakers.heading.named.here = 여기에 이름이 있는 사람

journal.window.speakers.heading.no.audio.sources = 오디오 소스 없음

journal.window.speakers.heading.no.sentences.to.review = 검토할 문장 없음

journal.window.speakers.known.all.samples = { $samples_quantity ->
   *[other] 전체 샘플 { $samples }개
}

journal.window.speakers.known.close.player = 플레이어 닫기

journal.window.speakers.known.count.sample.one = 샘플{ $slot1 }{ $count }개

journal.window.speakers.known.count.sample.other = 샘플{ $slot1 }{ $count }개

journal.window.speakers.known.count.segment.one = 구간{ $slot1 }{ $count }개

journal.window.speakers.known.count.segment.other = 구간{ $slot1 }{ $count }개

journal.window.speakers.known.fix.lines = 발언자 수정

journal.window.speakers.known.inactive = 목소리 일치에 사용되지 않음

journal.window.speakers.known.listen = 듣기

journal.window.speakers.known.not.them.remove = { $name } 님이 아님, 제거

journal.window.speakers.known.not.them.remove.unnamed = 이 사람이 아님, 제거

journal.window.speakers.known.open.recording = 녹음 파일 열기

journal.window.speakers.known.placeholder.count = { $count_quantity ->
   *[other] 아직 임시 이름을 쓰는 목소리({ $count }개)
}

journal.window.speakers.known.sample.counter = 샘플 { $total }개 중 { $current }번째

journal.window.speakers.known.sample.counter.capped = 샘플 { $shown }개 중 { $current }번째(저장됨 { $total }개)

journal.window.speakers.known.sample.next = 다음

journal.window.speakers.known.sample.prev = 이전

journal.window.speakers.known.samples.empty = 저장된 목소리 샘플이 없습니다.

journal.window.speakers.known.samples.error = 목소리 샘플을 불러오지 못했습니다.

journal.window.speakers.known.samples.loading = 목소리 샘플을 불러오는 중…

journal.window.speakers.known.search.empty = "{ $query }"에 해당하는 아는 목소리가 없습니다

journal.window.speakers.known.show.all.count = { $count_quantity ->
   *[other] 목소리 { $count }개 모두 보기
}

journal.window.speakers.line.picked = { $name }, 아직 저장되지 않음

journal.window.speakers.line.search.hint = 다른 사람을 찾으려면 이름을 입력하세요

journal.window.speakers.line.search.more = { $count_quantity ->
   *[other] 일치하는 사람이 { $count }명 더 있습니다. 계속 입력해 범위를 좁히세요.
}

journal.window.speakers.media.error.file.not.found = 그 파일을 사용할 수 없습니다.

journal.window.speakers.media.error.invalid.path = 그 경로를 사용하지 못했습니다.

journal.window.speakers.named.line.count = { $count_quantity ->
   *[other] { $count }줄
}

journal.window.speakers.notice.couldn.t.load.voice.samples = 목소리 샘플을 불러오지 못했습니다.

journal.window.speakers.option.label.assign = 지정…

journal.window.speakers.option.label.correct = 수정…

journal.window.speakers.owner.cooldown.until.day = 그 목소리는 다시 제안하지 않습니다. 내 저널은 { $retry_day } 이후에 내 목소리를 다시 찾아봅니다. 지금 알려 줄 수도 있습니다.

journal.window.speakers.owner.line.labels.error.entity.store.unreadable = 이 저널의 개체를 읽을 수 없습니다: { $detail }

journal.window.speakers.owner.line.labels.error.file.unreadable = 이 구간에 있는 소유자의 줄 이름표를 읽을 수 없습니다: { $detail }

journal.window.speakers.owner.line.labels.error.line.id.mismatch = { $audio_source } 소스의 { $sentence_id }번 줄이 줄 번호와 다른 문장 ID로 저장되어 있습니다: { $stored }

journal.window.speakers.owner.line.labels.error.line.not.found = { $sentence_id }번 줄은 { $audio_source } 소스의 줄이 아닙니다

journal.window.speakers.owner.line.labels.error.lock = 소유자의 줄 이름표가 사용 중입니다: { $detail }

journal.window.speakers.owner.line.labels.error.merge.recovery.pending = 중단된 개체 합치기가 복구를 기다리고 있습니다

journal.window.speakers.owner.line.labels.error.no.lines = 지정한 줄이 없습니다

journal.window.speakers.owner.line.labels.error.not.a.person = 사람이 아닙니다: { $id }

journal.window.speakers.owner.line.labels.error.owner.not.admitted = 이 저널의 소유자 신원이 확정되지 않았습니다

journal.window.speakers.owner.line.labels.error.person.hidden = 숨겨진 사람입니다: { $id }

journal.window.speakers.owner.line.labels.error.person.merged = { $id } 항목은 { $successor } 항목에 합쳐졌습니다

journal.window.speakers.owner.line.labels.error.person.not.found = 사람을 찾지 못했습니다: { $id }

journal.window.speakers.owner.line.labels.error.segment.unavailable = 이 구간에는 소유자의 줄 이름표를 붙일 수 없습니다: { $detail }

journal.window.speakers.owner.line.labels.error.source.unsupported = 이 구간의 전사문 화면들이 같은 오디오 소스를 가리키지 않습니다(이름표: { $labelled }, 전사문 페이지: { $transcript_page })

journal.window.speakers.owner.line.labels.error.write = 소유자의 줄 이름표를 쓰지 못했습니다: { $detail }

journal.window.speakers.owner.line.labels.error.wrong.source = { $requested } 소스의 줄에는 이름표를 붙일 수 없습니다. 이 구간에서 이름표가 붙은 소스: { $labelled }

journal.window.speakers.owner.recordings.audio.count = { $recordings_quantity ->
   *[other] 지금까지 오디오가 있는 녹음 파일 { $recordings }개
}

journal.window.speakers.owner.redo.progress.note = { $required_quantity ->
   *[other] 긴 발언이 { $required }개가 되면 "내 목소리 업데이트"를 선택하세요. 새로 알려 준 줄이 저장된 목소리와 충분히 비슷하고 품질 검사를 통과할 때만 저장된 목소리가 바뀝니다.
}

journal.window.speakers.owner.relabel.incomplete = { $count_quantity ->
   *[other] 업데이트하지 못한 녹음 파일 { $count }개를 제외하고 지난 대화가 업데이트되었습니다.
}

journal.window.speakers.owner.relabel.progress = { $completed_quantity ->
   *[other] 지난 대화 업데이트 중: 녹음 파일 { $total_quantity ->
           *[other] { $total }개
        } 중 { $completed }개
}

journal.window.speakers.owner.relabel.undo.progress = { $completed_quantity ->
   *[other] 자동 화자 이름표 지우는 중: 녹음 파일 { $total_quantity ->
           *[other] { $total }개
        } 중 { $completed }개 업데이트됨
}

journal.window.speakers.owner.reveal.evidence.standard = 보통 수준의 근거

journal.window.speakers.owner.reveal.evidence.strong = 강한 근거

journal.window.speakers.owner.reveal.stream.count = { $streams_quantity ->
   *[other] { $streams }곳에 나옴
}

journal.window.speakers.owner.status.error = 소유자 상태를 불러오지 못했습니다: { $detail }

journal.window.speakers.owner.teach.progress.note = { $required_quantity ->
   *[other] 내가 말한 긴 발언 { $required }개에 태그를 붙이세요. 발언이 품질 검사를 통과하면 내 목소리가 자동으로 저장되고, 모든 달의 지난 대화에 이름표를 다시 붙이기 시작합니다.
}

journal.window.speakers.owner.teaching.exhausted.progress = { $statements_quantity ->
   *[other] 긴 발언 { $required_quantity ->
           *[other] { $required }개
        } 중 { $statements }개 알려 줌
}

journal.window.speakers.owner.teaching.progress = { $statements_quantity ->
   *[other] 긴 발언 { $required_quantity ->
           *[other] { $required }개
        } 중 { $statements }개
}

journal.window.speakers.owner.teaching.statements = { $statements_quantity ->
   *[other] 발언 { $statements }개 알려 줌
}

journal.window.speakers.owner.voice.sample.count = { $statements_quantity ->
   *[other] 내 저널의 발언 { $statements }개에 이 목소리가 있습니다. 결정하기 전에 샘플을 재생해 보세요.
}

journal.window.speakers.owner.write.owner.voice.error.detail.audio.sha256.must.be.a.non = audio_sha256 값은 비워 둘 수 없으며 16진수 해시여야 합니다

journal.window.speakers.owner.write.owner.voice.error.detail.awareness.state.is.not.candidate = 상황 인식 상태가 후보 상태가 아닙니다

journal.window.speakers.owner.write.owner.voice.error.detail.candidate.version.mismatch.or.stale.generation = 후보 버전 불일치 또는 오래된 세대

journal.window.speakers.owner.write.owner.voice.error.detail.configured.owner.identity.is.not.admitted = 설정된 소유자 신원이 통과되지 않았습니다

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.day.format = 잘못된 날짜 형식

journal.window.speakers.owner.write.owner.voice.error.detail.invalid.segment.key = 잘못된 구간 키

journal.window.speakers.owner.write.owner.voice.error.detail.missing.required.fields = 필수 입력란이 비어 있습니다

journal.window.speakers.owner.write.owner.voice.error.detail.no.candidate.available = 사용할 수 있는 후보가 없습니다

journal.window.speakers.owner.write.owner.voice.error.detail.no.data.provided = 제공된 데이터가 없습니다

journal.window.speakers.owner.write.owner.voice.error.detail.no.owner.voice.is.saved = 저장된 소유자 목소리가 없습니다

journal.window.speakers.owner.write.owner.voice.error.detail.owner.build.failed = 소유자 목소리 만들기 실패

journal.window.speakers.owner.write.owner.voice.error.detail.request.body.must.be.a.json = 요청 본문은 JSON 객체여야 합니다

journal.window.speakers.owner.write.owner.voice.error.detail.sample.hash.verification.failed = 샘플 해시가 검증을 통과하지 못했습니다

journal.window.speakers.owner.write.owner.voice.error.detail.sample.not.found.in.active.candidate = 활성 후보 샘플에서 이 샘플을 찾을 수 없습니다

journal.window.speakers.owner.write.owner.voice.error.detail.use.one.file.name.without.a = 경로 없이 파일 이름 하나만 사용하세요

journal.window.speakers.owner.write.owner.voice.guidance.owner.centroid.already.exists.run.solstone = 소유자 중심점이 이미 있습니다. 현재 직접 붙인 태그로 새로 고치려면 { $slot1 } 명령을 실행하세요.

journal.window.speakers.owner.write.owner.voice.response.a.required.field.is.missing = 필수 입력란이 비어 있습니다.

journal.window.speakers.owner.write.owner.voice.response.source.name.is.invalid = 소스 이름이 잘못되었습니다.

journal.window.speakers.owner.write.owner.voice.response.that.day.couldn.t.be.used = 그 날짜를 사용하지 못했습니다.

journal.window.speakers.owner.write.owner.voice.response.that.json.request.couldn.t.be = 그 JSON 요청을 읽지 못했습니다.

journal.window.speakers.owner.write.owner.voice.response.that.person.couldn.t.be.found = 그 사람을 찾지 못했습니다.

journal.window.speakers.owner.write.owner.voice.response.that.request.had.no.data.in = 그 요청에 데이터가 없었습니다.

journal.window.speakers.owner.write.owner.voice.response.that.segment.or.stream.couldn.t = 그 구간이나 스트림을 사용하지 못했습니다.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.candidate.is.no.longer = 그 화자 제안은 최신이 아닙니다.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.couldn.t.run = 설정된 소유자 신원을 확인해야 하므로 그 화자 명령을 실행하지 못했습니다.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.command.didn.t.finish = 그 화자 명령이 끝나지 않았습니다.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.review.couldn.t.be = 그 화자 검토 내용을 불러오지 못했습니다.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.could.not.be = 그 화자 샘플을 디스크에 있는 근거와 대조해 검증하지 못했습니다.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.does.not.have = 그 화자 샘플에는 유효한 근거 해시가 없습니다.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.has.unverified.audio = 그 화자 샘플의 오디오 근거는 검증되지 않았습니다.

journal.window.speakers.owner.write.owner.voice.response.that.speaker.sample.is.not.part = 그 화자 샘플은 활성 후보에 속하지 않습니다.

journal.window.speakers.owner.write.owner.voice.response.that.voice.couldn.t.be.updated = 그 목소리가 사용 중이어서 지금은 업데이트하지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.speakers.owner.write.owner.voice.response.there.s.no.saved.voice.to = 되돌릴 저장된 목소리가 없습니다.

journal.window.speakers.quality.details = 세부 정보

journal.window.speakers.quality.progress.statements = { $count_quantity ->
   *[other] 긴 발언 { $count }개
}

journal.window.speakers.quality.segments.aside = { $count_quantity ->
   *[other] 구간 { $count }개를 지금은 따로 두었습니다.
}

journal.window.speakers.quality.segments.unchecked = { $count_quantity ->
   *[other] 구간 { $count }개는 아직 이름 확인을 거치지 않았습니다.
}

journal.window.speakers.quality.sentence.named = { $named_quantity ->
   *[other] 지난 { $days_quantity ->
           *[other] { $days }일
        } 동안 { $total_quantity ->
           *[other] { $total }줄
        } 중 { $named }줄에 이름이 있습니다. 확인이 필요한 제안된 이름은 없습니다.
}

journal.window.speakers.quality.sentence.none = { $days_quantity ->
   *[other] 지난 { $days }일 동안 이름을 붙일 줄이 없습니다.
}

journal.window.speakers.quality.sentence.review = { $named_quantity ->
   *[other] 지난 { $days_quantity ->
           *[other] { $days }일
        } 동안 { $total_quantity ->
           *[other] { $total }줄
        } 중 { $named }줄에 이름이 있고 { $review_quantity ->
           *[other] { $review }줄은
        } 확인이 필요합니다.
}

journal.window.speakers.sample.ordinal = 샘플 { $sample_number }

journal.window.speakers.section.heading.ready.to.review = 검토할 준비가 됨

journal.window.speakers.segment.lines.named = { $total_quantity ->
   *[other] { $total }줄 중 { $named }줄에 이름 있음
}

journal.window.speakers.segment.meeting.matching.prompt = { $count_quantity ->
   *[other] 이 회의에는 이름이 있는 화자가 { $count }명 있지만 아직 목소리를 일치시킬 수 없습니다. 문장 몇 개만 지정해도 앞으로 회의에서 목소리를 더 잘 일치시킬 수 있습니다.
}

journal.window.speakers.segment.review.badge = { $quantity ->
   *[other] 검토할 항목 { $count }개
}

journal.window.speakers.segment.speaker.count = { $count_quantity ->
   *[other] 화자 { $count }명
}

journal.window.speakers.segment.speakers = { $speakers_quantity ->
   *[other] { $start_time }부터 { $end_time }까지, 화자 { $speakers }명
}

journal.window.speakers.segment.speakers.and.review = { $speakers_quantity ->
   *[other] { $start_time }부터 { $end_time }까지, 화자 { $speakers }명, { $review_quantity ->
           *[other] 검토할 항목 { $needs_review }개
        }
}

journal.window.speakers.segment.times = { $start_time }~{ $end_time }

journal.window.speakers.segment.visible.total = { $visible_quantity ->
   *[other] { $total_quantity ->
           *[other] { $total }개
        } 중 { $visible }개
}

journal.window.speakers.segments.show.more = { $shown_quantity ->
   *[other] 구간 더 불러오기({ $total_quantity ->
           *[other] { $total }개
        } 중 { $shown }개)
}

journal.window.speakers.sentences.visible.range = { $shown_quantity ->
   *[other] 문장({ $total_quantity ->
           *[other] { $total }개
        } 중 { $shown }개)
}

journal.window.speakers.status.text.no.name.yet = 아직 이름 없음

journal.window.speakers.status.text.no.transcript = (전사문 없음)

journal.window.speakers.status.text.not.yet.named = 이름 없는 목소리

journal.window.speakers.status.text.play.from.here = 여기부터 재생

journal.window.speakers.status.text.set.aside = 따로 두기

journal.window.speakers.status.text.this.sample.isn.t.available = 이 샘플을 사용할 수 없습니다

journal.window.speakers.status.text.try.again = 다시 시도

journal.window.speakers.status.text.unverified.evidence = 검증되지 않은 근거

journal.window.speakers.text.loading.known.voices = 아는 목소리를 불러오는 중…

journal.window.speakers.text.loading.voice.quality = 목소리 품질을 불러오는 중…

journal.window.speakers.text.loading.your.voice = 내 목소리를 불러오는 중…

journal.window.speakers.tooltip.back.s = 5초 뒤로

journal.window.speakers.tooltip.playback.speed = 재생 속도

journal.window.speakers.visible.text.couldn.t.load.audio.the.file = 오디오를 불러오지 못했습니다. 파일이 없거나 지원하지 않는 형식일 수 있습니다

journal.window.speakers.visible.text.couldn.t.load.this.audio = 이 오디오를 불러오지 못했습니다

journal.window.speakers.visible.text.loading = 불러오는 중…

journal.window.speakers.visible.text.loading.new.voices = 이름 없는 목소리를 불러오는 중…

journal.window.speakers.visible.text.needs.review = 검토 필요

journal.window.speakers.visible.text.no.audio.file.available = 사용할 수 있는 오디오 파일 없음

journal.window.speakers.visible.text.no.sentences.match.this.filter = 이 필터와 일치하는 문장이 없습니다

journal.window.speakers.visible.text.not.yet.identified = 아직 식별되지 않음

journal.window.speakers.visible.text.owner.voiceprint = 소유자 목소리 지문

journal.window.speakers.visible.text.select.a.segment.from.the.list = 화자 지정을 검토하려면 목록에서 구간을 선택하세요

journal.window.speakers.visible.text.speakers.haven.t.been.identified.yet = 화자가 아직 식별되지 않았습니다. 목소리를 더 잘 일치시키려면 문장 몇 개를 지정하세요.

journal.window.speakers.visible.text.unassigned = 지정되지 않음

journal.window.speakers.visible.text.unknown.speaker = 이름 없는 목소리

journal.window.speakers.voice.analysis.error = 목소리 패턴을 분석하지 못했습니다: { $detail }

journal.window.speakers.who.conversations = { $count_quantity ->
   *[other] 이 목소리는 대화 { $count }개에 나왔습니다. 누구인지 알려 주면 내 저널이 이 목소리를 다시 알아보는 데 도움이 됩니다.
}

journal.window.speakers.who.create.named.person = "{ $person_name }" 님을 새로운 사람으로 추가

journal.window.speakers.who.evidence.meeting.notes = { $count_quantity ->
   *[other] 그중 { $count }일의 회의 메모에 있음
}

journal.window.speakers.who.evidence.on.screen = { $count_quantity ->
   *[other] 이 대화 중 { $count }개에서 화면에 나옴
}

journal.window.speakers.who.identify.confirm.first.name = 예, { $first_name } 님입니다

journal.window.speakers.who.identify.preview.existing.voice = { $person_name } 님의 목소리가 이미 내 저널에 있습니다. 이 목소리는 이 사람의 또 다른 목소리로 보관됩니다.

journal.window.speakers.who.identify.preview.heading = 이 목소리를 { $person_name } 님으로 지정합니다

journal.window.speakers.who.identify.receipt.conversations = 이제 이 목소리가 나오는 모든 대화에 { $person_name } 님으로 표시됩니다.

journal.window.speakers.who.identify.receipt.heading = 이제 { $person_name } 님의 목소리가 내 저널에 있습니다

journal.window.speakers.who.keep.separate.decline = 아니요, { $person_name } 님입니다

journal.window.speakers.who.keep.separate.heading = { $person_name } 님과 다른 사람입니까?

journal.window.speakers.who.keep.separate.reason = { $person_name } 님은 이미 내 저널에 있습니다. 이 목소리가 다른 사람이라면 합치지 않고 두며, 결코 섞이지 않습니다.

journal.window.speakers.who.preview.fact.count = { $statements_quantity ->
   *[other] 대화 { $conversations_quantity ->
           *[other] { $conversations }개
        }에 나온 발언 { $statements }개이며, 모두 내 저널에 있습니다. 실행을 취소할 수 있습니다.
}

journal.window.speakers.who.search.no.person = 내 저널에 "{ $query }"에 해당하는 사람이 없습니다

journal.window.speakers.who.undo.partial.count = { $restored_quantity ->
   *[other] 실행 취소로 이 목소리의 일부를 복원했습니다. { $restored }개가 이전으로 돌아갔고 { $skipped_quantity ->
           *[other] { $skipped }개는
        } 그대로입니다. 다시 시도하세요.
}

journal.window.speakers.who.voice.changed = 이 목소리를 연 뒤 목소리 목록이 바뀌었습니다. "이름 없는 목소리"에서 확인하세요.

journal.window.speakers.window.explanation.couldn.t.load.known.voices = 아는 목소리를 불러오지 못했습니다

journal.window.speakers.window.explanation.couldn.t.load.more.segments = 구간을 더 불러오지 못했습니다

journal.window.speakers.window.explanation.couldn.t.load.new.voices.right = 지금은 이름 없는 목소리를 불러오지 못했습니다.

journal.window.speakers.window.explanation.couldn.t.refresh.review.showing.last = 검토 내용을 새로 고치지 못했습니다. 마지막 확인 상태를 표시합니다.

journal.window.speakers.window.explanation.couldn.t.reload.segments.showing.the = 구간을 새로 고치지 못했습니다. 마지막으로 불러온 구간을 표시합니다.

journal.window.speakers.window.explanation.look.for.new.voices = 이름 없는 목소리 찾기

journal.window.speakers.window.explanation.looking.for.new.voices.waits.until = 지금 보러 온 목소리를 마칠 때까지 이름 없는 목소리 찾기는 기다립니다.

journal.window.speakers.window.explanation.no.new.voices.are.waiting = 대기 중인 이름 없는 목소리가 없습니다.

journal.window.speakers.window.explanation.no.new.voices.are.waiting.check = 대기 중인 이름 없는 목소리가 없습니다. 언제든 다시 확인하세요.

journal.window.speakers.window.explanation.no.speaker.segments.found.for.this = 이날의 화자 구간을 아직 찾지 못했습니다

journal.window.speakers.window.explanation.no.speakers.discovered.today = 이날 찾은 화자가 없습니다

journal.window.speakers.window.explanation.nothing.has.looked.for.new.voices = 아직 이름 없는 목소리를 찾아본 적이 없습니다.

journal.window.speakers.window.explanation.something.went.wrong.try.again = 문제가 발생했습니다. 다시 시도하세요

journal.window.speakers.window.explanation.that.speaker.review.couldn.t.be = 그 화자 검토 내용을 불러오지 못했습니다.

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any = 이 구간에는 오디오가 없습니다

journal.window.speakers.window.explanation.this.segment.doesn.t.have.any.variant2 = 이 구간에는 아직 작업할 문장이 없습니다

journal.window.speakers.window.state.text.attribution.confirmed = 화자 확인됨

journal.window.speakers.window.state.text.context.match = 맥락 일치

journal.window.speakers.window.state.text.just.now = 방금

journal.window.speakers.window.state.text.looking.for.new.voices = 이름 없는 목소리를 찾는 중…

journal.window.speakers.window.state.text.only.speaker = 유일한 화자

journal.window.speakers.window.state.text.setting.match = 배경 일치

journal.window.speakers.window.state.text.voice.match = 목소리 일치

journal.window.speakers.window.state.text.voice.profile.match = 음성 프로필 일치

journal.window.speakers.window.state.text.you.assigned = 내가 지정함

journal.window.speakers.window.state.text.you.confirmed = 내가 확인함

journal.window.speakers.window.state.text.you.corrected = 내가 수정함

journal.window.speakers.window.state.text.you.identified = 내가 식별함

journal.window.speakers.wipe.error.not.utf8 = 내 저널에 있는 이름을 읽을 수 없습니다: { $path }

journal.window.speakers.wipe.error.path = 결과물 경로를 확인하지 못했습니다: { $error }

journal.window.speakers.wipe.error.read = { $path } 경로의 결과물 디렉터리를 읽지 못했습니다: { $source }

journal.window.stats.accessible.name.day.token.activity.rollup = 30일 토큰 활동 모아 보기

journal.window.stats.accessible.name.generate.and.cogitate.comparison = 생각 활동 분석

journal.window.stats.accessible.name.model.token.activity.table = 모델별 토큰 활동 표

journal.window.stats.accessible.name.provider.token.activity.table = 제공업체별 토큰 활동 표

journal.window.stats.accessible.name.selected.token.day = 토큰을 볼 날짜 선택

journal.window.stats.activities.accessible = 활동이 있는 날 중 최근 30일의 종류별 활동 개수

journal.window.stats.activities.empty = 아직 활동 데이터가 없습니다

journal.window.stats.backlog.action.contrast = 지금 처리는 대기 중인 작업을 마치고, 정리 글 다시 작성은 그날의 요약을 다시 씁니다.

journal.window.stats.backlog.automatic = 처리는 가장 최근 날짜부터 자동으로 계속됩니다.

journal.window.stats.backlog.catching.up = 밀린 작업 처리 중

journal.window.stats.backlog.caught.up = 내 저널에 밀린 항목이 없습니다.

journal.window.stats.backlog.details = 처리 세부 정보

journal.window.stats.backlog.older.audio.count = { $quantity ->
   *[other] 지난 30일 이전의 오디오 구간 { $count }개가 아직 전사를 기다리고 있습니다.
}

journal.window.stats.backlog.older.waiting.count = { $quantity ->
   *[other] 지난 30일 이전의 항목 { $count }개가 아직 정리 글 작성을 기다리고 있습니다.
}

journal.window.stats.backlog.process.now = 지금 처리

journal.window.stats.backlog.queued = 대기열에 있음, 지금 처리 중

journal.window.stats.backlog.reason.context.window = 요약이 너무 길어서 모델이 한 번에 읽지 못했습니다

journal.window.stats.backlog.reason.retry = 완료하지 못함, 다시 시도할 예정

journal.window.stats.backlog.reason.sensed = 받았지만 아직 생각하지 않음

journal.window.stats.backlog.reason.unattempted = 아직 살펴보지 않음

journal.window.stats.backlog.redo.cancel = 그대로 두기

journal.window.stats.backlog.redo.confirm = 이날의 정리 글을 다시 작성하시겠습니까? 녹음·녹화 파일, 전사문, 화자 이름표, 저장한 수정 내용은 그대로 남습니다. 선택한 모델을 사용해 그날의 활동, 경험, 다른 요약, 일일 요약을 다시 씁니다.

journal.window.stats.backlog.redo.confirm.day = { $day }의 정리 글을 다시 작성하시겠습니까? 녹음·녹화 파일, 전사문, 화자 이름표, 저장한 수정 내용은 그대로 남습니다. 선택한 모델을 사용해 그날의 활동, 경험, 다른 요약, 일일 요약을 다시 씁니다.

journal.window.stats.backlog.redo.confirm.day.own.key = { $day }의 정리 글을 다시 작성하시겠습니까? 녹음·녹화 파일, 전사문, 화자 이름표, 저장한 수정 내용은 그대로 남습니다. 선택한 모델을 사용해 그날의 활동, 경험, 다른 요약, 일일 요약을 다시 쓰며, 제공업체 요금이 추가될 수 있습니다.

journal.window.stats.backlog.remaining.count = { $quantity ->
   *[other] { $count }단계 남음
}

journal.window.stats.backlog.repair.fallback = 처리 단계가 계속 실패합니다. 다시 시도하세요

journal.window.stats.backlog.scope = 지난 30일

journal.window.stats.backlog.stuck.badge = 멈춤

journal.window.stats.backlog.stuck.description = 자동으로 처리를 끝내지 못한 날짜입니다. 날마다 현재 상태가 표시됩니다.

journal.window.stats.backlog.stuck.heading = 확인이 필요한 날짜

journal.window.stats.backlog.unfinished.multiple.days = { $quantity ->
   *[other] 처리를 마치지 못한 활동 { $count }개. 가장 오래된 날짜: { $oldest_day } →
}

journal.window.stats.backlog.unfinished.one.day = { $quantity ->
   *[other] { $oldest_day }: 처리를 마치지 못한 활동 { $count }개 →
}

journal.window.stats.backlog.unknown = 지금 내 저널에 밀린 항목이 있는지 분명하지 않습니다.

journal.window.stats.backlog.waiting.count = { $quantity ->
   *[other] 내 저널의 항목 { $count }개가 아직 정리 글 작성을 기다리고 있습니다.
}

journal.window.stats.backlog.work.remaining = 남은 작업

journal.window.stats.button.label.cached = 캐시됨

journal.window.stats.button.label.model = 모델

journal.window.stats.button.label.provider = 제공업체

journal.window.stats.button.label.requests = 요청

journal.window.stats.button.label.token.share = 토큰 비율

journal.window.stats.button.label.tokens = 토큰

journal.window.stats.chart.categories.caption = { $day }: { $total } ({ $categories })

journal.window.stats.chart.category.value = { $name }: { $count }

journal.window.stats.chart.date = { $month } { $day }일

journal.window.stats.chart.empty = 사용할 수 있는 데이터가 없습니다

journal.window.stats.chart.hours.accessible = 하루별 오디오 및 화면 시간을 보여 주는 막대 차트

journal.window.stats.chart.hours.audio = 오디오

journal.window.stats.chart.hours.caption = { $day }: { $total }시간(오디오: { $audio }시간, 화면: { $screen }시간)

journal.window.stats.chart.hours.caption.disk = { $day }: { $total }시간(오디오: { $audio }시간, 화면: { $screen }시간), 디스크: { $storage }

journal.window.stats.chart.hours.empty.detail = 아직 오디오나 화면 활동이 없습니다

journal.window.stats.chart.hours.empty.heading = 아직 활동이 없습니다

journal.window.stats.chart.hours.screen = 화면

journal.window.stats.chart.hours.tip = { $day } - 오디오: { $audio }시간, 화면: { $screen }시간

journal.window.stats.chart.hours.tip.disk = { $day } - 오디오: { $audio }시간, 화면: { $screen }시간, 디스크: { $storage }

journal.window.stats.chart.hours.value = { $hours }시간

journal.window.stats.chart.inspection.caption = 날짜{ $slot1 }

journal.window.stats.chart.inspection.empty = { $day }: 0

journal.window.stats.chart.inspection.label = 날짜

journal.window.stats.chart.other = 기타

journal.window.stats.day.state.unknown = 상태를 확인할 수 없음

journal.window.stats.empty.processing.link = { $heading_start }아직 통계가 없습니다. { $heading_end }{ $health_start }시스템 상태{ $health_end } 페이지에서 처리 상태를 확인하세요.

journal.window.stats.empty.processing.status.link = { $heading_start }아직 통계가 없습니다. { $heading_end }{ $health_start }상태{ $health_end }에서 처리 상황을 확인하세요.

journal.window.stats.facets.accessible = 활동이 있는 날 중 최근 30일의 패싯별 활동 개수

journal.window.stats.facets.empty = 아직 패싯 데이터가 없습니다

journal.window.stats.facets.unassigned = 지정되지 않음

journal.window.stats.heatmap.accessible = 요일과 시간별 활동을 보여 주는 활동 히트맵

journal.window.stats.heatmap.cell = { $day }{ $slot1 }{ $hour }{ $slot2 }·{ $slot3 }{ $activity }

journal.window.stats.heatmap.cell.inactive = { $day } { $hour } · 활동 없음

journal.window.stats.heatmap.hour.am = 오전{ $slot1 }{ $hour }시

journal.window.stats.heatmap.hour.pm = 오후{ $slot1 }{ $hour }시

journal.window.stats.heatmap.midnight = 자정

journal.window.stats.heatmap.narrow.empty = 아직 차트에 표시할 활동이 없습니다.

journal.window.stats.heatmap.narrow.peak.both = 가장 활발한 시간은 평일에는 { $weekday_hour }쯤, 주말에는 { $weekend_hour }쯤입니다. 시간별 그리드를 보려면 더 넓은 화면이 필요합니다.

journal.window.stats.heatmap.narrow.peak.weekday = 가장 활발한 시간은 평일 { $weekday_hour }쯤입니다. 시간별 그리드를 보려면 더 넓은 화면이 필요합니다.

journal.window.stats.heatmap.narrow.peak.weekend = 가장 활발한 시간은 주말 { $weekend_hour }쯤입니다. 시간별 그리드를 보려면 더 넓은 화면이 필요합니다.

journal.window.stats.heatmap.noon = 정오

journal.window.stats.heatmap.six.am = 오전 6시

journal.window.stats.heatmap.six.pm = 오후 6시

journal.window.stats.page.heading.stats = 통계

journal.window.stats.pending.stats = 통계가 아직 준비되지 않았습니다. 잠시 뒤에 다시 확인하세요.

journal.window.stats.progress.audio = 오디오 처리

journal.window.stats.progress.count.pending = { $quantity ->
   *[other] { $count }개 대기 중
}

journal.window.stats.progress.count.processed = { $quantity ->
   *[other] { $count }개 처리됨
}

journal.window.stats.read.failure.retry = 통계를 불러오지 못했습니다. 이 화면을 새로 고치려면 다시 시도하세요. { $retry_start }다시 시도{ $retry_end }

journal.window.stats.refresh = 새로 고침

journal.window.stats.refresh.checked = 방금 확인함

journal.window.stats.reprocess.saved = 요청이 저장되었습니다.

journal.window.stats.reprocess.unconfirmed = 그 요청을 확인하지 못했습니다. 다시 시도하세요.

journal.window.stats.response.invalid.day.detail = 잘못된 날짜 형식

journal.window.stats.response.invalid.day.error = 그 날짜를 사용하지 못했습니다.

journal.window.stats.response.invalid.month.detail = 잘못된 월 형식입니다. 예상 형식: { $slot1 }

journal.window.stats.response.invalid.month.error = 그달을 사용하지 못했습니다.

journal.window.stats.response.read.failed.error = 그 파일을 읽지 못했습니다.

journal.window.stats.response.read.stats.detail = 통계 데이터를 읽지 못했습니다

journal.window.stats.response.read.token.detail = 토큰 데이터를 읽지 못했습니다

journal.window.stats.schema.regeneration.admin = 이 통계는 이전 형식으로 생성되었습니다. 내 저널이 실행되는 mac에서 저널 앱의 journal 메뉴로 관리자 터미널을 열고 { $command } 명령을 실행해 다시 생성하세요.

journal.window.stats.schema.regeneration.terminal = 이 통계는 이전 형식으로 생성되었습니다. { $command } 명령을 실행해 다시 생성하세요.

journal.window.stats.section.heading.activities = 활동

journal.window.stats.section.heading.activity.heatmap.since.your.journal.began = 활동 히트맵(내 저널이 시작된 뒤부터)

journal.window.stats.section.heading.audio.and.screen.hours.in.your = 하루별 오디오 및 화면 시간, 겹칠 때는 둘 다 계산

journal.window.stats.section.heading.facets = 패싯

journal.window.stats.section.heading.selected.day = 선택한 날짜

journal.window.stats.section.heading.token.activity.last.days = 토큰 활동(지난 30일)

journal.window.stats.tokens.cached.count = { $quantity ->
   *[other] { $count }개 캐시됨
}

journal.window.stats.tokens.day.error = 이날의 토큰 활동을 사용할 수 없습니다.

journal.window.stats.tokens.empty = 이날은 토큰 활동이 없습니다.

journal.window.stats.tokens.exact.ids = 정확한 모델 ID

journal.window.stats.tokens.index.error = 30일 내역을 사용할 수 없습니다. 선택한 날짜는 계속 사용할 수 있습니다.

journal.window.stats.tokens.kind.cogitate = 생각 실행(이전 형식)

journal.window.stats.tokens.kind.generate = 생각 실행

journal.window.stats.tokens.model.single = 이날 사용한 모델 하나:{ $slot1 }{ $model }.

journal.window.stats.tokens.model.single.unnamed = 이날 사용한 모델 하나, 이름은 제공되지 않음.

journal.window.stats.tokens.model.single.with.provider = 이날 사용한 모델 하나:{ $slot1 }{ $model }, 제공업체:{ $slot2 }{ $provider }.

journal.window.stats.tokens.models.empty = 이날은 사용한 모델이 없습니다.

journal.window.stats.tokens.provider.single = 이날 사용한 제공업체 하나:{ $slot1 }{ $provider }.

journal.window.stats.tokens.provider.single.unnamed = 이날 사용한 제공업체 하나, 이름은 제공되지 않음.

journal.window.stats.tokens.provider.unnamed = 제공업체 이름 없음

journal.window.stats.tokens.providers.empty = 이날은 사용한 제공업체가 없습니다.

journal.window.stats.tokens.request.count = { $quantity ->
   *[other] 요청 { $count }건
}

journal.window.stats.tokens.rollup.count = { $quantity ->
   *[other] { $day }: 토큰 { $count }개
}

journal.window.stats.tokens.rollup.peak = { $quantity ->
   *[other] 최고: 토큰 { $count }개
}

journal.window.stats.tokens.share = 그날 토큰의 { $percent }%

journal.window.stats.tokens.token.count = { $quantity ->
   *[other] 토큰 { $count }개
}

journal.window.stats.totals.audio = 오디오 시간

journal.window.stats.totals.days = 총 일수

journal.window.stats.totals.days.unit = 일

journal.window.stats.totals.disk = 날짜 데이터 크기

journal.window.stats.totals.disk.unit = 디스크 사용

journal.window.stats.totals.hours.unit = 시간

journal.window.stats.totals.screen = 화면 시간

journal.window.stats.totals.tokens = 총 토큰

journal.window.stats.totals.tokens.unit = 토큰

journal.window.stats.try.again = 다시 시도

journal.window.stats.visible.text.loading.dashboard.data = 대시보드 데이터를 불러오는 중…

journal.window.stats.visible.text.loading.token.activity = 토큰 활동을 불러오는 중…

journal.window.stats.visible.text.models = 모델

journal.window.stats.visible.text.providers = 제공업체

journal.window.stats.visible.text.since.your.journal.began = 내 저널이 시작된 뒤부터

journal.window.stats.visible.text.the.chart.shows.the.daily.summary = 차트는 일일 요약을 보여 줍니다. 선택한 날짜의 합계에는 최신 항목이 포함되므로, 잠시 차트와 다를 수 있습니다.

journal.window.stats.visible.text.the.last.days.split.two.ways = 활동이 있는 날 중 최근 30일의 활동 개수, 먼저 패싯별로, 그다음 종류별로

journal.window.thinking.accessible.name.provider = 제공업체

journal.window.thinking.accessible.name.provider.choices = 제공업체 선택

journal.window.thinking.accessible.name.show.the.last = 표시할 기간

journal.window.thinking.accessible.name.thinking.options = 생각 옵션

journal.window.thinking.accessible.name.thoughts.per.hour.chart.use.the = 시간당 생각 차트입니다. 화살표 키로 각 막대를 읽으세요.

journal.window.thinking.brain.action.local.setup = 로컬 설정 열기

journal.window.thinking.brain.action.open.thinking = 생각 페이지 열기

journal.window.thinking.brain.age.d = { $age }일

journal.window.thinking.brain.age.h = { $age }시간

journal.window.thinking.brain.age.m = { $age }분

journal.window.thinking.brain.age.s = { $age }초

journal.window.thinking.brain.cant.run.local = 내 저널이 있는 컴퓨터에서는 로컬 생각을 실행할 수 없습니다

journal.window.thinking.brain.register.mismatch = 서비스의 측정값{ $slot1 }{ $register }{ $slot2 }항목이 공개된 값과 일치하지 않습니다

journal.window.thinking.brain.unsupported = 기밀 컴퓨팅은 아직 windows에서 사용할 수 없습니다

journal.window.thinking.budget.choice.tokens = 토큰 { $token_budget }개

journal.window.thinking.budget.endpoint.current = 생각할 여유 { $token_budget }

journal.window.thinking.budget.key.current = 생각 한도 { $token_budget }

journal.window.thinking.button.label.cancel = 취소

journal.window.thinking.button.label.check.again = 다시 확인

journal.window.thinking.button.label.check.setup = 설정 확인 →

journal.window.thinking.button.label.check.this.key = 이 키 확인 →

journal.window.thinking.button.label.choose.claude = Claude 선택

journal.window.thinking.button.label.choose.gemini = Gemini 선택

journal.window.thinking.button.label.choose.gpt = GPT 선택

journal.window.thinking.button.label.clear.endpoint = 엔드포인트 지우기

journal.window.thinking.button.label.clear.key = 키 삭제

journal.window.thinking.button.label.close = 닫기

journal.window.thinking.button.label.days = 7일

journal.window.thinking.button.label.days.variant2 = 30일

journal.window.thinking.button.label.hours = 24시간

journal.window.thinking.button.label.instructions = 지침

journal.window.thinking.button.label.output = 출력

journal.window.thinking.button.label.run.log = 실행 로그

journal.window.thinking.button.label.runs = 실행

journal.window.thinking.button.label.save.endpoint = 엔드포인트 저장

journal.window.thinking.button.label.setup = 설정

journal.window.thinking.button.label.thinking = ‹ 생각

journal.window.thinking.button.label.thoughts.per.hour = 시간당 생각

journal.window.thinking.button.label.try.again = 다시 시도

journal.window.thinking.button.label.try.starting.local.again = 로컬 시작 다시 시도

journal.window.thinking.button.label.turn.on.local = 로컬 켜기

journal.window.thinking.byo.clear.key.confirm.action = 키 삭제

journal.window.thinking.byo.clear.key.confirm.body = 저장된 { $provider } 키를 내 저널에서 영구 삭제하고, 키를 추가하거나 다른 설정을 선택할 때까지 새로 하는 생각을 일시 중지합니다. 이미 내 저널에 있는 것은 모두 그대로 남으며, { $provider }에서 키가 폐기되지는 않습니다.

journal.window.thinking.byo.clear.key.confirm.cancel = 키 유지

journal.window.thinking.byo.clear.key.confirm.title = { $provider } 키를 삭제하시겠습니까?

journal.window.thinking.chatgpt.account.signed.in = ChatGPT에 로그인됨: { $account_email }

journal.window.thinking.chatgpt.model.lightness = 평소의 저널 요약에는 더 작고 빠른 모델로도 충분하며, 사용 한도를 더 오래 쓸 수 있습니다. 모델이 더 오래 생각하게 하는 조정 옵션은 기본적으로 꺼져 있습니다.

journal.window.thinking.chatgpt.signout.confirm.action = 로그아웃

journal.window.thinking.chatgpt.signout.confirm.body = 다시 로그인하거나 다른 설정을 선택할 때까지 생각을 일시 중지합니다. ChatGPT 연결은 다시 로그인할 수 있는 상태로 유지되며, 이미 내 저널에 있는 것은 모두 그대로 남습니다.

journal.window.thinking.chatgpt.signout.confirm.cancel = 로그인 유지

journal.window.thinking.chatgpt.signout.confirm.title = ChatGPT에서 로그아웃하시겠습니까?

journal.window.thinking.chatgpt.store.unavailable = 지금은 내 저널이 ChatGPT 로그인 정보를 열 수 없습니다. 이 페이지를 새로 고쳐 다시 시도하세요. 계속되면 linux의 키 모음처럼 내 저널이 있는 컴퓨터의 키 저장소가 실행 중이고 잠금 해제되어 있는지 확인하세요.

journal.window.thinking.chatgpt.training = 개인용 ChatGPT 요금제에서는 OpenAI가 내 저널이 보내는 내용을 자사 AI 학습에 사용할 수 있습니다. { $controls_start }ChatGPT의 데이터 제어{ $controls_end }에서 "모두를 위한 모델 개선"을 끌 수 있지만, OpenAI는 이 설정이 이런 앱에도 적용되는지 밝히지 않습니다.

journal.window.thinking.chatgpt.unlink.confirm.action = 계정 연결 해제

journal.window.thinking.chatgpt.unlink.confirm.body = 생각을 일시 중지하고 ChatGPT 계정 연결을 곧바로 해제합니다. 다시 로그인하기 전에 중단해도 마찬가지입니다. 다시 로그인할 수 있도록 연결을 유지하려면 대신 "로그아웃"을 사용하세요.

journal.window.thinking.chatgpt.unlink.confirm.body.inactive = ChatGPT 계정 연결을 곧바로 해제합니다. 다시 로그인하기 전에 중단해도 마찬가지입니다. 다시 로그인할 수 있도록 연결을 유지하려면 대신 "로그아웃"을 사용하세요.

journal.window.thinking.chatgpt.unlink.confirm.body.signed.out = ChatGPT 계정 연결을 곧바로 해제합니다. 다시 로그인하기 전에 중단해도 마찬가지입니다.

journal.window.thinking.chatgpt.unlink.confirm.cancel = 연결 유지

journal.window.thinking.chatgpt.unlink.confirm.title = 이 ChatGPT 계정의 연결을 해제하시겠습니까?

journal.window.thinking.column.heading.hour = 시간

journal.window.thinking.column.heading.older.days = 이전 날짜

journal.window.thinking.column.heading.recent.days = 최근 날짜

journal.window.thinking.column.heading.thoughts = 생각

journal.window.thinking.confidential.attestation.checked = 기밀 컴퓨팅 준비됨 · 연결 확인: { $checked_at }

journal.window.thinking.confidential.attestation.failed.detail.legacy = { $attestation_detail }

journal.window.thinking.confidential.off.body.chatgpt.local.speech = 새로 하는 생각은 다시 내 ChatGPT 계정을 사용하고, 오디오 전사는 로컬 음성 인식을 사용할 수 있으면 다시 내 저널이 있는 컴퓨터에서 처리합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.chatgpt.no.speech = 새로 하는 생각은 다시 내 ChatGPT 계정을 사용합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.chatgpt.pause.speech = 새로 하는 생각은 다시 내 ChatGPT 계정을 사용하고, 오디오 전사는 기밀 컴퓨팅이 다시 켜지거나 로컬 음성 인식을 사용할 수 있을 때까지 일시 중지됩니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.dynamic.chatgpt = 새로 하는 생각은 다시 내 ChatGPT 계정을 사용합니다. { $speech_clause } 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.dynamic.endpoint = 새로 하는 생각은 다시 맞춤 엔드포인트를 사용합니다. { $speech_clause } 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.dynamic.key = 새로 하는 생각은 다시 내 { $provider } 키를 사용합니다. { $speech_clause } 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.dynamic.local = 새로 하는 생각은 다시 로컬 모델을 사용합니다. { $speech_clause } 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.dynamic.pause = 새로 하는 생각은 다른 생각 방식을 선택할 때까지 일시 중지됩니다. { $speech_clause } 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.endpoint.local.speech = 새로 하는 생각은 다시 맞춤 엔드포인트를 사용하고, 오디오 전사는 로컬 음성 인식을 사용할 수 있으면 다시 내 저널이 있는 컴퓨터에서 처리합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.endpoint.no.speech = 새로 하는 생각은 다시 맞춤 엔드포인트를 사용합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.endpoint.pause.speech = 새로 하는 생각은 다시 맞춤 엔드포인트를 사용하고, 오디오 전사는 기밀 컴퓨팅이 다시 켜지거나 로컬 음성 인식을 사용할 수 있을 때까지 일시 중지됩니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.key.local.speech = 새로 하는 생각은 다시 내 { $provider } 키를 사용하고, 오디오 전사는 로컬 음성 인식을 사용할 수 있으면 다시 내 저널이 있는 컴퓨터에서 처리합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.key.no.speech = 새로 하는 생각은 다시 내 { $provider } 키를 사용합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.key.pause.speech = 새로 하는 생각은 다시 내 { $provider } 키를 사용하고, 오디오 전사는 기밀 컴퓨팅이 다시 켜지거나 로컬 음성 인식을 사용할 수 있을 때까지 일시 중지됩니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.local.local.speech = 새로 하는 생각은 다시 로컬 모델을 사용하고, 오디오 전사는 로컬 음성 인식을 사용할 수 있으면 다시 내 저널이 있는 컴퓨터에서 처리합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.local.no.speech = 새로 하는 생각은 다시 로컬 모델을 사용합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.local.pause.speech = 새로 하는 생각은 다시 로컬 모델을 사용하고, 오디오 전사는 기밀 컴퓨팅이 다시 켜지거나 로컬 음성 인식을 사용할 수 있을 때까지 일시 중지됩니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.pause.local.speech = 새로 하는 생각은 다른 생각 방식을 선택할 때까지 일시 중지되고, 오디오 전사는 로컬 음성 인식을 사용할 수 있으면 다시 내 저널이 있는 컴퓨터에서 처리합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.pause.no.speech = 새로 하는 생각은 다른 생각 방식을 선택할 때까지 일시 중지됩니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.body.pause.pause.speech = 새로 하는 생각은 모델을 선택하거나 기밀 컴퓨팅을 다시 켤 때까지 일시 중지되고, 오디오 전사는 기밀 컴퓨팅이 다시 켜지거나 로컬 음성 인식을 사용할 수 있을 때까지 일시 중지됩니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다. 여기서 꺼도 서비스 포털에서는 아무것도 바뀌지 않습니다.

journal.window.thinking.confidential.off.confirm.action.endpoint = 끄고 맞춤 엔드포인트 사용

journal.window.thinking.confidential.off.confirm.action.local = 끄고 로컬 모델 사용

journal.window.thinking.confidential.off.confirm.action.pause = 끄고 생각 일시 중지

journal.window.thinking.confidential.off.confirm.action.provider = 끄고 { $provider } 사용

journal.window.thinking.confidential.off.confirm.keep = 계속 켜 두기

journal.window.thinking.confidential.off.confirm.title = 기밀 컴퓨팅을 끄시겠습니까?

journal.window.thinking.confidential.off.receipt.chatgpt = 기밀 컴퓨팅이 꺼졌습니다. 새로 하는 생각은 내 ChatGPT 계정을 사용합니다.

journal.window.thinking.confidential.off.receipt.endpoint = 기밀 컴퓨팅이 꺼졌습니다. 새로 하는 생각은 맞춤 엔드포인트를 사용합니다.

journal.window.thinking.confidential.off.receipt.key = 기밀 컴퓨팅이 꺼졌습니다. 새로 하는 생각은 내 { $provider } 키를 사용합니다.

journal.window.thinking.confidential.off.receipt.local = 기밀 컴퓨팅이 꺼졌습니다. 새로 하는 생각은 로컬 모델을 사용합니다.

journal.window.thinking.confidential.off.receipt.pause = 기밀 컴퓨팅이 꺼졌습니다. 모델을 선택할 때까지 생각이 일시 중지됩니다.

journal.window.thinking.confidential.off.speech.clause.manual = 전사 설정에서 { $language } 음성 인식 파일을 설치할 때까지 { $language } 전사가 대기합니다.

journal.window.thinking.confidential.off.speech.clause.metered = 내 저널이 있는 컴퓨터가 데이터 통신 연결을 사용하는 동안에는 { $language } 전사가 대기합니다. 전사 설정에서 다운로드를 시작할 수도 있습니다.

journal.window.thinking.confidential.off.speech.clause.needs.setup = 전사 설정에서 { $language } 음성 인식 설정을 마칠 때까지, { $language } 언어로 설정된 녹음 파일은 대기합니다.

journal.window.thinking.confidential.off.speech.clause.ready = 오디오 전사는 다시 내 저널이 있는 컴퓨터에서 처리합니다.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor = 오디오 전사는 설치된 { $language } 음성 인식 파일을 사용해 다시 내 저널이 있는 컴퓨터에서 처리합니다.

journal.window.thinking.confidential.off.speech.clause.ready.predecessor.update.failed = 오디오 전사는 설치된 { $language } 음성 인식 파일을 사용해 다시 내 저널이 있는 컴퓨터에서 처리합니다. 업데이트를 완료하지 못했습니다. 업데이트를 다시 시도하려면 전사 설정을 여세요.

journal.window.thinking.confidential.off.speech.clause.suppressed = 이 저널에서 해당 음성 인식 파일이 꺼져 있으므로, { $language } 언어로 설정된 녹음 파일은 대기합니다.

journal.window.thinking.confidential.off.speech.clause.unknown = 내 저널이 있는 컴퓨터에 로컬 { $language } 음성 인식 파일이 준비되어 있는지 확인하지 못했습니다. 확인될 때까지 { $language } 언어로 설정된 녹음 파일이 대기할 수 있습니다.

journal.window.thinking.confidential.off.speech.clause.unknown.generic = 내 저널이 있는 컴퓨터에 로컬 음성 인식 파일이 준비되어 있는지 확인하지 못했습니다. 확인될 때까지 녹음 파일이 대기할 수 있습니다.

journal.window.thinking.confidential.off.speech.clause.unsupported.host = 내 저널이 있는 컴퓨터에서는 { $language } 음성을 로컬로 전사할 수 없으므로, { $language } 언어로 설정된 녹음 파일은 대기합니다.

journal.window.thinking.confidential.off.speech.clause.unsupported.language = { $language } 전사를 사용할 수 없으므로, { $language } 언어로 설정된 녹음 파일은 대기합니다.

journal.window.thinking.confidential.off.speech.clause.will.download.model.only = 오디오 전사는 다시 내 저널이 있는 컴퓨터에서 처리합니다. 대기 중이거나 새로 들어오는 { $language } 녹음 파일을 위해, 그 컴퓨터가 약 { $model_size } 용량의 { $language } 모델 파일과 로컬 음성 인식 보조 프로그램을 다운로드합니다.

journal.window.thinking.confidential.off.speech.clause.will.download.total = 오디오 전사는 다시 내 저널이 있는 컴퓨터에서 처리합니다. 대기 중이거나 새로 들어오는 { $language } 녹음 파일을 위해, 그 컴퓨터가 약 { $total_size } 용량의 { $language } 음성 인식 파일을 다운로드합니다.

journal.window.thinking.confidential.off.speech.clause.will.use.installed = 오디오 전사는 다시 내 저널이 있는 컴퓨터에서 처리합니다. { $language } 음성에는 그곳에 이미 있는 음성 인식 파일을 사용하며, 추가 다운로드는 없습니다.

journal.window.thinking.confidential.open.portal = 서비스 포털 열기

journal.window.thinking.confidential.setup.status.heading = 상태

journal.window.thinking.confidential.setup.trust.heading = 내 데이터를 다루는 방식

journal.window.thinking.confidential.status.unreachable = 연결할 수 없음

journal.window.thinking.copy.a.chatgpt.usage.limit.was.reached = ChatGPT 사용 한도에 도달했습니다. ChatGPT 설정에서 사용량과 앱 제한을 확인하세요.

journal.window.thinking.copy.a.model.is.running.on.your = 내 저널이 있는 컴퓨터에서 모델이 실행 중입니다.

journal.window.thinking.copy.a.model.on.your.device = 내 기기에 있는 모델

journal.window.thinking.copy.a.provider = 제공업체

journal.window.thinking.copy.a.saved.key = 저장된 키

journal.window.thinking.copy.active = 활성

journal.window.thinking.copy.another.sign.in.finished.first = 다른 로그인이 먼저 끝났습니다.

journal.window.thinking.copy.any.openai.compatible.url.your.server = OpenAI와 호환되는 모든 URL. 내 서버, 내 규칙입니다.

journal.window.thinking.copy.available = 사용 가능

journal.window.thinking.copy.bring.your.own.model.sol.pbc = 내 모델을 직접 연결하세요. { $slot1 }는 그 경로에 결코 없습니다. 키나 로그인 정보는 내 저널에 남습니다.

journal.window.thinking.copy.can.t.reach.confidential.processing.right = 지금은 기밀 컴퓨팅에 연결할 수 없습니다. 아무것도 전송되고 있지 않습니다.

journal.window.thinking.copy.can.t.verify = 확인할 수 없음

journal.window.thinking.copy.cancel = 취소

journal.window.thinking.copy.changing = 변경 중

journal.window.thinking.copy.chatgpt.no.longer.accepts.this.journal = ChatGPT가 더 이상 이 저널의 로그인 정보를 받아들이지 않습니다. ChatGPT로 처음부터 다시 시작하세요.

journal.window.thinking.copy.chatgpt.opened.in.a.new.tab = ChatGPT로 로그인하세요. 로그인하면 이 페이지가 저절로 다음으로 넘어갑니다.

journal.window.thinking.copy.check = 확인

journal.window.thinking.copy.check.again = 다시 확인

journal.window.thinking.copy.check.again.before.changing.local.setup = 로컬 설정을 변경하기 전에 다시 확인하세요.

journal.window.thinking.copy.check.this.key = 이 키 확인 →

journal.window.thinking.copy.checking = 확인 중

journal.window.thinking.copy.checking.local.setup = 로컬 설정 확인 중

journal.window.thinking.copy.checking.the.hardware = 하드웨어 확인 중…

journal.window.thinking.copy.checking.the.model.before.using.it = 모델을 사용하기 전에 확인하고 있습니다.

journal.window.thinking.copy.checking.the.selected.model.and.your = 선택한 모델과 내 저널이 있는 컴퓨터를 확인하고 있습니다.

journal.window.thinking.copy.claude.key = Claude 키

journal.window.thinking.copy.clear.key = 키 삭제

journal.window.thinking.copy.confidential.processing = 기밀 컴퓨팅

journal.window.thinking.copy.confidential.processing.is.available = 기밀 컴퓨팅을 사용할 수 있습니다.

journal.window.thinking.copy.confidential.processing.isn.t.active.for = 내 로그인 등록에서 기밀 컴퓨팅이 더 이상 활성 상태가 아니므로 내 저널은 기밀 컴퓨팅으로 생각 작업을 보내지 않습니다. 다시 이용하는 방법은 서비스 포털에 나와 있습니다. 이용 권한이 복구되면 내 저널이 자동으로 사용을 재개합니다.

journal.window.thinking.copy.confidential.processing.isn.t.on.yet = 기밀 컴퓨팅이 아직 켜지지 않았습니다. 서비스 포털에서 켜기를 마치면, 내 저널이 아직 기다리는 동안에는 저절로 완료합니다.

journal.window.thinking.copy.continue.with.chatgpt = ChatGPT로 계속

journal.window.thinking.copy.correct.the.local.file.access.problem = 로컬 파일 접근 문제를 해결한 다음 다시 확인하세요.

journal.window.thinking.copy.couldn.t.check = 확인하지 못함

journal.window.thinking.copy.couldn.t.check.gpu.memory = GPU 메모리를 확인하지 못했습니다

journal.window.thinking.copy.couldn.t.check.gpu.memory.on = 내 저널이 있는 컴퓨터의 GPU 메모리를 확인하지 못했습니다.

journal.window.thinking.copy.couldn.t.check.local.setup = 로컬 설정을 확인하지 못했습니다

journal.window.thinking.copy.couldn.t.check.your.chatgpt.sign = ChatGPT 로그인 정보를 확인하지 못했습니다. 다시 확인하려면 이 페이지를 새로 고치세요.

journal.window.thinking.copy.couldn.t.confirm.that.local.processing = 로컬 처리가 중지되었는지 확인하지 못했습니다. 계속 안전하게 확인합니다.

journal.window.thinking.copy.couldn.t.find.a.supported.gpu = 로컬 생각을 지원하는 GPU를 찾지 못했습니다.

journal.window.thinking.copy.couldn.t.finish = 완료하지 못함

journal.window.thinking.copy.couldn.t.finish.the.download.for = 로컬 생각에 필요한 다운로드를 완료하지 못했습니다. 다시 시도하세요.

journal.window.thinking.copy.couldn.t.load.your.chatgpt.models = ChatGPT 모델을 불러오지 못했습니다. 다시 시도하려면 이 페이지를 새로 고치세요.

journal.window.thinking.copy.couldn.t.reach.the.endpoint = 엔드포인트에 연결하지 못했습니다

journal.window.thinking.copy.couldn.t.reach.your.journal.just = 방금 내 저널에 연결하지 못했습니다. 계속 확인하는 중…

journal.window.thinking.copy.couldn.t.read.gpu.memory.on = 내 저널이 있는 컴퓨터의 GPU 메모리를 읽지 못했습니다. 잠시 뒤에 다시 확인해 보세요.

journal.window.thinking.copy.couldn.t.refresh.the.local.status = 로컬 상태 확인을 새로 고치지 못했습니다. 확인 결과가 돌아올 때까지 대체 프로세스를 시작하지 않습니다.

journal.window.thinking.copy.couldn.t.save.that.choice.try = 그 선택을 저장하지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.thinking.copy.couldn.t.sign.out.of.chatgpt = ChatGPT에서 로그아웃하지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.thinking.copy.couldn.t.start.signing.in.try = 로그인을 시작하지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.thinking.copy.couldn.t.tell.why.local.setup = 로컬 설정이 중지된 이유를 알아내지 못했습니다. 자세한 내용은 진단 콘솔에서 확인하세요.

journal.window.thinking.copy.couldn.t.verify.the.service.nothing = 서비스를 검증하지 못했습니다. 아무것도 전송되고 있지 않습니다.

journal.window.thinking.copy.default = 기본값

journal.window.thinking.copy.downloading = 다운로드 중

journal.window.thinking.copy.finish.signing.in = 로그인 마치기

journal.window.thinking.copy.finish.signing.in.with.chatgpt = ChatGPT로 로그인을 마치세요

journal.window.thinking.copy.finish.turning.it.on.in.your = 브라우저에서 켜기를 마치세요

journal.window.thinking.copy.finishing.the.local.change = 로컬 변경을 마무리하는 중

journal.window.thinking.copy.gemini.key = Gemini 키

journal.window.thinking.copy.get.a.key = 키 받기 ↗

journal.window.thinking.copy.gpt.key = GPT 키

journal.window.thinking.copy.holding = 보류 중

journal.window.thinking.copy.how.it.works = 작동 방식

journal.window.thinking.copy.if.it.keeps.failing.start.over = 계속 실패하면 ChatGPT로 처음부터 다시 시작하세요.

journal.window.thinking.copy.install = 설치

journal.window.thinking.copy.install.local.model = 로컬 모델 설치

journal.window.thinking.copy.installation.cancelled = 설치 취소됨

journal.window.thinking.copy.installation.stopped = 설치 중지됨

journal.window.thinking.copy.installing = 설치 중

journal.window.thinking.copy.it.didn.t.accept.the.key = 키를 받아들이지 않았습니다

journal.window.thinking.copy.it.didn.t.answer.in.time = 제시간에 응답하지 않았습니다

journal.window.thinking.copy.it.rejected.the.request = 요청을 거부했습니다

journal.window.thinking.copy.it.sent.back.nothing.usable = 쓸 수 있는 응답을 보내지 않았습니다

journal.window.thinking.copy.it.will.start.when.your.journal = 내 저널이 있는 컴퓨터가 준비되면 시작합니다.

journal.window.thinking.copy.leave.room.for.the.model.to = 모델이 생각할 여유 두기

journal.window.thinking.copy.let.the.model.think.longer.before = 모델이 답하기 전에 더 오래 생각하게 하기

journal.window.thinking.copy.loading = 불러오는 중...

journal.window.thinking.copy.local = 로컬

journal.window.thinking.copy.local.couldn.t.finish.changing.state = 로컬 상태 변경을 완료하지 못했습니다

journal.window.thinking.copy.local.setup.didn.t.finish = 로컬 설정이 끝나지 않았습니다

journal.window.thinking.copy.local.setup.stopped.before.it.finished = 로컬 설정이 끝나기 전에 중지되었습니다.

journal.window.thinking.copy.local.status.can.t.be.confirmed = 로컬 상태를 확인할 수 없습니다

journal.window.thinking.copy.local.status.can.t.be.read = 로컬 상태를 읽을 수 없습니다

journal.window.thinking.copy.local.status.couldn.t.be.refreshed = 로컬 상태를 새로 고치지 못했습니다

journal.window.thinking.copy.local.thinking.couldn.t.start = 로컬 생각을 시작하지 못했습니다

journal.window.thinking.copy.local.thinking.is.ready = 로컬 생각이 준비되었습니다

journal.window.thinking.copy.local.thinking.is.recovering = 로컬 생각을 복구하고 있습니다

journal.window.thinking.copy.local.thinking.is.still.running = 로컬 생각이 아직 실행 중입니다

journal.window.thinking.copy.local.thinking.is.waiting = 로컬 생각이 대기 중입니다

journal.window.thinking.copy.local.thinking.needs.a.compatible.gpu = 로컬 생각에는 GPU 메모리가 6 GB 이상인 호환 GPU가 필요합니다.

journal.window.thinking.copy.local.thinking.needs.supported.hardware.where = 로컬 생각에는 내 저널이 있는 곳에 지원되는 하드웨어가 필요합니다.

journal.window.thinking.copy.local.thinking.ran.out.of.memory = 로컬 생각에 쓸 메모리가 부족해졌습니다

journal.window.thinking.copy.local.thinking.will.stay.in.your = 설정이 끝나면 로컬 생각은 내 저널 안에 머뭅니다.

journal.window.thinking.copy.local.variant2 = 로컬

journal.window.thinking.copy.manage.chatgpt = ChatGPT 관리

journal.window.thinking.copy.manage.usage = 사용량 관리

journal.window.thinking.copy.manage.usage.variant2 = 사용량 관리 ↗

journal.window.thinking.copy.model.id = 모델 ID

journal.window.thinking.copy.needs.attention = 확인 필요

journal.window.thinking.copy.no.content.is.retained.no.human = 보존되는 내용 없음 · 검토하는 사람 없음 · 학습에 사용되는 것 없음

journal.window.thinking.copy.not.on.your.journal.s.computer = 내 저널이 있는 컴퓨터가 아닙니까?

journal.window.thinking.copy.not.ready = 준비되지 않음

journal.window.thinking.copy.not.thinking.yet = 아직 생각하지 않음

journal.window.thinking.copy.now = 지금

journal.window.thinking.copy.on = 켜짐

journal.window.thinking.copy.on.needs.a.check = 켜짐, 점검 필요

journal.window.thinking.copy.open.the.chatgpt.tab.again = ChatGPT 다시 열기

journal.window.thinking.copy.open.the.services.portal = 서비스 포털 열기

journal.window.thinking.copy.openai.will.see.the.parts.of = 내 저널에서 처리에 사용하는 부분을 OpenAI가 보게 됩니다.

journal.window.thinking.copy.opening.your.browser.to.confirm = 확인을 위해 브라우저를 여는 중…

journal.window.thinking.copy.operated.by.sol.pbc = { $slot1 }가 운영함

journal.window.thinking.copy.pair.a.device = 기기 페어링

journal.window.thinking.copy.pick.a.model.first = 먼저 모델을 선택하세요.

journal.window.thinking.copy.pick.another.provider = 다른 제공업체 선택

journal.window.thinking.copy.pick.your.provider = 제공업체 선택

journal.window.thinking.copy.point.processing.at.your.own.endpoint = 내 엔드포인트에서 처리하도록 지정

journal.window.thinking.copy.processing.checks.the.endpoint.works.before = 처리에 사용하기 전에 엔드포인트가 작동하는지 확인합니다. 연결할 수 없으면 화면에 표시됩니다. 말없이 다른 누구에게 넘기는 일은 결코 없습니다.

journal.window.thinking.copy.processing.runs.at.the.endpoint.you = 처리는 직접 설정한 엔드포인트에서 실행됩니다. 내 서버, 내 규칙입니다

journal.window.thinking.copy.processing.with = 처리 방식

journal.window.thinking.copy.recovering = 복구 중

journal.window.thinking.copy.refresh = 새로 고침

journal.window.thinking.copy.remember.this.model = 이 모델 기억

journal.window.thinking.copy.resolving = 확인 중

journal.window.thinking.copy.retrying = 다시 시도 중

journal.window.thinking.copy.runs.right.on.your.journal.s = 내 저널이 있는 바로 그 컴퓨터에서 실행됩니다. 처리하기 위해 컴퓨터 밖으로 나가는 것은 없습니다

journal.window.thinking.copy.save.key = 키 저장

journal.window.thinking.copy.saved = 저장됨

journal.window.thinking.copy.setting.up = 설정 중

journal.window.thinking.copy.sign.in.didn.t.finish.continue = 로그인이 끝나지 않았습니다. 다시 시도하려면 ChatGPT로 계속하세요.

journal.window.thinking.copy.sign.in.didn.t.finish.in = 로그인이 제시간에 끝나지 않았습니다. 다시 시도하려면 ChatGPT로 계속하세요.

journal.window.thinking.copy.sign.in.finished.but.chatgpt.usage = 로그인은 끝났지만 solstone에 ChatGPT 사용이 허용되지 않았습니다. 다시 ChatGPT로 계속하고, ChatGPT가 물으면 허용하세요.

journal.window.thinking.copy.sign.in.was.stopped.in.chatgpt = ChatGPT에서 로그인이 중지되었습니다. 다시 시도하려면 ChatGPT로 계속하세요.

journal.window.thinking.copy.sign.out = 로그아웃

journal.window.thinking.copy.signed.in = 로그인됨

journal.window.thinking.copy.signed.in.to.chatgpt = ChatGPT에 로그인됨

journal.window.thinking.copy.signed.out.of.chatgpt.continue.with = ChatGPT에서 로그아웃되었습니다. 다시 로그인하려면 ChatGPT로 계속하세요.

journal.window.thinking.copy.signed.out.of.chatgpt.sign.in = ChatGPT에서 로그아웃됨 · 로그인 →

journal.window.thinking.copy.signed.out.on.this.journal.to = 이 저널에서 로그아웃되었습니다. 마무리하려면 ChatGPT 설정에서 solstone 연결을 끊으세요.

journal.window.thinking.copy.sol.pbc.runs.the.model.itself = { $slot1 }가 Microsoft Azure의 기밀 컴퓨팅 GPU에서 모델을 직접 실행합니다. 하드웨어 경계는 처리되는 내용에 클라우드 호스트가 접근하지 못하게 합니다. 그 경로에 제3자 AI 제공업체는 없습니다.

journal.window.thinking.copy.some.files.needed.for.local.thinking = 로컬 생각에 필요한 파일 일부가 없습니다. 저널을 업데이트하고 설정을 다시 시도하세요.

journal.window.thinking.copy.some.files.needed.for.local.thinking.variant2 = 로컬 생각에 필요한 파일 일부를 검증하지 못했습니다. 저널을 업데이트하고 설정을 다시 시도하세요.

journal.window.thinking.copy.something.went.wrong = 문제가 발생했습니다

journal.window.thinking.copy.speech.becomes.text.on.your.device = 음성은 내 기기에서 텍스트로 변환됩니다. 오디오는 기기를 떠나지 않습니다.

journal.window.thinking.copy.start.over.with.chatgpt = ChatGPT로 처음부터 다시 시작

journal.window.thinking.copy.starting = 시작 중

journal.window.thinking.copy.starting.a.new.recovery.attempt = 새로운 복구 시도를 시작하고 있습니다.

journal.window.thinking.copy.starting.it.again.shortly = 곧 다시 시작합니다.

journal.window.thinking.copy.starting.local.thinking = 로컬 생각을 시작하는 중

journal.window.thinking.copy.switch = 전환

journal.window.thinking.copy.switch.how.processing.runs = 처리 방식을 전환하시겠습니까?

journal.window.thinking.copy.switch.to = 전환할 방식

journal.window.thinking.copy.terms = 약관 ↗

journal.window.thinking.copy.that.address.isn.t.from.this = 이번 로그인에서 나온 주소가 아니거나 일부가 잘렸습니다. 마지막 페이지의 전체 주소를 붙여넣으세요.

journal.window.thinking.copy.that.page.s.address = 그 페이지의 주소

journal.window.thinking.copy.that.s.a.different.chatgpt.account = 이전에 로그인한 계정과 다른 ChatGPT 계정입니다. 계정을 변경하려면 ChatGPT로 처음부터 다시 시작하세요.

journal.window.thinking.copy.the.downloaded.files.couldn.t.be = 다운로드한 파일을 검증하지 못했습니다. 설정을 다시 시도하세요.

journal.window.thinking.copy.the.gpu.didn.t.have.enough = GPU에 로컬 모델을 시작할 만큼 사용 가능한 메모리가 없었습니다.

journal.window.thinking.copy.the.key.stays.in.your.journal = 키는 내 저널에 남습니다. { $slot1 }는 키를 결코 설정하지도, 보지도 않습니다. 한 번만 붙여넣으면 처리할 때 여기에 있는 키를 사용합니다.

journal.window.thinking.copy.the.local.model.stopped.before.it = 로컬 모델이 준비되기 전에 중지되었습니다.

journal.window.thinking.copy.the.selected.gpu.has.less.than = 선택한 GPU의 GPU 메모리가 로컬 생각에 필요한 6 GB보다 적습니다.

journal.window.thinking.copy.the.selected.gpu.needs.more.memory = 선택한 GPU에 더 많은 메모리가 필요합니다

journal.window.thinking.copy.the.services.portal.no.longer.recognizes = 서비스 포털이 더 이상 이 저널을 기밀 컴퓨팅용으로 인식하지 않습니다. 기밀 컴퓨팅을 껐다가 다시 켜세요.

journal.window.thinking.copy.there.isn.t.enough.free.disk = 로컬 생각에 필요한 디스크 공간이 부족합니다. 공간을 확보한 다음 다시 시도하세요.

journal.window.thinking.copy.these.are.the.models.your.chatgpt = 내 ChatGPT 계정이 제공하는 모델입니다. 선택한 모델은 언제든 변경할 수 있습니다.

journal.window.thinking.copy.they.all.work.the.same.in = solstone에서는 모두 똑같이 작동합니다. 키가 있는 제공업체를 선택하거나 ChatGPT로 로그인하세요.

journal.window.thinking.copy.thinking = 생각

journal.window.thinking.copy.thinking.budget = 생각 한도

journal.window.thinking.copy.thinking.may.improve.results.and.it = 생각을 켜면 결과가 나아질 수 있으며, ChatGPT 사용 한도가 더 빨리 소진될 수 있습니다. 처리는 생각 기능을 켜지 않아도 잘 작동하도록 조정되어 있습니다.

journal.window.thinking.copy.thinking.may.improve.results.and.it.variant2 = 생각을 켜면 결과가 나아질 수 있으며, 제공업체 요금이 더 듭니다. 처리는 생각 기능을 켜지 않아도 잘 작동하도록 조정되어 있습니다.

journal.window.thinking.copy.thinking.room = 생각할 여유

journal.window.thinking.copy.thinking.works.on.what.goes.into = 생각은 내 저널에 들어오는 내용을 다루는데, 내용을 추가할 기기가 아직 페어링되지 않았습니다.

journal.window.thinking.copy.this.chatgpt.account.can.t.be = 이 ChatGPT 계정은 처리에 사용할 수 없습니다. ChatGPT로 처음부터 다시 시작해 다른 계정을 사용하거나, 다른 제공업체를 선택하세요.

journal.window.thinking.copy.this.local.model.isn.t.supported = 내 저널이 있는 컴퓨터는 이 로컬 모델을 지원하지 않습니다.

journal.window.thinking.copy.transcribe.audio.on.the.service = 서비스에서 오디오 전사

journal.window.thinking.copy.transcription.is.waiting.nothing.is.sent = 전사가 대기 중입니다. 내 저널이 서비스를 검증할 때까지 아무것도 전송되지 않습니다. 오디오는 내 기기에 남아 있다가, 검증을 통과한 뒤에 전사됩니다.

journal.window.thinking.copy.try.checking.again.in.a.moment = 잠시 뒤에 다시 확인해 보세요.

journal.window.thinking.copy.try.setup.again = 설정 다시 시도

journal.window.thinking.copy.try.starting.local.again = 로컬 시작 다시 시도

journal.window.thinking.copy.trying.local.thinking.again = 로컬 생각을 다시 시도하는 중

journal.window.thinking.copy.tuning = 조정

journal.window.thinking.copy.turn.it.off.any.time.it = 언제든 끌 수 있습니다. 다음에 말하는 내용부터 적용됩니다.

journal.window.thinking.copy.turn.off = 끄기

journal.window.thinking.copy.turn.on.confidential.processing = 기밀 컴퓨팅 켜기 →

journal.window.thinking.copy.turning.it.on.didn.t.finish = 켜기가 끝나지 않아 기밀 컴퓨팅이 켜져 있지 않습니다. 처음부터 다시 하려면 다시 켜세요.

journal.window.thinking.copy.unavailable = 사용할 수 없음

journal.window.thinking.copy.usage.limit.reached = 사용 한도에 도달함

journal.window.thinking.copy.use.a.different.key = 다른 키 사용

journal.window.thinking.copy.use.this.lane = 이 방식 사용

journal.window.thinking.copy.use.this.model = 이 모델 사용

journal.window.thinking.copy.use.your.chatgpt.plan.you.sign = 내 ChatGPT 요금제를 사용하세요. ChatGPT로 로그인하므로 붙여넣을 키가 없습니다.

journal.window.thinking.copy.using.chatgpt.manage = ChatGPT 사용 중 · 관리 →

journal.window.thinking.copy.using.chatgpt.plan = ChatGPT 요금제 사용 중

journal.window.thinking.copy.validating = 유효성 검사 중...

journal.window.thinking.copy.verifying = 검증 중

journal.window.thinking.copy.waiting = 대기 중

journal.window.thinking.copy.waiting.for.chatgpt = ChatGPT를 기다리는 중…

journal.window.thinking.copy.waiting.for.current.local.work.to = 현재 로컬 작업이 끝나기를 기다리고 있습니다.

journal.window.thinking.copy.waiting.on = 기다리는 중

journal.window.thinking.copy.what.leaves.your.device.the.text = 내 저널이 있는 컴퓨터를 떠나는 것: 모델이 처리하는 데 필요한 텍스트와 이미지, 그리고 전사할 내 오디오. 내 저널 자체는 결코 떠나지 않습니다.

journal.window.thinking.copy.what.leaves.your.device.the.text.variant2 = 내 저널이 있는 컴퓨터를 떠나는 것: 모델이 처리하는 데 필요한 텍스트와 이미지. 내 오디오는 내 저널이 있는 컴퓨터에 남고, 음성은 그곳에서 텍스트로 변환됩니다.

journal.window.thinking.copy.when.you.finish.there.the.last = 그곳에서 마치면 마지막 페이지에 연결할 수 없다고 나옵니다. 예상된 결과입니다. 그 페이지의 전체 주소를 복사해 여기에 붙여넣으세요.

journal.window.thinking.copy.which.model.should.processing.use = 처리에 어떤 모델을 사용하시겠습니까?

journal.window.thinking.copy.which.model.should.your.key.use = 내 키로 어떤 모델을 사용하시겠습니까?

journal.window.thinking.copy.while.this.is.off.processing.asks = 이 옵션이 꺼져 있는 동안에는 처리할 때 모델에 생각하지 말라고 요청하지만, 그래도 생각하는 모델이 있습니다. 모델이 생각하고 끝까지 마칠 여유를 주려면 켜세요. 처리는 생각 기능을 켜지 않아도 잘 작동하도록 조정되어 있습니다.

journal.window.thinking.copy.you.can.try.setup.again.when = 준비되면 설정을 다시 시도할 수 있습니다.

journal.window.thinking.copy.your.audio.is.transcribed.on.the = 내 오디오는 서비스에서 전사됩니다. 검증된 채널로 전송되고, 처리되며, 보관되지 않습니다. 기밀 컴퓨팅을 사용하는 동안 켜져 있습니다.

journal.window.thinking.copy.your.browser.blocked.the.chatgpt.tab = 브라우저가 ChatGPT 로그인 페이지를 차단했습니다. 이 페이지의 팝업을 허용한 다음 다시 시도하세요.

journal.window.thinking.copy.your.chatgpt.account.no.longer.offers = 내 ChatGPT 계정이 선택한 모델을 더 이상 제공하지 않습니다. 다른 모델을 선택하세요.

journal.window.thinking.copy.your.endpoint = 내 엔드포인트

journal.window.thinking.copy.your.journal.can.t.read.its = 내 저널이 ChatGPT 로그인 정보를 읽을 수 없습니다. ChatGPT로 처음부터 다시 시작하세요.

journal.window.thinking.copy.your.journal.is.here.choose.how = 내 저널은 여기에 있습니다. 아래에서 처리 방식을 선택하세요.

journal.window.thinking.copy.your.journal.must.verify.the.service = 내 저널이 서비스를 검증하기 전에는 아무것도 보내지 않습니다. 검증할 수 없으면 전송하지 않습니다.

journal.window.thinking.copy.your.journal.needs.to.re.check = 내 저널이 전송하기 전에 서비스를 다시 확인해야 합니다.

journal.window.thinking.copy.your.journal.s.computer.can.t = 내 저널이 있는 컴퓨터에서는 이 로컬 모델을 실행할 수 없습니다

journal.window.thinking.copy.your.journal.s.computer.doesn.t = 내 저널이 있는 컴퓨터에 로컬 생각에 필요한 메모리가 부족합니다.

journal.window.thinking.copy.your.journal.was.busy.try.again = 내 저널이 사용 중이었습니다. 잠시 뒤에 다시 시도하세요.

journal.window.thinking.copy.your.journal.was.busy.with.other = 내 저널이 다른 작업을 처리하고 있었습니다

journal.window.thinking.copy.your.own.endpoint = 내 엔드포인트

journal.window.thinking.copy.your.own.model = 내 모델

journal.window.thinking.copy.your.sign.in.doesn.t.have = 내 로그인 등록에는 기밀 컴퓨팅이 포함되어 있지 않습니다. 이용하는 방법은 서비스 포털에 나와 있습니다.

journal.window.thinking.copy.your.sign.in.s.confidential.processing = 내 로그인 등록의 기밀 컴퓨팅은 이미 다른 저널에서 이용 중이며, 저널 하나에서만 이용할 수 있습니다. 여기에서 사용하려면 서비스 포털에서 다른 저널을 분리한 다음, 여기에서 다시 켜세요.

journal.window.thinking.disclosure.label.current.template = 현재 템플릿

journal.window.thinking.disclosure.label.exact.ids = 정확한 ID

journal.window.thinking.disclosure.label.processing.details = 처리 세부 정보

journal.window.thinking.disclosure.label.show.the.numbers = 숫자 보기

journal.window.thinking.endpoint.clear.confirm.action = 엔드포인트 지우기

journal.window.thinking.endpoint.clear.confirm.body = 엔드포인트 설정을 제거하고 생각을 다시 로컬 모델로 전환합니다. 로컬이 설정되어 있지 않으면 생각을 일시 중지합니다. 이미 내 저널에 있는 것은 모두 그대로 남습니다.

journal.window.thinking.endpoint.clear.confirm.cancel = 엔드포인트 유지

journal.window.thinking.endpoint.clear.confirm.title = 맞춤 엔드포인트를 지우시겠습니까?

journal.window.thinking.endpoint.model.image.checking = { $model_name } 모델이 이미지를 읽는지 확인하는 중…

journal.window.thinking.endpoint.model.image.not.read = 엔드포인트를 저장했지만 { $model_name } 모델이 테스트 이미지의 색을 말하지 못했으므로, 화면과 사진 설명이 실패하거나 틀리게 나올 수 있습니다. 이미지를 읽어야 하는 모델이라면 다른 모델로 바꾼 다음 다시 저장하세요.

journal.window.thinking.endpoint.model.image.unchecked = { $reason ->
    [unreachable] 엔드포인트를 저장했습니다. { $model_name } 모델이 이미지를 읽는지 확인하지 못했습니다: 엔드포인트에 연결하지 못했습니다.
    [timeout] 엔드포인트를 저장했습니다. { $model_name } 모델이 이미지를 읽는지 확인하지 못했습니다: 제시간에 응답하지 않았습니다.
    [busy] 엔드포인트를 저장했습니다. { $model_name } 모델이 이미지를 읽는지 확인하지 못했습니다: 내 저널이 다른 작업을 처리하고 있었습니다.
    [key] 엔드포인트를 저장했습니다. { $model_name } 모델이 이미지를 읽는지 확인하지 못했습니다: 키를 받아들이지 않았습니다.
    [rejected] 엔드포인트를 저장했습니다. { $model_name } 모델이 이미지를 읽는지 확인하지 못했습니다: 요청을 거부했습니다.
    [unusable] 엔드포인트를 저장했습니다. { $model_name } 모델이 이미지를 읽는지 확인하지 못했습니다: 쓸 수 있는 응답을 보내지 않았습니다.
   *[other] 엔드포인트를 저장했습니다. { $model_name } 모델이 이미지를 읽는지 확인하지 못했습니다: 문제가 발생했습니다.
}

journal.window.thinking.endpoint.model.image.unchecked.legacy = 엔드포인트를 저장했습니다. { $model_name } 모델이 이미지를 읽는지 확인하지 못했습니다: { $failure_reason }.

journal.window.thinking.endpoint.model.schema.not.followed = 엔드포인트를 저장했지만 { $model_name } 모델이 처리에 필요한 구조화된 형식으로 답하지 않았으므로, 대부분의 처리가 실패합니다. 모든 모델에서 이 형식을 지원하지는 않는 서버도 있습니다. 다른 모델이나 서버로 바꾼 다음 다시 저장하세요.

journal.window.thinking.error.confidential.platform = 내 저널이 있는 곳에서는 아직 기밀 컴퓨팅을 사용할 수 없습니다.

journal.window.thinking.error.generic = 문제가 발생했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.error.save = 그 설정을 저장하지 못했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.error.status.generic = 문제가 발생했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.error.status.save = 그 설정을 저장하지 못했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.error.the.pace.read.stopped.before.it.finished = 페이스 읽기가 끝나기 전에 중지되었습니다

journal.window.thinking.error.thoughts.per.hour.couldn.t.be.read = 시간당 생각을 읽지 못했습니다.

journal.window.thinking.field.label.credential = 자격 증명

journal.window.thinking.field.label.endpoint.url = 엔드포인트 URL

journal.window.thinking.field.label.facet = 패싯

journal.window.thinking.field.label.journal.day = 저널 날짜

journal.window.thinking.field.label.key = 키

journal.window.thinking.field.label.model = 모델

journal.window.thinking.field.label.provider = 제공업체

journal.window.thinking.field.label.served.model = 엔드포인트가 제공하는 모델

journal.window.thinking.glance.byo.model = { $model_name } 사용 중. 직접 추가한 키이며, 내 저널에 남고, 결코 공유되지 않습니다

journal.window.thinking.glance.byo.provider = 내 키 · { $provider_name }

journal.window.thinking.glance.lane.confirmed.elapsed = { $lane_label } · 준비 상태 확인: { $elapsed } 전

journal.window.thinking.glance.lane.details = { $lane_label }: { $failure_detail }

journal.window.thinking.heading.couldn.t.load.thinking.settings = 생각 설정을 불러오지 못했습니다

journal.window.thinking.keys.checking.provider = { $provider_name }에서 내 키를 확인하는 중…

journal.window.thinking.keys.failed.by.reason.v2 = { $reason ->
    [rejected] 이 키는 작동하지 않았습니다: { $provider_name }에서 받아들이지 않았습니다. 다른 키를 붙여넣거나, { $provider_name }에서 문제를 해결한 다음 다시 확인하세요.
    [quota] 이 키는 작동하지 않았습니다: 지금 할당량이 소진되었다고 { $provider_name }에서 알려 왔습니다. 다른 키를 붙여넣거나, { $provider_name }에서 문제를 해결한 다음 다시 확인하세요.
    [network] 이 키는 작동하지 않았습니다: { $provider_name }에 연결하지 못했습니다. 인터넷 연결을 확인하세요. 다른 키를 붙여넣거나, { $provider_name }에서 문제를 해결한 다음 다시 확인하세요.
   *[other] 이 키는 작동하지 않았습니다: { $provider_name } 제공업체를 확인하지 못했습니다. 다른 키를 붙여넣거나, { $provider_name }에서 문제를 해결한 다음 다시 확인하세요.
}

journal.window.thinking.keys.failed.legacy = 이 키는 작동하지 않았습니다: { $failure_reason }. 다른 키를 붙여넣거나, { $provider_name }에서 문제를 해결한 다음 다시 확인하세요.

journal.window.thinking.keys.google.free.use = 무료 Google 키(API 결제를 켜지 않은 키)를 사용하면, Google이 내 저널이 보내는 내용을 자사 제품을 개선하고 AI를 학습시키는 데 사용할 수 있으며, 사람이 그 내용을 읽을 수 있습니다. Google 약관은 개인정보, 기밀 정보, 민감한 정보에 무료 키를 사용하지 말라고 하며, 내 저널에는 이 세 가지가 모두 담겨 있을 수 있습니다. sol pbc는 API 결제를 켤 것을 권합니다. 그러면 내 저널이 보내는 내용을 제품 개선에 사용하지 않는다고 Google은 말합니다. EEA, 스위스, 영국에서는 Google이 무료 키에도 이를 적용합니다.

journal.window.thinking.keys.in.use.manage = { $provider_name } 키 사용 중 · 관리 →

journal.window.thinking.keys.label.provider = 내 { $provider_name } 키

journal.window.thinking.keys.manage.provider = { $provider_name } 키 관리 →

journal.window.thinking.keys.model.absent = { $provider_name }에서는 이 키로 "{ $model_name }" 모델을 제공하지 않습니다. 철자를 확인하거나 다른 모델 ID를 사용해 보세요.

journal.window.thinking.keys.model.checking = 내 키로 { $model_name } 모델을 확인하는 중…

journal.window.thinking.keys.model.failed.by.reason.v2 = { $reason ->
    [rejected] 키는 작동하지만 { $model_name } 모델이 응답하지 않았습니다: { $provider_name }에서 받아들이지 않았습니다.
    [quota] 키는 작동하지만 { $model_name } 모델이 응답하지 않았습니다: 지금 할당량이 소진되었다고 { $provider_name }에서 알려 왔습니다.
    [network] 키는 작동하지만 { $model_name } 모델이 응답하지 않았습니다: { $provider_name }에 연결하지 못했습니다. 인터넷 연결을 확인하세요.
   *[other] 키는 작동하지만 { $model_name } 모델이 응답하지 않았습니다: { $provider_name } 제공업체를 확인하지 못했습니다.
}

journal.window.thinking.keys.model.provider.instructions = 모델 ID를 { $provider_name }의 목록에 있는 그대로 입력하세요. 저장하기 전에 내 저널이 { $provider_name }에서 모델 ID를 확인하며, 언제든 변경할 수 있습니다.

journal.window.thinking.keys.model.restored = { $model_name } 모델을 기억했습니다. 기밀 컴퓨팅은 켜진 상태로 유지됩니다.

journal.window.thinking.keys.model.unresponsive.legacy = 키는 작동하지만 { $model_name } 모델이 응답하지 않았습니다: { $failure_reason }.

journal.window.thinking.keys.openai.endpoint.option = OpenAI API 키를 사용하세요. OpenAI 자체에 연결됩니다. OpenAI와 호환되는 다른 제공업체를 사용하려면 { $endpoint_button } 버튼을 사용하세요.

journal.window.thinking.keys.paste.provider = { $provider_name } 키 붙여넣기

journal.window.thinking.keys.provider.processing.terms = 내 저널에서 처리에 사용하는 부분을 { $provider_name } 제공업체가 보게 되며, 이는 내가 그 업체와 직접 맺은 계약에 따릅니다. { $terms_link }

journal.window.thinking.keys.provider.processing.terms.legacy = 내 저널에서 처리에 사용하는 부분을 { $provider_name } 제공업체가 보게 되며, 이는 내가 그 업체와 직접 맺은 계약에 따릅니다.

journal.window.thinking.keys.reason.network = { $provider_name }에 연결하지 못했습니다. 인터넷 연결을 확인하세요

journal.window.thinking.keys.reason.quota = 지금 할당량이 소진되었다고 { $provider_name }에서 알려 왔습니다

journal.window.thinking.keys.reason.rejected = { $provider_name }에서 받아들이지 않았습니다

journal.window.thinking.keys.reason.unknown = { $provider_name } 제공업체를 확인하지 못했습니다

journal.window.thinking.keys.verified.provider = 내 { $provider_name } 키 작동함, 확인: { $checked_at }

journal.window.thinking.keys.worked.date = 내 { $provider_name } 키가 작동한 날짜: { $checked_at }

journal.window.thinking.keys.worked.undated = 내 { $provider_name } 키가 마지막 확인 때 작동했습니다. 날짜는 알 수 없습니다.

journal.window.thinking.label.thinking.events = 생각 이벤트

journal.window.thinking.label.tool.calls = 도구 호출

journal.window.thinking.lane.attestation.your.journal.must.verify.the.service = 내 저널이 서비스를 검증하기 전에는 아무것도 보내지 않습니다. 검증할 수 없으면 전송하지 않습니다.

journal.window.thinking.lane.check.failed.keep.active = 로컬 설정을 확인하지 못했습니다. { $active_lane } 방식은 계속 사용할 수 있습니다.

journal.window.thinking.lane.claims.no.content.is.retained.no.human = 보존되는 내용 없음 · 검토하는 사람 없음 · 학습에 사용되는 것 없음

journal.window.thinking.lane.current.can.continue = { $active_lane } 방식은 계속 사용할 수 있습니다.

journal.window.thinking.lane.description.model.requests.stay.on.your.journal = 모델 요청은 내 저널이 있는 컴퓨터에 머뭅니다.

journal.window.thinking.lane.description.sol.pbc.runs.the.model.on = { $slot1 }가 기밀 컴퓨팅 GPU에서 모델을 실행합니다.

journal.window.thinking.lane.description.your.journal.sends.model.requests.to = 내 저널은 직접 선택한 제공업체나 엔드포인트로 모델 요청을 보냅니다. 제공업체 키는 내 저널에 남습니다.

journal.window.thinking.lane.early.access.the.services.portal.shows.how.to = 이용하는 방법은 서비스 포털에 나와 있습니다.

journal.window.thinking.lane.egress.when.it.s.on.the.thinking = 기밀 컴퓨팅이 켜져 있으면 생각이 내 기기를 떠납니다. 내 저널 자체는 결코 떠나지 않습니다.

journal.window.thinking.lane.endpoint.check = { $active_lane } 방식의 엔드포인트를 확인한 다음 다시 시도하세요.

journal.window.thinking.lane.fact.byo.computer = 로컬 생각 모델 없음 · 음성은 로컬에 머묾

journal.window.thinking.lane.fact.byo.where = 직접 선택한 제공업체나 엔드포인트

journal.window.thinking.lane.fact.computer.label = 내 저널이 있는 컴퓨터에서

journal.window.thinking.lane.fact.confidential.computer = 로컬 생각 모델 없음

journal.window.thinking.lane.fact.confidential.where = sol pbc가 운영하는 기밀 컴퓨팅 GPU

journal.window.thinking.lane.fact.local.computer = 활성 상태일 때 메모리 수 GB 사용 · 음성은 로컬에 머묾

journal.window.thinking.lane.fact.local.where = 내 저널이 있는 컴퓨터에 머묾

journal.window.thinking.lane.fact.where.label = 생각이 실행되는 곳

journal.window.thinking.lane.heading.confidential.processing = 기밀 컴퓨팅

journal.window.thinking.lane.label.byo.short = 내 모델

journal.window.thinking.lane.label.confidential.processing = 기밀 컴퓨팅

journal.window.thinking.lane.label.local = 로컬

journal.window.thinking.lane.label.your.own.model = 내 모델

journal.window.thinking.lane.languages.confidential = 기밀 컴퓨팅은 같은 모델을 사용하며, 언어별 강점도 같습니다.

journal.window.thinking.lane.languages.local = 로컬 모델은 영어, 스페인어, 프랑스어, 이탈리아어, 중국어를 가장 잘 씁니다. 다른 언어에서는 실수가 더 많고, 태국어와 버마어에서는 틀릴 때가 많습니다. 내 모델에는 나름의 강점이 있습니다.

journal.window.thinking.lane.mechanism.sol.pbc.runs.the.model.itself = { $slot1 }가 Microsoft Azure의 기밀 컴퓨팅 GPU에서 모델을 직접 실행합니다. 하드웨어 경계는 처리되는 내용에 클라우드 호스트가 접근하지 못하게 합니다. 그 경로에 제3자 AI 제공업체는 없습니다.

journal.window.thinking.lane.retry.or.use.active = 다시 시도하거나 { $active_lane } 방식을 사용하세요.

journal.window.thinking.lane.schedule.display = 활동이 적은 시간 · 디스플레이가 잠자기 상태일 때

journal.window.thinking.lane.schedule.paused = 활동이 적은 시간 · 일시 중지됨

journal.window.thinking.lane.schedule.realtime = 즉시 실행

journal.window.thinking.lane.schedule.window = 활동이 적은 시간 · { $start }~{ $end }

journal.window.thinking.lane.sub.on.your.journal.s.computer = 내 저널이 있는 컴퓨터에서

journal.window.thinking.lane.sub.operated.by.sol.pbc = { $slot1 }가 운영함

journal.window.thinking.lane.sub.your.key.or.your.own.endpoint = ChatGPT 요금제, 제공업체 키 또는 엔드포인트

journal.window.thinking.lane.switch.byo = 처리에 내 모델을 사용합니다. { $saved_setup } 설정은 그대로 있습니다.

journal.window.thinking.lane.switch.keep.current = { $current_setup } 계속 사용

journal.window.thinking.lane.switch.local = 처리는 내 저널이 있는 바로 그 컴퓨터에서 실행됩니다. { $current_setup } 설정은 저장된 상태로 남습니다. 언제든 다시 전환할 수 있습니다.

journal.window.thinking.lane.switch.local.from.endpoint = 처리는 내 저널이 있는 바로 그 컴퓨터에서 실행됩니다. 엔드포인트는 저장된 상태로 남습니다. 언제든 다시 전환할 수 있습니다.

journal.window.thinking.lane.unsupported.keep.active = 내 저널이 있는 컴퓨터에 지원되는 GPU가 없어서 로컬 모델이 너무 느려 사용할 수 없습니다. { $active_lane } 방식은 계속 사용할 수 있습니다.

journal.window.thinking.link.label.minimum.requirements = 최소 요구 사항 ↗

journal.window.thinking.local.download.quantity = { $total }{ $slot4 }{ $slot5 } 중{ $slot3 }{ $received }{ $slot1 }{ $slot2 }

journal.window.thinking.local.hardware.gpu.required = 내 저널이 있는 컴퓨터에서는 아직 로컬 모델을 실행할 수 없습니다. 지원되는 GPU가 필요합니다.

journal.window.thinking.local.install.button.sized = 로컬 모델 설치({ $size })

journal.window.thinking.local.install.note.sized = 내 저널이 있는 컴퓨터에 약 { $size } 용량을 다운로드합니다. 설치한다고 생각 방식이 저절로 전환되지는 않으며, 내 저널 안에서는 제거할 수 없습니다.

journal.window.thinking.local.install.note.unsized = 내 저널이 있는 컴퓨터에 로컬 모델을 다운로드합니다. 설치한다고 생각 방식이 저절로 전환되지는 않으며, 내 저널 안에서는 제거할 수 없습니다.

journal.window.thinking.local.requirements.or.own.model = { $requirements_link } 또는 { $own_model_button } 사용

journal.window.thinking.local.standby.battery.pill = 배터리 사용 중

journal.window.thinking.local.standby.battery.reason = 내 저널이 있는 컴퓨터에 전원이 연결될 때까지 로컬 모델을 메모리에서 내려 둡니다.

journal.window.thinking.local.standby.battery.verdict = 배터리 사용 중에는 일시 중지됨

journal.window.thinking.local.standby.deferred.pill = 활동이 적은 시간

journal.window.thinking.local.standby.deferred.reason = 메모리를 비워 두기 위해 로컬 모델을 메모리에서 내렸습니다. 활동이 적은 시간이 시작되면 자동으로 불러옵니다.

journal.window.thinking.local.standby.deferred.verdict = 활동이 적은 시간을 기다리는 중

journal.window.thinking.local.standby.idle.pill = 대기 중

journal.window.thinking.local.standby.idle.reason = 밀린 항목이 없어서 로컬 모델이 메모리를 비웠습니다. 새 작업이 들어오면 자동으로 불러옵니다.

journal.window.thinking.local.standby.idle.verdict = 대기 중이라 메모리에서 내림

journal.window.thinking.local.standby.paused.pill = 일시 중지됨

journal.window.thinking.local.standby.paused.reason = 아래에서 활동이 적은 시간 규칙을 하나 이상 켜세요. 그렇지 않으면 처리가 일시 중지된 상태로 남습니다.

journal.window.thinking.local.standby.paused.verdict = 활동이 적은 시간의 처리가 일시 중지되었습니다

journal.window.thinking.local.status.endpoint = 엔드포인트

journal.window.thinking.notice.check.again.after.the.local.service = 로컬 서비스가 안정된 뒤에 다시 확인하세요.

journal.window.thinking.notice.choose.another.thinking.option = 다른 생각 옵션을 선택하세요.

journal.window.thinking.notice.finish.local.setup.before.turning.on = 로컬 생각을 켜기 전에 로컬 설정을 마치세요.

journal.window.thinking.notice.local.thinking.will.stay.in.your = 모델이 준비되면 로컬 생각은 내 저널 안에 머뭅니다.

journal.window.thinking.notice.try.checking.again.in.a.moment = 잠시 뒤에 다시 확인해 보세요.

journal.window.thinking.notice.you.re.pointed.at.your.own = 지금은 내 엔드포인트를 사용하도록 지정되어 있습니다. 함께 제공되는 모델을 실행하려면 엔드포인트를 지우세요

journal.window.thinking.option.label.all = 전체

journal.window.thinking.option.label.claude = Claude

journal.window.thinking.option.label.gemini = Gemini

journal.window.thinking.option.label.gpt = GPT

journal.window.thinking.pace.counted.through = { $through_time }까지 집계했습니다.

journal.window.thinking.pace.counted.through.with.thoughts = { $thoughts_quantity ->
   *[other] { $through_time }까지 집계했습니다. 이번 시간 지금까지: 생각 { $thoughts_count }개.
}

journal.window.thinking.pace.day.summary = { $day_quantity ->
   *[other] { $period }: 보통 한 시간에 생각 { $day_count }개, 생각한 { $hours_quantity ->
           *[other] { $hours_count }시간
        } 동안 { $thoughts_quantity ->
           *[other] 생각 { $thoughts_count }개
        }, 그중 이전 날짜에 관한 생각 { $older_share }
}

journal.window.thinking.pace.first.hour.thoughts = { $thoughts_quantity ->
   *[other] 내 저널이 생각하고 있습니다: 이번 시간 지금까지 생각 { $thoughts_count }개. 이 시간이 지나면 페이스가 여기에 표시됩니다.
}

journal.window.thinking.pace.glance.typical.thoughts = { $thoughts_quantity ->
   *[other] 지난 24시간 중 생각한 보통 한 시간에 생각 { $thoughts_count }개 →
}

journal.window.thinking.pace.hour.summary = { $thoughts_quantity ->
   *[other] { $period }: 생각 { $thoughts_count }개, 그중 이전 날짜에 관한 생각 { $older_quantity ->
           *[other] { $older_count }개
        }
}

journal.window.thinking.pace.none.finished.hours = { $hours_quantity ->
   *[other] 지난 { $hours_count }시간 동안 끝난 것이 없습니다.
}

journal.window.thinking.pace.period.none.finished = { $period }: 끝난 것 없음

journal.window.thinking.pace.thinking.hours = { $hours_quantity ->
   *[other] 생각한 보통 한 시간 기준입니다. 내 저널은 지난 { $hours_count }시간 중 { $finished_quantity ->
           *[other] { $finished_count }시간
        }에 생각을 마쳤습니다.
}

journal.window.thinking.pace.typical.level = 보통 { $level }

journal.window.thinking.pace.unfinished.share = 내 저널이 실행한 것의 { $share }

journal.window.thinking.pressure.dismiss = 닫기

journal.window.thinking.pressure.local.body = 최근 로컬 생각 실행 여러 회가 끝나지 않았습니다. 처리를 활동이 적은 시간으로 옮기거나, 컴퓨터 밖에서 처리하는 옵션으로 전환하거나, 여분의 컴퓨터에서 내 저널을 실행할 수 있습니다.

journal.window.thinking.pressure.local.body.gpu = GPU에 로컬 모델을 시작할 만큼 사용 가능한 메모리가 없었습니다. 처리를 활동이 적은 시간으로 옮기거나, 컴퓨터 밖에서 처리하는 옵션으로 전환하거나, 여분의 컴퓨터에서 내 저널을 실행할 수 있습니다.

journal.window.thinking.pressure.local.heading = 내 저널이 있는 컴퓨터에서 로컬 생각이 힘겹게 실행되고 있습니다

journal.window.thinking.pressure.local.primary = 활동이 적은 시간으로 예약

journal.window.thinking.pressure.local.secondary = 컴퓨터 밖에서 처리하는 옵션 보기

journal.window.thinking.pressure.local.tertiary = 여분의 컴퓨터 사용

journal.window.thinking.pressure.stt.body.fallback = 로컬 음성 전사가 남은 메모리를 기다리며 일시 중지되었습니다. 녹음 파일은 안전하며, 메모리가 확보되면 밀린 전사를 처리합니다. 또는 기밀 컴퓨팅을 열어 컴퓨터 밖에서 전사할 수 있습니다.

journal.window.thinking.pressure.stt.body.measured = 남은 메모리가 { $floor } GB 미만으로 떨어져서 로컬 음성 전사가 일시 중지되었습니다(남은 메모리 { $available } GB). 녹음 파일은 안전하며, 메모리가 확보되면 밀린 전사를 처리합니다. 또는 기밀 컴퓨팅을 열어 컴퓨터 밖에서 전사할 수 있습니다.

journal.window.thinking.pressure.stt.heading = 음성 전사가 메모리를 기다리고 있습니다

journal.window.thinking.pressure.stt.primary = 기밀 컴퓨팅 열기

journal.window.thinking.pressure.stt.secondary = 내 저널을 여분의 컴퓨터로 옮기기

journal.window.thinking.provider.local = 로컬

journal.window.thinking.response.error.confidential.off.status = 기밀 컴퓨팅을 끄지 못했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.response.error.confidential.on.status = 기밀 컴퓨팅을 켜지 못했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.response.error.key.check.status = 키를 확인하지 못했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.response.error.log.unconfirmed.status = 변경 내용은 저장되었지만, 내 저널이 그 로그 항목을 확인하지 못했습니다. 저널 상태를 확인하세요.

journal.window.thinking.run.read.activities = { $quantity ->
   *[other] 이 실행은 { $day }의 활동 { $count }개를 읽었습니다.
}

journal.window.thinking.run.read.activities.since = { $quantity ->
   *[other] 이 실행은 { $day }의 활동 { $count }개와 { $start_time }부터 내 저널이 처리한 내용을 읽었습니다.
}

journal.window.thinking.run.read.activities.stories = { $quantity ->
   *[other] 이 실행은 { $day }의 활동 { $count }개를 읽었고, 그중 { $stories }개는 전체 이야기도 읽었습니다.
}

journal.window.thinking.run.read.entries = { $quantity ->
   *[other] 이 실행은 { $day }의 항목 { $count }개를 읽었습니다.
}

journal.window.thinking.run.read.incomplete = 이 실행은 그날의 모든 내용을 읽지는 못했습니다.

journal.window.thinking.runs.all.completed = { $runs_quantity ->
   *[other] 이날의 실행 { $runs_count }회가 모두 완료되었습니다.
}

journal.window.thinking.runs.answer.truncated = 모델이 답을 마치기 전에 한도에 도달했습니다.

journal.window.thinking.runs.column.facet = 패싯

journal.window.thinking.runs.column.model = 모델

journal.window.thinking.runs.column.output = 출력

journal.window.thinking.runs.column.provider = 제공업체

journal.window.thinking.runs.column.ran = 시작 시각

journal.window.thinking.runs.column.runtime = 실행 시간

journal.window.thinking.runs.column.status = 상태

journal.window.thinking.runs.confirmation.time = 마지막 확인: { $confirmation_time }

journal.window.thinking.runs.day.none.in.facet = { $runs_quantity ->
   *[other] 이날의 실행은 { $runs_count }회이고, { $facet_name } 패싯에는 없습니다.
}

journal.window.thinking.runs.facet.all.completed = { $runs_quantity ->
   *[other] 이날 { $facet_name } 패싯의 실행 { $runs_count }회가 모두 완료되었습니다.
}

journal.window.thinking.runs.failed.total = { $failed_quantity ->
   *[other] 실패 { $failed_count }회
}

journal.window.thinking.runs.filter.failed.only = 실패한 실행만

journal.window.thinking.runs.group.completed = { $runs_quantity ->
   *[other] { $talent_name } 실행 { $runs_count }회 완료.
}

journal.window.thinking.runs.group.completed.duration = { $runs_quantity ->
   *[other] { $talent_name } 실행 { $runs_count }회 완료, 회당 { $duration }.
}

journal.window.thinking.runs.group.completed.model = { $runs_quantity ->
   *[other] { $model_name } 모델에서 { $talent_name } 실행 { $runs_count }회 완료.
}

journal.window.thinking.runs.group.completed.model.duration = { $runs_quantity ->
   *[other] { $model_name } 모델에서 { $talent_name } 실행 { $runs_count }회 완료, 회당 { $duration }.
}

journal.window.thinking.runs.group.failed = { $runs_quantity ->
   *[other] { $talent_name } 실행 { $runs_count }회 실패.
}

journal.window.thinking.runs.group.failed.duration = { $runs_quantity ->
   *[other] { $talent_name } 실행 { $runs_count }회 실패, 회당 { $duration }.
}

journal.window.thinking.runs.group.failed.model = { $runs_quantity ->
   *[other] { $model_name } 모델에서 { $talent_name } 실행 { $runs_count }회 실패.
}

journal.window.thinking.runs.group.failed.model.duration = { $runs_quantity ->
   *[other] { $model_name } 모델에서 { $talent_name } 실행 { $runs_count }회 실패, 회당 { $duration }.
}

journal.window.thinking.runs.group.model.line = 실행한 모델: { $model_name }.

journal.window.thinking.runs.group.running = { $runs_quantity ->
   *[other] { $talent_name } 실행 { $runs_count }회 아직 진행 중.
}

journal.window.thinking.runs.group.running.model = { $runs_quantity ->
   *[other] { $model_name } 모델에서 { $talent_name } 실행 { $runs_count }회 아직 진행 중.
}

journal.window.thinking.runs.group.summary.model = { $runs_quantity ->
   *[other] { $model_name } 모델에서 { $talent_name } 실행 { $runs_count }회.
}

journal.window.thinking.runs.group.summary.model.duration = { $runs_quantity ->
   *[other] { $model_name } 모델에서 { $talent_name } 실행 { $runs_count }회, 회당 { $duration }.
}

journal.window.thinking.runs.group.total.and.failed = { $runs_quantity ->
   *[other] 실행 { $runs_count }회 · 실패 { $failed_quantity ->
           *[other] { $failed_count }회
        }
}

journal.window.thinking.runs.none.for.facet = 이날 { $facet_name } 패싯에 속한 실행이 없습니다.

journal.window.thinking.runs.show.more = { $next_quantity ->
   *[other] 실행 { $next_count }회 더 보기 · { $remaining_quantity ->
           *[other] { $remaining_count }회
        } 남음
}

journal.window.thinking.runs.status.completed = 완료됨

journal.window.thinking.runs.status.failed = 실패

journal.window.thinking.runs.status.running = 실행 중

journal.window.thinking.runs.status.unknown = 알 수 없음

journal.window.thinking.runs.talent.exact.id = 정확한 ID: { $talent_id }

journal.window.thinking.runs.total = { $runs_quantity ->
   *[other] 실행 { $runs_count }회
}

journal.window.thinking.runs.updated.days.reason = 이 날짜들은 마지막 일일 생각 뒤에 무언가가 추가되거나 변경되었거나, 일일 생각이 아직 끝나지 않았습니다.

journal.window.thinking.runs.updated.days.summary = { $quantity ->
   *[other] 아직 생각이 밀려 있는 날 { $count }일
}

journal.window.thinking.runs.updated.days.year = { $quantity ->
   *[other] { $year }년 · { $count }일
}

journal.window.thinking.schedule.awake.mac.desktop = 이 시간대에는 mac이 깨어 있는 동안에만 내 저널이 처리합니다. 시스템 설정을 열고 에너지를 선택한 다음 "디스플레이가 꺼져 있을 때 자동으로 잠자지 않게 하기"를 켜세요. mac이 백그라운드에서 잠깐씩 깨어나는 동안에는 내 저널이 모델 작업을 보류합니다.

journal.window.thinking.schedule.awake.mac.laptop = 이 시간대에는 mac이 깨어 있는 동안에만 내 저널이 처리합니다. 시스템 설정을 열고 배터리, 옵션을 차례로 선택한 다음 "디스플레이가 꺼져 있을 때 전원 어댑터 사용 시 컴퓨터를 자동으로 잠자지 않게 하기"를 켜세요. 이 설정은 전원이 연결되어 있고 덮개가 열려 있을 때 작동합니다. mac이 백그라운드에서 잠깐씩 깨어나는 동안에는 내 저널이 모델 작업을 보류합니다.

journal.window.thinking.schedule.awake.other = 이 시간대에는 내 저널이 있는 컴퓨터가 깨어 있는 동안에만 내 저널이 처리합니다.

journal.window.thinking.schedule.battery.label = 배터리 사용 중에는 처리 일시 중지

journal.window.thinking.schedule.battery.note = 내 저널이 있는 컴퓨터에 전원이 연결될 때까지 생각을 보류하고 로컬 모델을 메모리에서 내립니다.

journal.window.thinking.schedule.display.label = 디스플레이가 잠자기 상태일 때

journal.window.thinking.schedule.display.sub = 디스플레이가 꺼진 뒤 2분을 기다렸다가 시작합니다.

journal.window.thinking.schedule.display.windows = 디스플레이 잠자기 감지는 아직 windows에서 사용할 수 없습니다.

journal.window.thinking.schedule.heading = 내 저널이 처리하는 시간

journal.window.thinking.schedule.intro = 처리를 활동이 적은 시간으로 옮기거나 밀린 항목이 없을 때 로컬 모델을 메모리에서 내려서, 낮 동안 내 저널이 있는 컴퓨터를 조용하게 유지하세요.

journal.window.thinking.schedule.mode.deferred.label = 활동이 적은 시간에만

journal.window.thinking.schedule.mode.deferred.sub = 아래 규칙 중 하나가 충족될 때까지 처리를 보류합니다.

journal.window.thinking.schedule.mode.realtime.label = 즉시

journal.window.thinking.schedule.mode.realtime.sub = 새 녹음 파일과 화면이 들어오는 대로 처리합니다.

journal.window.thinking.schedule.no.active.rule = 활동이 적은 시간 규칙을 하나 이상 켜세요. 그렇지 않으면 처리가 일시 중지된 상태로 남습니다.

journal.window.thinking.schedule.save = 일정 저장

journal.window.thinking.schedule.save.error = 일정을 저장하지 못했습니다. 다시 시도하세요.

journal.window.thinking.schedule.saved = 일정이 저장되었습니다.

journal.window.thinking.schedule.unload.label = 생각하지 않을 때 로컬 모델을 메모리에서 내리기

journal.window.thinking.schedule.unload.note = 10분 동안 대기 중이거나 활동이 적은 시간이 아니면 로컬 모델의 메모리를 비우고, 필요할 때 자동으로 다시 불러옵니다.

journal.window.thinking.schedule.window.from = 시작

journal.window.thinking.schedule.window.label = 매일 정해진 시간대에

journal.window.thinking.schedule.window.same.time = 시작 시각과 종료 시각은 서로 달라야 합니다. 그렇지 않으면 처리 시간대가 열리지 않습니다.

journal.window.thinking.schedule.window.to = 종료

journal.window.thinking.section.heading.claude = Claude

journal.window.thinking.section.heading.gemini = Gemini

journal.window.thinking.section.heading.gpt = GPT

journal.window.thinking.section.heading.local = 로컬

journal.window.thinking.section.heading.run.instructions = 실행 지침

journal.window.thinking.section.heading.runs = 실행

journal.window.thinking.section.heading.saved.request = 저장된 요청

journal.window.thinking.section.heading.thoughts.per.hour = 시간당 생각

journal.window.thinking.section.heading.where.the.thinking.happens = 생각이 이루어지는 곳

journal.window.thinking.section.heading.your.journal.s.computer.can.t = 내 저널이 있는 컴퓨터에서는 로컬 생각을 실행할 수 없습니다

journal.window.thinking.setup.spare.body = 여분의 데스크톱이나 항상 켜 두는 컴퓨터에서 내 저널을 실행하고, 이 컴퓨터에서 네트워크를 통해 연결할 수도 있습니다. 먼저 여기에서 설정을 마치거나, 대신 그 컴퓨터에 solstone을 직접 설치하세요.

journal.window.thinking.setup.spare.summary = 대신 여분의 컴퓨터를 내 저널에 사용하시겠습니까?

journal.window.thinking.spare.footer.link = 여분의 컴퓨터에서 내 저널 실행 →

journal.window.thinking.spare.footer.prompt = 평소 쓰는 컴퓨터를 완전히 가볍게 유지하시겠습니까?

journal.window.thinking.spare.heading = 여분의 컴퓨터에서 내 저널 실행

journal.window.thinking.spare.intro = 내 저널을 집에 있는 오래된 데스크톱이나 항상 켜 두는 컴퓨터에 둘 수 있습니다. 평소 쓰는 컴퓨터는 가볍게 유지되면서 네트워크를 통해 연결됩니다. 내 저널은 계속 비공개이며, 오직 나만의 것입니다.

journal.window.thinking.spare.step1.action = 백업 열기

journal.window.thinking.spare.step1.body = 지난 내용이 깔끔하게 옮겨지도록 암호화 백업을 켜고 복구 키를 저장하세요.

journal.window.thinking.spare.step1.heading = 1. 이 저널 백업

journal.window.thinking.spare.step2.action = 설치 가이드 열기

journal.window.thinking.spare.step2.body = 여분의 컴퓨터에 solstone을 설치하고 설정 중에 "백업에서 복원"을 선택하세요.

journal.window.thinking.spare.step2.heading = 2. 여분의 컴퓨터에 solstone 설치

journal.window.thinking.spare.step3.body = 여분의 컴퓨터가 실행되면 그 컴퓨터에서 네트워크를 열어 평소 쓰는 컴퓨터를 페어링하세요. 그러면 네트워크를 통해 내 저널을 읽고, 검색하고, 내 저널에 공유할 수 있습니다.

journal.window.thinking.spare.step3.heading = 3. 평소 쓰는 컴퓨터 페어링

journal.window.thinking.status.active = 활성

journal.window.thinking.status.off = 꺼짐

journal.window.thinking.status.text.about.older.days = 이전 날짜에 관한 생각

journal.window.thinking.status.text.add.a.key.or.endpoint = 또는 키 / 엔드포인트 사용 →

journal.window.thinking.status.text.continue.in.browser = 브라우저에서 계속 →

journal.window.thinking.status.text.details = 세부 정보 →

journal.window.thinking.status.text.downloading.the.local.model = 로컬 모델을 다운로드하고 있습니다.

journal.window.thinking.status.text.manage = 관리 →

journal.window.thinking.status.text.manage.endpoint = 엔드포인트 관리 →

journal.window.thinking.status.text.no.busy.hour.yet = 아직 활발한 시간 없음

journal.window.thinking.status.text.not.available = 사용할 수 없음

journal.window.thinking.status.text.not.in.use.while.confidential.processing = 기밀 컴퓨팅이 켜져 있는 동안에는 사용하지 않습니다.

journal.window.thinking.status.text.not.in.use.while.your.own = 내 엔드포인트가 설정되어 있는 동안에는 사용하지 않습니다.

journal.window.thinking.status.text.of.the.thinking.was.about.older = 생각 중 이전 날짜에 관한 비율

journal.window.thinking.status.text.older.days = 이전 날짜

journal.window.thinking.status.text.one.at.a.time.the.one = 한 번에 하나만 사용합니다. 점이 있는 것이 지금 활성 상태입니다.

journal.window.thinking.status.text.pick.a.different.provider = ‹ 다른 제공업체 선택

journal.window.thinking.status.text.pick.one.of.these.or.choose = 이 중 하나를 선택하거나 나중에 선택하세요.

journal.window.thinking.status.text.pick.one.use.local.when.it = 하나를 선택하세요: 내 저널이 있는 컴퓨터에서 로컬로 실행하거나, 기밀 컴퓨팅을 사용하거나, 내 모델을 연결하세요.

journal.window.thinking.status.text.recent.days = 최근 날짜

journal.window.thinking.status.text.right.now = 지금

journal.window.thinking.status.text.run.a.thinking.model.right.in = 내 저널 안에서 직접 생각 모델을 실행하세요.

journal.window.thinking.status.text.set.up = 설정 →

journal.window.thinking.status.text.set.up.the.bundled.model = 함께 제공되는 모델 설정 →

journal.window.thinking.status.text.thinking = ‹ 생각

journal.window.thinking.status.text.thoughts.that.day = 그날의 생각

journal.window.thinking.status.text.turn.off.confidential.processing.first.then = 먼저 기밀 컴퓨팅을 끈 다음, 함께 제공되는 로컬 모델로 전환하세요.

journal.window.thinking.status.text.turn.on.local = 로컬 켜기 →

journal.window.thinking.status.text.typical.hour = 보통 한 시간

journal.window.thinking.status.text.use.a.google.ai.studio.key = Google AI Studio 키를 사용하세요.

journal.window.thinking.status.text.using.endpoint.manage = 엔드포인트 사용 중 · 관리 →

journal.window.thinking.status.text.you.can.switch.back.anytime = 언제든 다시 전환할 수 있습니다.

journal.window.thinking.status.text.you.re.pointed.at.your.own = 지금은 내 엔드포인트를 사용하도록 지정되어 있습니다. 함께 제공되는 모델을 실행하려면 엔드포인트를 지우세요

journal.window.thinking.status.text.your.journal.hasn.t.finished.any = 지난 30일 동안 내 저널이 마친 생각이 없습니다. 생각을 마치면 페이스가 여기에 표시됩니다.

journal.window.thinking.sub.bundled.local.thinking.isn.t.available = 내 저널이 있는 곳에서는 함께 제공되는 로컬 생각을 사용할 수 없습니다.

journal.window.thinking.sub.checking.local.readiness = 로컬 준비 상태를 확인하고 있습니다.

journal.window.thinking.sub.couldn.t.check.local.setup = 로컬 설정을 확인하지 못했습니다

journal.window.thinking.sub.couldn.t.get.local.thinking.ready = 로컬 생각을 준비하지 못했습니다

journal.window.thinking.sub.local.setup.is.not.finished.yet = 로컬 설정이 끝나지 않았습니다

journal.window.thinking.sub.local.thinking.isn.t.ready.yet = 로컬 생각이 아직 준비되지 않았습니다

journal.window.thinking.sub.setting.up.a.local.model = 로컬 모델 설정 중…

journal.window.thinking.sub.starting.the.local.model = 로컬 모델 시작 중…

journal.window.thinking.sub.you.re.pointed.at.your.own = 지금은 내 엔드포인트를 사용하도록 지정되어 있습니다

journal.window.thinking.sub.your.journal.s.computer.can.run = 내 저널이 있는 컴퓨터에서 로컬 모델을 실행할 수 있습니다

journal.window.thinking.sub.your.journal.s.computer.can.t = 내 저널이 있는 컴퓨터에서는 아직 실행할 수 없습니다

journal.window.thinking.sub.your.journal.s.computer.can.t.variant2 = 내 저널이 있는 컴퓨터에서는 로컬 생각을 실행할 수 없습니다

journal.window.thinking.sub.your.journal.s.computer.needs.more = 로컬 생각을 사용하려면 내 저널이 있는 컴퓨터에 더 많은 메모리가 필요합니다

journal.window.thinking.sub.your.own.endpoint.didn.t.answer = 내 엔드포인트가 응답하지 않았습니다

journal.window.thinking.text.loading.thinking.settings = 생각 설정을 불러오는 중…

journal.window.thinking.thinking.brain.headline.can.t.reach.confidential.processing.right = 지금은 기밀 컴퓨팅에 연결할 수 없습니다

journal.window.thinking.thinking.brain.headline.checking.on.thinking = 생각 상태를 확인하는 중

journal.window.thinking.thinking.brain.headline.confidential.processing.isn.t.active.for = 이 로그인 등록에서는 기밀 컴퓨팅이 활성 상태가 아닙니다

journal.window.thinking.thinking.brain.headline.local.thinking.isn.t.running = 로컬 생각이 실행 중이 아닙니다

journal.window.thinking.thinking.brain.headline.setting.up.local.thinking = 로컬 생각 설정 중

journal.window.thinking.thinking.brain.headline.thinking.is.ready = 생각이 준비되었습니다

journal.window.thinking.thinking.brain.headline.thinking.isn.t.set.up.yet = 생각이 아직 설정되지 않았습니다

journal.window.thinking.thinking.brain.headline.thinking.needs.attention = 생각 확인 필요

journal.window.thinking.thinking.brain.headline.thinking.status.unavailable = 생각 상태를 확인할 수 없음

journal.window.thinking.thinking.brain.reason.a.check.is.already.running = 확인이 이미 진행 중입니다

journal.window.thinking.thinking.brain.reason.chatgpt.usage.limit.reached = ChatGPT 사용 한도에 도달했습니다

journal.window.thinking.thinking.brain.reason.checking.now = 지금 확인 중

journal.window.thinking.thinking.brain.reason.confidential.processing.isn.t.active.for = 이 로그인 등록에서는 기밀 컴퓨팅이 활성 상태가 아닙니다

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.model = 모델에 연결하지 못했습니다

journal.window.thinking.thinking.brain.reason.couldn.t.connect.to.the.provider = 제공업체에 연결하지 못했습니다

journal.window.thinking.thinking.brain.reason.couldn.t.reach.the.service.to = 검증할 서비스에 연결하지 못했습니다

journal.window.thinking.thinking.brain.reason.hardware.verification.is.unavailable = 하드웨어 검증을 사용할 수 없습니다

journal.window.thinking.thinking.brain.reason.it.needs.supported.hardware = 지원되는 하드웨어가 필요합니다

journal.window.thinking.thinking.brain.reason.no.key.added.yet = 아직 추가한 키가 없습니다

journal.window.thinking.thinking.brain.reason.not.checked.yet = 아직 확인하지 않음

journal.window.thinking.thinking.brain.reason.nothing.chosen.yet = 아직 선택한 것이 없습니다

journal.window.thinking.thinking.brain.reason.ok = 정상

journal.window.thinking.thinking.brain.reason.signed.out.of.chatgpt = ChatGPT에서 로그아웃됨

journal.window.thinking.thinking.brain.reason.the.answer.couldn.t.be.read = 응답을 읽지 못했습니다

journal.window.thinking.thinking.brain.reason.the.check.couldn.t.finish = 확인을 완료하지 못했습니다

journal.window.thinking.thinking.brain.reason.the.check.was.cut.short = 확인이 도중에 끊겼습니다

journal.window.thinking.thinking.brain.reason.the.key.was.refused = 키가 거부되었습니다

journal.window.thinking.thinking.brain.reason.the.last.check.can.t.be = 마지막 확인 결과를 읽을 수 없습니다

journal.window.thinking.thinking.brain.reason.the.last.check.didn.t.finish = 마지막 확인이 끝나지 않았습니다

journal.window.thinking.thinking.brain.reason.the.last.check.is.out.of = 마지막 확인이 최신이 아닙니다

journal.window.thinking.thinking.brain.reason.the.last.check.was.interrupted = 마지막 확인이 중단되었습니다

journal.window.thinking.thinking.brain.reason.the.local.model.changed.since.it = 확인한 뒤에 로컬 모델이 변경되었습니다

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.installed = 로컬 모델이 아직 설치되지 않았습니다

journal.window.thinking.thinking.brain.reason.the.local.model.isn.t.running = 로컬 모델이 실행 중이 아닙니다

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.can = 로컬 모델의 상태를 읽을 수 없습니다

journal.window.thinking.thinking.brain.reason.the.local.model.s.status.is = 로컬 모델의 상태가 최신이 아닙니다

journal.window.thinking.thinking.brain.reason.the.local.model.stopped.responding = 로컬 모델이 응답을 멈췄습니다

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the = 모델이 확인 요청에 응답하지 않았습니다

journal.window.thinking.thinking.brain.reason.the.model.didn.t.answer.the.variant2 = 모델이 올바른 방식으로 응답하지 않았습니다

journal.window.thinking.thinking.brain.reason.the.model.isn.t.available.right = 지금은 모델을 사용할 수 없습니다

journal.window.thinking.thinking.brain.reason.the.model.wasn.t.found = 모델을 찾지 못했습니다

journal.window.thinking.thinking.brain.reason.the.provider.s.usage.limit.was = 제공업체의 사용 한도에 도달했습니다

journal.window.thinking.thinking.brain.reason.the.request.was.turned.down = 요청이 거부되었습니다

journal.window.thinking.thinking.brain.reason.the.service.didn.t.pass.verification = 서비스가 검증을 통과하지 못했습니다

journal.window.thinking.thinking.brain.reason.the.thinking.settings.need.fixing = 생각 설정을 고쳐야 합니다

journal.window.thinking.thinking.brain.reason.this.chatgpt.account.isn.t.eligible = 이 ChatGPT 계정은 사용 대상이 아닙니다

journal.window.thinking.thinking.brain.reason.your.endpoint.isn.t.fully.set = 내 엔드포인트 설정이 아직 끝나지 않았습니다

journal.window.thinking.thinking.brain.reason.your.journal.needs.to.verify.the = 내 저널이 서비스를 다시 검증해야 합니다

journal.window.thinking.thinking.component.status.unknown.unknown = 알 수 없음

journal.window.thinking.thinking.response.error.or.detail.a.required.field.is.missing = 필수 입력란이 비어 있습니다.

journal.window.thinking.thinking.response.error.or.detail.attempt.id.is.required = attempt_id 값이 필요합니다

journal.window.thinking.thinking.response.error.or.detail.byo.local.endpoint.is.active = BYO 로컬 엔드포인트가 활성 상태입니다

journal.window.thinking.thinking.response.error.or.detail.choose.which.model.to.use.with = 먼저 내 키로 사용할 모델을 선택하세요.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned = 기밀 컴퓨팅을 끄지 못했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.couldn.t.be.turned.variant2 = 기밀 컴퓨팅을 켜지 못했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.being.turned = 기밀 컴퓨팅을 이미 켜고 있습니다. 서비스 포털에서 켜기를 마치세요.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.already.set.up = 기밀 컴퓨팅이 이미 설정되어 있습니다.

journal.window.thinking.thinking.response.error.or.detail.confidential.processing.is.not.active = 기밀 컴퓨팅이 활성 상태가 아닙니다.

journal.window.thinking.thinking.response.error.or.detail.endpoint.url.must.be.an.http = endpoint_url 값은 호스트가 있는 http 또는 https URL이어야 합니다

journal.window.thinking.thinking.response.error.or.detail.local.status.can.t.be.changed = 지금은 로컬 상태를 변경할 수 없습니다. 다시 확인하세요

journal.window.thinking.thinking.response.error.or.detail.local.status.changed.check.again = 로컬 상태가 변경되었습니다. 다시 확인하세요

journal.window.thinking.thinking.response.error.or.detail.local.thinking.can.t.start.on = 내 저널이 있는 컴퓨터에서 로컬 생각을 시작할 수 없습니다.

journal.window.thinking.thinking.response.error.or.detail.model.must.be.a.non.empty = model 값은 문자열이어야 하며 비워 둘 수 없습니다.

journal.window.thinking.thinking.response.error.or.detail.no.data.provided = 제공된 데이터가 없습니다

journal.window.thinking.thinking.response.error.or.detail.one.of.those.values.couldn.t = 그 값 중 하나를 사용하지 못했습니다.

journal.window.thinking.thinking.response.error.or.detail.operation.already.running = 작업이 이미 실행 중입니다

journal.window.thinking.thinking.response.error.or.detail.runtime.retry.requires.the.current.recovery = 런타임을 다시 시도하려면 현재 복구 상태가 필요합니다

journal.window.thinking.thinking.response.error.or.detail.that.request.had.no.data.in = 그 요청에 데이터가 없었습니다.

journal.window.thinking.thinking.response.error.or.detail.that.setting.couldn.t.be.saved = 값 하나가 잘못되어 그 설정을 저장하지 못했습니다.

journal.window.thinking.thinking.response.error.or.detail.that.url.needs.to.start.with = 그 URL은 http:// 또는 https:// 주소로 시작하고 호스트 이름이 있어야 합니다.

journal.window.thinking.thinking.response.error.or.detail.those.settings.couldn.t.be.saved = 설정이 사용 중이어서 지금은 저장하지 못했습니다. 잠시 후 다시 시도하세요.

journal.window.thinking.thinking.response.error.or.detail.value.must.be.a.string = 값은 문자열이어야 합니다

journal.window.thinking.thinking.response.error.or.detail.value.must.not.be.empty = 값은 비워 둘 수 없습니다

journal.window.thinking.thinking.response.error.or.detail.your.change.was.saved.but.your = 변경 내용은 저장되었지만, 내 저널이 그 로그 항목을 확인하지 못했습니다. 저널 상태를 확인하세요.

journal.window.thinking.thinking.response.error.or.detail.your.key.couldn.t.be.checked = 키를 확인하지 못했습니다. 다시 시도하고, 계속되면 저널 상태를 확인하세요.

journal.window.thinking.thinking.response.error.or.detail.your.settings.are.busy.try.again = 설정이 사용 중입니다. 다시 시도하세요.

journal.window.thinking.tooltip.this.run.left.no.log = 이 실행은 로그를 남기지 않았습니다

journal.window.thinking.visible.text.active = 활성

journal.window.thinking.visible.text.all = 전체

journal.window.thinking.visible.text.all.runs.for.this.day = 이날의 모든 실행

journal.window.thinking.visible.text.busiest.hour = 가장 활발한 시간

journal.window.thinking.visible.text.catching.up = 밀린 작업 처리 중

journal.window.thinking.visible.text.check.back.soon = 잠시 뒤에 다시 확인하세요.

journal.window.thinking.visible.text.checking = 확인 중

journal.window.thinking.visible.text.checking.local.readiness = 로컬 준비 상태 확인 중

journal.window.thinking.visible.text.couldn.t.load.runs = 실행을 불러오지 못했습니다

journal.window.thinking.visible.text.couldn.t.load.that.output = 그 출력을 불러오지 못했습니다

journal.window.thinking.visible.text.couldn.t.load.that.run = 그 실행을 불러오지 못했습니다

journal.window.thinking.visible.text.couldn.t.load.the.current.template = 현재 템플릿을 불러오지 못했습니다

journal.window.thinking.visible.text.didn.t.finish = 끝나지 않음

journal.window.thinking.visible.text.each.thought.is.one.run.your = 생각 1개는 내 저널이 마친 실행 1회이며, 마친 시간에 집계됩니다.

journal.window.thinking.visible.text.it.needs.supported.hardware = 지원되는 하드웨어가 필요합니다.

journal.window.thinking.visible.text.loading.current.template = 현재 템플릿을 불러오는 중…

journal.window.thinking.visible.text.loading.output = 출력을 불러오는 중…

journal.window.thinking.visible.text.loading.run.details = 실행 세부 정보를 불러오는 중…

journal.window.thinking.visible.text.loading.runs = 실행을 불러오는 중…

journal.window.thinking.visible.text.loading.thinking.settings = 생각 설정을 불러오는 중…

journal.window.thinking.visible.text.loading.your.processing.setup = 처리 설정을 불러오는 중…

journal.window.thinking.visible.text.minimum.requirements = 최소 요구 사항 ↗

journal.window.thinking.visible.text.no.failed.runs.match.this.view = 이 화면에 해당하는 실패한 실행이 없습니다

journal.window.thinking.visible.text.no.request.text.was.saved.for = 이 실행에는 저장된 요청 텍스트가 없습니다.

journal.window.thinking.visible.text.no.runs.in.this.facet.on = 이날 이 패싯의 실행이 없습니다

journal.window.thinking.visible.text.no.runs.of.this.kind.on = 이날 이 종류의 실행이 없습니다

journal.window.thinking.visible.text.no.runs.on.this.day = 이날 실행이 없습니다

journal.window.thinking.visible.text.no.runs.on.this.day.match = 이날의 실행 중 현재 화면에 해당하는 것이 없습니다. 모든 실행을 보거나 다른 날짜를 선택해 보세요.

journal.window.thinking.visible.text.off = 꺼짐

journal.window.thinking.visible.text.older.days = 이전 날짜

journal.window.thinking.visible.text.one.at.a.time.the.one = 한 번에 하나만 사용합니다. 점이 있는 것이 지금 활성 상태입니다.

journal.window.thinking.visible.text.pick = 선택

journal.window.thinking.visible.text.reading.your.journal.s.thinking = 내 저널의 생각을 읽는 중…

journal.window.thinking.visible.text.recent.days = 최근 날짜

journal.window.thinking.visible.text.run.a.thinking.model.right.in = 내 저널 안에서 직접 생각 모델을 실행하세요.

journal.window.thinking.visible.text.run.log = 실행 로그

journal.window.thinking.visible.text.runs.appear.here.when.processing.takes = 처리가 이루어지면 실행이 여기에 표시됩니다.

journal.window.thinking.visible.text.show.all.facets = 모든 패싯 보기

journal.window.thinking.visible.text.show.all.runs = 모든 실행 보기

journal.window.thinking.visible.text.still.working = 아직 처리 중…

journal.window.thinking.visible.text.stored.text = 저장된 텍스트

journal.window.thinking.visible.text.thinking.hasn.t.caught.up.with = 아직 생각이 밀려 있는 날짜:

journal.window.thinking.visible.text.this.run.doesn.t.have.a = 이 실행에는 저장된 출력이 없습니다.

journal.window.thinking.visible.text.this.run.is.still.in.progress = 이 실행은 아직 진행 중입니다.

journal.window.thinking.visible.text.this.uses.the.current.template.and = 이 실행에 사용한 전체 지침이 아니라, 현재 템플릿과 설정을 사용합니다. 자리 표시자가 채워지지 않았을 수 있습니다.

journal.window.thinking.visible.text.thoughts.per.hour = 시간당 생각

journal.window.thinking.visible.text.thoughts.per.hour.couldn.t.be = 시간당 생각을 읽지 못했습니다.

journal.window.thinking.visible.text.try.again = 다시 시도

journal.window.thinking.visible.text.typical.hour = 보통 한 시간

journal.window.thinking.visible.text.use.a.google.ai.studio.key = Google AI Studio 키를 사용하세요.

journal.window.thinking.visible.text.use.an.anthropic.api.key = Anthropic API 키를 사용하세요.

journal.window.thinking.visible.text.use.an.openai.api.key = OpenAI API 키를 사용하세요.

journal.window.thinking.visible.text.you.re.pointed.at.your.own = 지금은 내 엔드포인트를 사용하도록 지정되어 있습니다. 함께 제공되는 모델을 실행하려면 엔드포인트를 지우세요

journal.window.thinking.window.explanation.checking.whether.your.journal.s.computer = 내 저널이 있는 컴퓨터에서 로컬 모델을 실행할 수 있는지 확인하고 있습니다.

journal.window.thinking.window.explanation.choose.another.thinking.option.your.journal = 다른 생각 옵션을 선택하세요. 그때까지 내 저널이 모든 것을 보관합니다.

journal.window.thinking.window.explanation.choose.or.check.your.model.in = 설정에서 모델을 선택하거나 확인하세요.

journal.window.thinking.window.explanation.choose.where.the.thinking.happens.your = 생각이 이루어지는 곳을 선택하세요. 그때까지 내 저널이 모든 것을 보관합니다.

journal.window.thinking.window.explanation.couldn.t.check.local.setup = 로컬 설정을 확인하지 못했습니다.

journal.window.thinking.window.explanation.couldn.t.check.local.setup.check = 로컬 설정을 확인하지 못했습니다. 잠시 뒤에 다시 확인하세요.

journal.window.thinking.window.explanation.couldn.t.finish.that.request = 그 요청을 완료하지 못했습니다.

journal.window.thinking.window.explanation.couldn.t.get.local.thinking.ready = 로컬 생각을 준비하지 못했습니다.

journal.window.thinking.window.explanation.couldn.t.tell.whether.your.journal = 내 저널이 있는 컴퓨터에서 로컬 모델을 실행할 수 있는지 알아내지 못했습니다.

journal.window.thinking.window.explanation.each.day.of.the.last.by = 지난 30일의 각 날짜, 그날의 보통 한 시간 기준

journal.window.thinking.window.explanation.each.hour.of.the.last = 지난 24시간의 각 시간

journal.window.thinking.window.explanation.each.hour.of.the.last.days = 지난 7일의 각 시간

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing = 기밀 컴퓨팅 설정 마치기

journal.window.thinking.window.explanation.finish.setting.up.confidential.processing.your = 기밀 컴퓨팅 설정을 마치세요. 그때까지 내 저널이 모든 것을 보관합니다.

journal.window.thinking.window.explanation.finish.setting.up.local.thinking = 로컬 생각 설정 마치기

journal.window.thinking.window.explanation.finish.setting.up.local.thinking.your = 로컬 생각 설정을 마치세요. 그때까지 내 저널이 모든 것을 보관합니다.

journal.window.thinking.window.explanation.finish.setting.up.your.own.model = 내 모델 설정 마치기

journal.window.thinking.window.explanation.finish.setting.up.your.own.model.variant2 = 내 모델 설정을 마치세요. 그때까지 내 저널이 모든 것을 보관합니다.

journal.window.thinking.window.explanation.installed.but.it.won.t.start = 설치되었지만 내 저널이 있는 컴퓨터에서 시작되지 않습니다.

journal.window.thinking.window.explanation.installed.waiting.for.processing.to.confirm = 설치되었습니다. 준비되었는지 처리 과정에서 확인하기를 기다리고 있습니다.

journal.window.thinking.window.explanation.local.setup.couldn.t.be.cancelled = 로컬 설정을 취소하지 못했습니다. 잠시 뒤에 다시 확인하세요.

journal.window.thinking.window.explanation.local.setup.didn.t.start.check = 로컬 설정이 시작되지 않았습니다. 잠시 뒤에 다시 확인하세요.

journal.window.thinking.window.explanation.local.setup.is.already.running.check = 로컬 설정이 이미 실행 중입니다. 잠시 뒤에 다시 확인하세요.

journal.window.thinking.window.explanation.local.thinking.couldn.t.be.turned = 로컬 생각을 켜지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.thinking.window.explanation.local.thinking.is.getting.ready.your = 로컬 생각을 준비하고 있습니다. 준비될 때까지 내 저널이 모든 것을 보관합니다.

journal.window.thinking.window.explanation.local.thinking.isn.t.available.where = 내 저널이 있는 곳에서는 로컬 생각을 사용할 수 없습니다

journal.window.thinking.window.explanation.local.thinking.isn.t.ready.yet = 로컬 생각이 아직 준비되지 않았습니다.

journal.window.thinking.window.explanation.no.detail.was.recorded.for.this = 이 단계에 기록된 세부 정보가 없습니다

journal.window.thinking.window.explanation.not.set.up.on.your.journal = 내 저널이 있는 컴퓨터에 아직 설정되지 않았습니다.

journal.window.thinking.window.explanation.point.at.a.bar.or.select = 막대를 탭하거나 가리키세요. 또는 차트를 선택하고 화살표 키를 사용하세요.

journal.window.thinking.window.explanation.qwen.b.local = Qwen 3.5 4B(로컬)

journal.window.thinking.window.explanation.some.run.details.aren.t.available = 지금은 일부 실행 세부 정보를 사용할 수 없습니다.

journal.window.thinking.window.explanation.that.run.isn.t.available = 그 실행을 사용할 수 없습니다.

journal.window.thinking.window.explanation.tool.call.did.not.complete = 도구 호출이 완료되지 않았습니다

journal.window.thinking.window.explanation.your.journal.s.computer.can.t = 내 저널이 있는 컴퓨터에서는 로컬 생각을 실행할 수 없습니다

journal.window.thinking.window.explanation.your.journal.s.computer.can.t.variant2 = 내 저널이 있는 컴퓨터에서는 로컬 생각을 실행할 수 없습니다. 준비되면 다른 방식을 선택하세요. 그때까지 내 저널이 모든 것을 보관합니다.

journal.window.thinking.window.explanation.your.model.is.ready.you.can = 모델이 준비되었습니다. 설정에서 변경할 수 있습니다.

journal.window.thinking.window.explanation.your.own.endpoint.couldn.t.be = 내 엔드포인트를 지우지 못했습니다. 잠시 뒤에 다시 시도하세요.

journal.window.thinking.window.state.text.a.saved.key = 저장된 키

journal.window.thinking.window.state.text.confidential.processing = 기밀 컴퓨팅

journal.window.thinking.window.state.text.continue.in.browser = 브라우저에서 계속 →

journal.window.thinking.window.state.text.couldn.t.check = 확인하지 못함

journal.window.thinking.window.state.text.did.not.complete = 완료되지 않음

journal.window.thinking.window.state.text.endpoint.cleared = 엔드포인트 지워짐

journal.window.thinking.window.state.text.endpoint.saved = 엔드포인트 저장됨

journal.window.thinking.window.state.text.entity.detection = 개체 감지

journal.window.thinking.window.state.text.entity.facts = 개체 정보

journal.window.thinking.window.state.text.just.now = 방금

journal.window.thinking.window.state.text.not.active = 비활성

journal.window.thinking.window.state.text.not.ready = 준비되지 않음

journal.window.thinking.window.state.text.not.yet = 아직 아님

journal.window.thinking.window.state.text.possible.names = 후보 이름

journal.window.thinking.window.state.text.run.log = 실행 로그

journal.window.thinking.window.state.text.screen.descriptions = 화면 설명

journal.window.thinking.window.state.text.setup.needed = 설정 필요

journal.window.thinking.window.state.text.still.running = 아직 실행 중

journal.window.thinking.window.state.text.thinking.events = 생각 이벤트

journal.window.thinking.window.state.text.tool.calls = 도구 호출

journal.window.thinking.window.state.text.under = 1% 미만

journal.window.thinking.window.state.text.your.endpoint = 내 엔드포인트

journal.window.thinking.runs.all.day = { $day }의 실행

journal.window.thinking.runs.find.experiences = 패싯에서 경험 찾기

journal.window.thinking.runs.quoted.task = "{ $task }"

journal.window.thinking.runs.review.experiences = 겹치는 경험 확인

journal.window.thinking.runs.suggest.facts = 개체 정보 제안

journal.window.speakers.source.system = 시스템 오디오

journal.window.speakers.source.imported = 가져옴

journal.window.speakers.line.confirm.refresh = 화자를 확인했습니다. 내 저널이 요약을 업데이트합니다.

journal.window.speakers.line.correct.refresh = 줄을 수정했습니다. 내 저널이 요약을 업데이트합니다.

journal.window.speakers.error.voice.update = 이 목소리에 이름을 지정하려면 solstone을 업데이트하세요.

journal.window.speakers.error.voice.required = 목소리를 다시 여세요. 터미널에서는 `solstone call speakers presence CLUSTER_ID` 명령을 실행하세요. 그런 다음 `--lines-digest CODE` 옵션을 붙여 목소리에 이름을 지정하거나 목소리를 무시하는 명령을 다시 시도하세요.
