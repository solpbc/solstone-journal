journal.setup.heading = 내 저널

journal.setup.refusal.action.is.required = action 필드가 필요합니다

journal.setup.refusal.attempt.id.is.required = { $attempt_id_value } 필드가 필요합니다

journal.setup.refusal.bad.request = 잘못된 요청

journal.setup.refusal.choice.is.required = choice 필드가 필요합니다

journal.setup.refusal.choose.local.thinking.before.starting.its.download = 다운로드를 시작하기 전에 로컬 생각을 선택하세요

journal.setup.refusal.choose.thinking.before.finishing.setup = 초기 설정을 마치기 전에 생각 방식을 선택하세요

journal.setup.refusal.clear.your.own.endpoint.first.to.run.the.bundled.local.model = 함께 제공되는 로컬 모델을 실행하려면 먼저 직접 설정한 엔드포인트를 지우세요.

journal.setup.refusal.conflict = 충돌

journal.setup.refusal.forbidden = 금지됨

journal.setup.refusal.identity.proposal.conflict = 신원 제안 충돌

journal.setup.refusal.internal.server.error = 내부 서버 오류

journal.setup.refusal.invalid.timezone = 잘못된 시간대

journal.setup.refusal.journal.id.already.locked = 저널 ID가 이미 확정되었습니다

journal.setup.refusal.journal.id.must.be.locked.before.setup.can.finish = 초기 설정을 마치려면 먼저 저널 ID를 확정해야 합니다

journal.setup.refusal.lane.must.be.one.of.byo.confidential.local = lane 값은 다음 중 하나여야 합니다: { $byo_value }, confidential, local

journal.setup.refusal.local.thinking.is.not.available.on.your.journal.s.computer = 내 저널이 있는 컴퓨터에서는 로컬 생각을 사용할 수 없습니다

journal.setup.refusal.malformed.json.request = 형식이 잘못된 JSON 요청

journal.setup.refusal.malformed.lock.request = 형식이 잘못된 확정 요청

journal.setup.refusal.not.found = 찾을 수 없음

journal.setup.refusal.owner.identity.failed = 내 저널의 소유자 프로필을 저장하지 못했습니다

journal.setup.refusal.proposal.id.is.required = { $proposal_id_value } 필드가 필요합니다

journal.setup.refusal.retention.days.must.be.a.positive.integer = retention_days 값은 양의 정수여야 합니다

journal.setup.refusal.retry.continues.the.same.backup.restore = 다시 시도하면 같은 백업 복원을 이어서 합니다.

journal.setup.refusal.service.unavailable = 서비스를 사용할 수 없음

journal.setup.refusal.settings.lock.unavailable = 설정 잠금을 사용할 수 없음

journal.setup.refusal.settings.read.failed = 설정 읽기 실패

journal.setup.refusal.settings.write.failed = 설정 쓰기 실패

journal.setup.refusal.setup.routes.require.a.localhost.connection = 초기 설정 경로에는 localhost 연결이 필요합니다

journal.setup.refusal.setup.target.use.was.refused = 초기 설정 대상의 사용이 거부되었습니다

journal.setup.refusal.speech.recognition.needs.repair = 음성 인식을 복구해야 합니다

journal.setup.refusal.the.restore.didn.t.complete = 복원이 완료되지 않았습니다

journal.setup.refusal.thinking.choice.is.required.before.setup.can.finish = 초기 설정을 마치려면 먼저 생각 방식을 선택해야 합니다

journal.setup.refusal.thinking.download.could.not.start = 생각용 다운로드를 시작하지 못했습니다

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.finish.setup = 이 저널은 아직 복원 중이어서 초기 설정을 마칠 준비가 되지 않았습니다.

journal.setup.refusal.this.journal.is.still.being.restored.and.isn.t.ready.to.use = 이 저널은 아직 복원 중이어서 사용할 준비가 되지 않았습니다.

journal.setup.refusal.this.journal.isn.t.ready.to.use = 이 저널은 사용할 준비가 되지 않았습니다.

journal.setup.refusal.unknown.action = 알 수 없는 작업

journal.setup.refusal.unknown.thinking.choice = 알 수 없는 생각 방식

journal.setup.refusal.whole.journal.restore.is.pending = 저널 전체 복원이 대기 중입니다

journal.setup.refusal.your.journal.s.identity.couldn.t.be.set.up = 내 저널의 신원을 설정하지 못했습니다.

journal.setup.refusal.your.journal.settings.could.not.be.read = 내 저널의 설정을 읽지 못했습니다

journal.setup.refusal.your.thinking.choice.changed.review.it.before.trying.again = 선택한 생각 방식이 바뀌었습니다. 다시 시도하기 전에 검토하세요

journal.setup.refusal.your.thinking.settings.changed.open.thinking.to.choose.what.to.use = 생각 설정이 바뀌었습니다. 생각 페이지를 열어 사용할 방식을 선택하세요

journal.window.body.accessible.name.body.views = 신체 화면 목록

journal.window.body.accessible.name.close = 닫기

journal.window.body.accessible.name.days.your.journal.holds.body.data = 내 저널에 신체 데이터가 있는 날

journal.window.body.accessible.name.empty.day = 빈 날

journal.window.body.button.label.delete = 삭제

journal.window.body.count.day = { $quantity ->
       *[other] { $count }일
    }

journal.window.body.count.entry = { $quantity ->
       *[other] 항목 { $count }개
    }

journal.window.body.count.interval = { $quantity ->
       *[other] 측정 구간 { $count }개
    }

journal.window.body.count.reading = { $quantity ->
       *[other] 측정값 { $count }개
    }

journal.window.body.date.clock.afternoon = 오후 { $hour }:{ $minute }

journal.window.body.date.clock.morning = 오전 { $hour }:{ $minute }

journal.window.body.date.clock.range = { $first_clock }~{ $last_clock }

journal.window.body.date.full = {$year}년{ $slot1 }{$month}{ $slot2 }{$day}일

journal.window.body.date.month.year = {$year}년{ $slot1 }{$month}

journal.window.body.date.time.before = {$date}{ $slot1 }{$time}

journal.window.body.date.with.clock = {$year}년{ $slot1 }{$month}{ $slot2 }{$day}일{ $slot3 }{$time}

journal.window.body.day.invalid = 그 날짜를 사용하지 못했습니다.

journal.window.body.day.invalid.detail = 잘못된 날짜

journal.window.body.day.nearby.with.data = 데이터가 있는 가까운 날짜: { $nearby_days }

journal.window.body.document.dated = 이 날짜: { $name } { $value }

journal.window.body.document.dated.list = { $quantity ->
       *[other] 이 날짜의 { $source } 일일 문서: { $leading } 및 { $last }
    }

journal.window.body.document.dated.one = { $quantity ->
       *[other] 이 날짜의 { $source } 일일 문서: { $last }
    }

journal.window.body.document.experience.continuing.generic = 이어지는 경험: { $name }, { $start }~{ $end }

journal.window.body.document.experience.continuing.generic.recorder = 이어지는 경험: { $name }, { $start }~{ $end }({ $recorder })

journal.window.body.document.experience.continuing.named = 이어지는 { $kind }: { $name }, { $start }~{ $end }

journal.window.body.document.experience.continuing.named.recorder = 이어지는 { $kind }: { $name }, { $start }~{ $end }({ $recorder })

journal.window.body.document.experience.generic = 경험: { $name }, { $start }~{ $end }

journal.window.body.document.experience.generic.recorder = 경험: { $name }, { $start }~{ $end }({ $recorder })

journal.window.body.document.experience.generic.recorder.words = 경험: { $name }, { $start }~{ $end }({ $recorder }): { $words }

journal.window.body.document.experience.generic.words = 경험: { $name }, { $start }~{ $end }: { $words }

journal.window.body.document.experience.named = { $kind }: { $name }, { $start }~{ $end }

journal.window.body.document.experience.named.recorder = { $kind }: { $name }, { $start }~{ $end }({ $recorder })

journal.window.body.document.experience.named.recorder.words = { $kind }: { $name }, { $start }~{ $end }({ $recorder }): { $words }

journal.window.body.document.experience.named.words = { $kind }: { $name }, { $start }~{ $end }: { $words }

journal.window.body.document.heading = 신체: { $year }년 { $month } { $day }일 { $weekday }

journal.window.body.document.heading.raw = 신체: { $day }

journal.window.body.document.tally.count.plain.at = { $quantity ->
       *[other] { $name }: 측정 구간 { $count }개, { $start }
    }

journal.window.body.document.tally.count.plain.count = { $quantity ->
       *[other] { $name }: 측정 구간 { $count }개
    }

journal.window.body.document.tally.count.plain.range = { $quantity ->
       *[other] { $name }: 측정 구간 { $count }개, { $start }~{ $end }
    }

journal.window.body.document.tally.count.recorder.at = { $quantity ->
       *[other] { $name }: 측정 구간 { $count }개, { $start }({ $recorder })
    }

journal.window.body.document.tally.count.recorder.count = { $quantity ->
       *[other] { $name }: 측정 구간 { $count }개({ $recorder })
    }

journal.window.body.document.tally.count.recorder.range = { $quantity ->
       *[other] { $name }: 측정 구간 { $count }개, { $start }~{ $end }({ $recorder })
    }

journal.window.body.document.tally.count.value.plain.at = { $quantity ->
       *[other] { $name }: { $value }, 측정 구간 { $count }개, { $start }
    }

journal.window.body.document.tally.count.value.plain.count = { $quantity ->
       *[other] { $name }: { $value }, 측정 구간 { $count }개
    }

journal.window.body.document.tally.count.value.plain.range = { $quantity ->
       *[other] { $name }: { $value }, 측정 구간 { $count }개, { $start }~{ $end }
    }

journal.window.body.document.tally.count.value.recorder.at = { $quantity ->
       *[other] { $name }: { $value }, 측정 구간 { $count }개, { $start }({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.count = { $quantity ->
       *[other] { $name }: { $value }, 측정 구간 { $count }개({ $recorder })
    }

journal.window.body.document.tally.count.value.recorder.range = { $quantity ->
       *[other] { $name }: { $value }, 측정 구간 { $count }개, { $start }~{ $end }({ $recorder })
    }

journal.window.body.document.tally.logged.owner.at = { $quantity ->
       *[other] { $name }: 항목 { $count }개, { $start }(소유자가 입력)
    }

journal.window.body.document.tally.logged.owner.count = { $quantity ->
       *[other] { $name }: 항목 { $count }개(소유자가 입력)
    }

journal.window.body.document.tally.logged.owner.range = { $quantity ->
       *[other] { $name }: 항목 { $count }개, { $start }~{ $end }(소유자가 입력)
    }

journal.window.body.document.tally.logged.owner.recorder.at = { $quantity ->
       *[other] { $name }: 항목 { $count }개, { $start }(소유자가 { $recorder }에서 입력)
    }

journal.window.body.document.tally.logged.owner.recorder.count = { $quantity ->
       *[other] { $name }: 항목 { $count }개(소유자가 { $recorder }에서 입력)
    }

journal.window.body.document.tally.logged.owner.recorder.range = { $quantity ->
       *[other] { $name }: 항목 { $count }개, { $start }~{ $end }(소유자가 { $recorder }에서 입력)
    }

journal.window.body.document.tally.logged.plain.at = { $quantity ->
       *[other] { $name }: 항목 { $count }개, { $start }
    }

journal.window.body.document.tally.logged.plain.count = { $quantity ->
       *[other] { $name }: 항목 { $count }개
    }

journal.window.body.document.tally.logged.plain.range = { $quantity ->
       *[other] { $name }: 항목 { $count }개, { $start }~{ $end }
    }

journal.window.body.document.tally.logged.recorder.at = { $quantity ->
       *[other] { $name }: 항목 { $count }개, { $start }({ $recorder }에서 기록됨)
    }

journal.window.body.document.tally.logged.recorder.count = { $quantity ->
       *[other] { $name }: 항목 { $count }개({ $recorder }에서 기록됨)
    }

journal.window.body.document.tally.logged.recorder.range = { $quantity ->
       *[other] { $name }: 항목 { $count }개, { $start }~{ $end }({ $recorder }에서 기록됨)
    }

journal.window.body.document.tally.reading.plain.at = { $quantity ->
       *[other] { $name }: 측정값 { $count }개, { $start }
    }

journal.window.body.document.tally.reading.plain.count = { $quantity ->
       *[other] { $name }: 측정값 { $count }개
    }

journal.window.body.document.tally.reading.plain.range = { $quantity ->
       *[other] { $name }: 측정값 { $count }개, { $start }~{ $end }
    }

journal.window.body.document.tally.reading.recorder.at = { $quantity ->
       *[other] { $name }: 측정값 { $count }개, { $start }({ $recorder })
    }

journal.window.body.document.tally.reading.recorder.count = { $quantity ->
       *[other] { $name }: 측정값 { $count }개({ $recorder })
    }

journal.window.body.document.tally.reading.recorder.range = { $quantity ->
       *[other] { $name }: 측정값 { $count }개, { $start }~{ $end }({ $recorder })
    }

journal.window.body.document.tally.reading.value.plain.at = { $quantity ->
       *[other] { $name }: { $value }, 측정값 { $count }개, { $start }
    }

journal.window.body.document.tally.reading.value.plain.count = { $quantity ->
       *[other] { $name }: { $value }, 측정값 { $count }개
    }

journal.window.body.document.tally.reading.value.plain.range = { $quantity ->
       *[other] { $name }: { $value }, 측정값 { $count }개, { $start }~{ $end }
    }

journal.window.body.document.tally.reading.value.recorder.at = { $quantity ->
       *[other] { $name }: { $value }, 측정값 { $count }개, { $start }({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.count = { $quantity ->
       *[other] { $name }: { $value }, 측정값 { $count }개({ $recorder })
    }

journal.window.body.document.tally.reading.value.recorder.range = { $quantity ->
       *[other] { $name }: { $value }, 측정값 { $count }개, { $start }~{ $end }({ $recorder })
    }

journal.window.body.document.tally.stage.plain.at = { $quantity ->
       *[other] 수면 단계 { $name }: 측정 구간 { $count }개, { $start }
    }

journal.window.body.document.tally.stage.plain.count = { $quantity ->
       *[other] 수면 단계 { $name }: 측정 구간 { $count }개
    }

journal.window.body.document.tally.stage.plain.range = { $quantity ->
       *[other] 수면 단계 { $name }: 측정 구간 { $count }개, { $start }~{ $end }
    }

journal.window.body.document.tally.stage.recorder.at = { $quantity ->
       *[other] 수면 단계 { $name }: 측정 구간 { $count }개, { $start }({ $recorder })
    }

journal.window.body.document.tally.stage.recorder.count = { $quantity ->
       *[other] 수면 단계 { $name }: 측정 구간 { $count }개({ $recorder })
    }

journal.window.body.document.tally.stage.recorder.range = { $quantity ->
       *[other] 수면 단계 { $name }: 측정 구간 { $count }개, { $start }~{ $end }({ $recorder })
    }

journal.window.body.document.tally.stage.value.plain.at = { $quantity ->
       *[other] 수면 단계 { $name }: { $value }, 측정 구간 { $count }개, { $start }
    }

journal.window.body.document.tally.stage.value.plain.count = { $quantity ->
       *[other] 수면 단계 { $name }: { $value }, 측정 구간 { $count }개
    }

journal.window.body.document.tally.stage.value.plain.range = { $quantity ->
       *[other] 수면 단계 { $name }: { $value }, 측정 구간 { $count }개, { $start }~{ $end }
    }

journal.window.body.document.tally.stage.value.recorder.at = { $quantity ->
       *[other] 수면 단계 { $name }: { $value }, 측정 구간 { $count }개, { $start }({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.count = { $quantity ->
       *[other] 수면 단계 { $name }: { $value }, 측정 구간 { $count }개({ $recorder })
    }

journal.window.body.document.tally.stage.value.recorder.range = { $quantity ->
       *[other] 수면 단계 { $name }: { $value }, 측정 구간 { $count }개, { $start }~{ $end }({ $recorder })
    }

journal.window.body.document.words.owner = 소유자의 표현 그대로: { $words }

journal.window.body.document.words.source = 소스의 표현 그대로: { $words }

journal.window.body.empty.choice.apple = Apple Health 내보내기 파일 가져오기

journal.window.body.empty.choice.garmin = Garmin 연결

journal.window.body.empty.choice.oura = Oura 연결

journal.window.body.empty.choice.strava = Strava 다운로드 파일 가져오기

journal.window.body.empty.computer = Apple Health, Oura, Garmin에는 컴퓨터에서 실행되는 저널이 필요합니다.

journal.window.body.empty.lead = 아직 아무것도 없습니다. 운동과 기타 신체 데이터를 가져오세요:

journal.window.body.empty.workouts.import.resources = 내 저널이 컴퓨터에서 실행되면 가져오기 화면에서 Apple Health 내보내기 파일을, 그 컴퓨터의 명령줄에서 Oura 데이터를 가져올 수도 있습니다. { $docs_link_start }신체 데이터 가져오기 알아보기{ $docs_link_end }.

journal.window.body.error.day.detail = 잘못된 날짜

journal.window.body.error.day.invalid = 그 날짜를 사용하지 못했습니다.

journal.window.body.error.hidden.body = 본문은 JSON 객체여야 합니다

journal.window.body.error.hidden.days.empty = days 값에는 날짜가 1개 이상 있어야 합니다

journal.window.body.error.hidden.days.list = days 값은 날짜 목록이어야 합니다

journal.window.body.error.hidden.hidden = hidden 값은 true 또는 false여야 합니다

journal.window.body.error.hidden.unreadable = 어느 날을 숨겼는지 내 저널이 읽을 수 없습니다.

journal.window.body.error.hidden.unreadable.detail = 신체 데이터를 숨긴 날을 읽을 수 없습니다

journal.window.body.error.hidden.unsaved = 변경 사항을 저장하지 못했습니다.

journal.window.body.error.invalid.request = 그 값 중 하나를 사용하지 못했습니다.

journal.window.body.error.limit.integer = limit 값은 정수여야 합니다

journal.window.body.error.limit.minimum = limit 값은 1 이상이어야 합니다

journal.window.body.error.month.invalid = 잘못된 월

journal.window.body.error.unreadable = 신체 화면에서 내 저널을 읽지 못했습니다.

journal.window.body.error.window.bounds = 기간에는 유효한 from 및 to ISO 타임스탬프가 필요합니다.

journal.window.body.error.window.order = 기간의 끝은 시작보다 뒤여야 합니다.

journal.window.body.error.window.span = { $quantity ->
       *[other] 기간은 { $maximum_days }일 이하여야 합니다.
    }

journal.window.body.experience.continuing.generic = 이어지는 경험

journal.window.body.experience.continuing.named = 이어지는 { $experience_kind }

journal.window.body.experience.fallback = 경험

journal.window.body.grid.empty = {$date}{ $slot1 }· 아무것도 없음

journal.window.body.grid.held = {$date}{ $slot1 }· 이전 가져오기에 있음

journal.window.body.grid.held.month = {$date}{ $slot1 }· 이전 가져오기에 있는 달에 속함

journal.window.body.grid.hidden = {$date}{ $slot1 }· 내가 숨긴 날

journal.window.body.grid.source.all = { $date } · { $slot1 }, { $slot2 }, { $slot3 }

journal.window.body.grid.source.apple = { $date } · { $slot1 }

journal.window.body.grid.source.apple.oura = { $date } · { $slot1 }, { $slot2 }

journal.window.body.grid.source.apple.strava = { $date } · { $slot1 }, { $slot2 }

journal.window.body.grid.source.list = { $date } · { $sources }

journal.window.body.grid.source.oura = { $date } · { $slot1 }

journal.window.body.grid.source.oura.strava = { $date } · { $slot1 }, { $slot2 }

journal.window.body.grid.source.strava = { $date } · { $slot1 }

journal.window.body.hide.copy.grid.foot.striped.days.are.ones.you.hid = 줄무늬로 표시된 날은 직접 숨긴 날입니다.

journal.window.body.hide.copy.hide.failed.couldn.t.hide.this.day.nothing = 이날을 숨기지 못했습니다. 바뀐 것은 없습니다.

journal.window.body.hide.copy.hide.hide.this.day = 이날 숨기기

journal.window.body.hide.copy.mark.head.you.hid.this.day.s.body = 이날의 신체 데이터를 내가 숨김

journal.window.body.hide.copy.mark.line1.it.s.still.in.your.journal = 데이터는 여전히 내 저널에 있으며, 다시 가져오거나 동기화해도 계속 숨겨집니다.

journal.window.body.hide.copy.mark.line2.search.and.the.activities.page.leave = 검색과 활동 화면에서 제외되며, 연결된 에이전트는 이 데이터에 접근할 수 없습니다. 이날 시작된 밤은 자정이 지난 뒤까지 함께 숨겨집니다.

journal.window.body.hide.copy.mark.unhide.unhide.this.day = 이날 숨김 해제

journal.window.body.hide.copy.no.answer.hide.day = { $day }의 신체 데이터가 이미 숨겨졌을 수 있습니다.

journal.window.body.hide.copy.check = 확인해 보기

journal.window.body.hide.copy.no.answer.unhide.day = { $day }의 신체 데이터 숨김이 이미 해제되었을 수 있습니다.

journal.window.body.hide.copy.no.answer.your.journal.didn.t.answer = 내 저널이 응답하지 않았습니다

journal.window.body.hide.copy.receipt.message.it.stays.hidden.when.you.import = 다시 가져오거나 동기화해도 계속 숨겨집니다.

journal.window.body.hide.copy.receipt.no.search.search.and.connected.agents.may.still = 검색과 연결된 에이전트가 여전히 이 데이터를 찾을 수도 있습니다.

journal.window.body.hide.copy.try.again.try.again = 다시 시도

journal.window.body.hide.copy.unhide.failed.couldn.t.unhide.this.day.nothing = 이날의 숨김을 해제하지 못했습니다. 바뀐 것은 없습니다.

journal.window.body.hide.copy.unhide.unhide = 숨김 해제

journal.window.body.hide.copy.unreadable.your.journal.can.t.read.which = 어느 날을 숨겼는지 내 저널이 읽을 수 없어 여기에 모든 날이 표시되며, 날을 숨기거나 숨김 해제할 수 없습니다. 읽을 수 있을 때까지 검색과 연결된 에이전트에서 신체 데이터가 모두 제외됩니다.

journal.window.body.hide.data.from.day = { $day }의 신체 데이터 숨기기

journal.window.body.hide.data.receipt = { $day }의 신체 데이터를 숨겼습니다.

journal.window.body.hide.data.not.hidden = { $day }의 신체 데이터는 숨겨져 있지 않습니다.

journal.window.body.hide.previous.day.carryover = 내가 숨긴 날인 { $hidden_day_link }부터 이어진 밤이나 운동의 나머지 부분도 여기서 숨겨집니다.

journal.window.body.import.again.apple.health = 새 Apple Health 내보내기 파일에서 다시 가져오면 들어옵니다.

journal.window.body.import.again.dexcom = 지금은 Dexcom Clarity 가져오기 도구가 없으므로 그대로 남습니다.

journal.window.body.import.again.oura = Oura 계정에서 다시 가져오면 들어옵니다.

journal.window.body.import.old.day = 이전{ $slot1 }{$source}{ $slot2 }가져오기에 이날의 신체 데이터가 있습니다. 보관되어 있지만 여기서는 읽지 않습니다.{ $slot3 }{$action}

journal.window.body.import.old.listing = {$source},{ $slot1 }{$span}:{ $slot2 }보관되어 있지만 여기서는 읽지 않습니다.{ $slot3 }{$action}

journal.window.body.import.old.month = 이전{ $slot1 }{$source}{ $slot2 }가져오기에{ $slot3 }{$month}의 신체 데이터가 있습니다. 보관되어 있지만 여기서는 읽지 않으므로 이 페이지에 표시되지 않습니다.{ $slot4 }{$action}

journal.window.body.import.progress.running.days = { $total_quantity ->
       *[other] { $done_quantity ->
           *[other] 아직 실행 중: 전체 { $total_days }일 중 { $done_days }일 완료.
        }
    }

journal.window.body.import.progress.running.empty = 아직 실행 중이며, 아직 저장된 것은 없습니다.

journal.window.body.import.progress.running.entries = { $quantity ->
       *[other] 아직 실행 중: 지금까지 항목 { $entry_count }개를 읽었습니다.
    }

journal.window.body.import.progress.stopped.days = { $total_quantity ->
       *[other] { $done_quantity ->
           *[other] 도중에 중지됨: 전체 { $total_days }일 중 { $done_days }일 완료.
        }
    }

journal.window.body.import.progress.stopped.empty = 도중에 중지되었으며, 아직 저장된 것은 없습니다.

journal.window.body.import.progress.stopped.entries = { $quantity ->
       *[other] 도중에 중지됨: 지금까지 항목 { $entry_count }개를 읽었습니다.
    }

journal.window.body.import.span.counted.days = { $quantity ->
       *[other] { $first }~{ $last }, { $count }일
    }

journal.window.body.import.span.counted.months = { $quantity ->
       *[other] { $first }~{ $last }({ $count }개월)
    }

journal.window.body.import.span.month = {$month}{ $slot1 }(월 단위)

journal.window.body.import.span.unknown = 알 수 없는 기간

journal.window.body.label.late.nap = 늦은 낮잠

journal.window.body.label.long.sleep = 긴 수면

journal.window.body.label.nap = 낮잠

journal.window.body.label.night = 야간

journal.window.body.label.session = 세션

journal.window.body.label.workout = 운동

journal.window.body.link.label.body.overview = 신체 개요 →

journal.window.body.link.label.body.overview.variant2 = ← 신체 개요

journal.window.body.link.label.body.overview.variant3 = 신체 개요

journal.window.body.logged.who.by = 나,{ $slot1 }{$source}에서

journal.window.body.logged.who.you = 나

journal.window.body.message.it.may.already.be.back.in = 이미 내 저널에 돌아와 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.body.message.it.may.already.be.erased.reload = 이미 영구 삭제되었을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.body.message.it.may.already.be.in.the = 이미 휴지통에 들어가 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.body.message.it.s.back.in.your.journal = 내 저널에 돌아왔습니다.

journal.window.body.message.it.s.in.the.trash.you = 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.

journal.window.body.message.it.s.still.in.the.trash = 아직 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.

journal.window.body.message.it.s.still.in.your.journal = 아직 내 저널에 있습니다.

journal.window.body.metric.basal.body.temperature = 기초 체온

journal.window.body.metric.blood.glucose = 혈당

journal.window.body.metric.blood.pressure.diastolic = 이완기 혈압

journal.window.body.metric.blood.pressure.systolic = 수축기 혈압

journal.window.body.metric.body.fat.percentage = 체지방률

journal.window.body.metric.body.mass = 체중

journal.window.body.metric.body.temperature = 체온

journal.window.body.metric.cardiovascular.age = 심혈관 나이

journal.window.body.metric.daily.movement = 일일 활동량

journal.window.body.metric.daily.readiness = 일일 준비도

journal.window.body.metric.daily.resilience = 일일 회복력

journal.window.body.metric.daily.sleep = 일일 수면

journal.window.body.metric.daily.spo2 = 일일 SpO2

journal.window.body.metric.daily.stress = 일일 스트레스

journal.window.body.metric.daily.summary = 일일 요약

journal.window.body.metric.dietary.caffeine = 카페인 섭취량

journal.window.body.metric.dietary.energy.consumed = 섭취 에너지

journal.window.body.metric.dietary.water = 수분 섭취량

journal.window.body.metric.distance.cycling = 자전거 주행 거리

journal.window.body.metric.distance.swimming = 수영 거리

journal.window.body.metric.distance.walking.running = 걷기 및 달리기 거리

journal.window.body.metric.fitness.age = 피트니스 연령

journal.window.body.metric.flights.climbed = 오른 층수

journal.window.body.metric.headache = 두통

journal.window.body.metric.heart.rate = 심박수

journal.window.body.metric.hrv = 심박 변이

journal.window.body.metric.hrv.sdnn = 심박 변이(SDNN)

journal.window.body.metric.hydration = 수분 섭취

journal.window.body.metric.menstrual.cycle.day = 생리 주기 일차

journal.window.body.metric.menstrual.cycle.summary = 생리 주기 요약

journal.window.body.metric.nutrition = 영양

journal.setup.request.unanswered = 응답 없음

journal.setup.request.failed = 이 단계를 마치지 못했습니다. 다시 시도하세요.

journal.window.body.metric.overnight.hrv = 야간 심박 변이

journal.window.body.metric.oxygen.saturation = 혈중 산소 포화도

journal.window.body.metric.respiratory.rate = 호흡수

journal.window.body.metric.resting.heart.rate = 휴식기 심박수

journal.window.body.metric.sleep.scores = 수면 점수

journal.window.body.metric.spo2 = SpO2

journal.window.body.metric.step.count = 걸음 수

journal.window.body.metric.vo2.max = VO2 max

journal.window.body.metric.walking.heart.rate.average = 걷기 평균 심박수

journal.window.body.metric.weight = 체중

journal.window.body.section.heading.counts = 집계

journal.window.body.section.heading.earlier.imports.kept.but.not.read = 이전 가져오기 항목, 보관되어 있지만 여기서는 읽지 않음

journal.window.body.section.heading.every.day.held = 데이터가 있는 모든 날

journal.window.body.section.heading.for.this.date = 이 날짜

journal.window.body.section.heading.imports = 가져오기 항목

journal.window.body.section.heading.logged = 입력한 항목

journal.window.body.section.heading.readings = 측정값

journal.window.body.section.heading.sources.held = 저널에 있는 소스

journal.window.body.section.heading.strava = Strava

journal.window.body.sleep.stage = 수면 단계{ $slot1 }{$stage}

journal.window.body.stage.asleep = 수면

journal.window.body.stage.asleep.core = 코어 수면

journal.window.body.stage.asleep.deep = 깊은 수면

journal.window.body.stage.asleep.light = 얕은 수면

journal.window.body.stage.asleep.rem = REM 수면

journal.window.body.stage.asleep.unspecified = 수면(미분류)

journal.window.body.stage.awake = 깨어 있음

journal.window.body.stage.in.bed = 침대에 누워 있음

journal.window.body.status.text.couldn.t.load.body.day = 이날의 신체 데이터를 불러오지 못했습니다

journal.window.body.status.text.couldn.t.load.your.body.data = 신체 데이터를 불러오지 못했습니다

journal.window.body.strava.commute = 통근

journal.window.body.strava.distance = {$distance}{ $slot1 }km

journal.window.body.strava.duration.hours = {$hours}{ $slot1 }시간

journal.window.body.strava.duration.minutes = {$minutes}{ $slot1 }분

journal.window.body.strava.duration.time = {$hours}{ $slot1 }시간{ $slot2 }{$minutes}{ $slot3 }분

journal.window.body.strava.elevation = 누적 상승 고도{ $slot1 }{$metres}{ $slot2 }m

journal.window.body.strava.energy = {$value}{ $slot1 }kcal

journal.window.body.strava.heart = 평균 심박수{ $slot1 }{$average}, 최대{ $slot2 }{$maximum}{ $slot3 }bpm

journal.window.body.strava.heart.average = 평균 심박수{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.heart.maximum = 최대 심박수{ $slot1 }{$value}{ $slot2 }bpm

journal.window.body.strava.manual = 직접 입력함

journal.window.body.strava.moving.hours = 이동 시간 { $hours }시간

journal.window.body.strava.moving.minutes = 이동 시간 { $minutes }분

journal.window.body.strava.moving.time = 이동 시간 { $hours }시간 { $minutes }분

journal.window.body.strava.power = 평균 파워{ $slot1 }{$average}{ $slot2 }W, 가중{ $slot3 }{$weighted}{ $slot4 }W

journal.window.body.strava.power.average = 평균 파워{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.power.weighted = 가중 파워{ $slot1 }{$value}{ $slot2 }W

journal.window.body.strava.workout = 운동

journal.window.body.title.couldn.t.erase.that.workout = 그 운동을 영구 삭제하지 못했습니다

journal.window.body.title.couldn.t.move.that.to.the = 휴지통으로 옮기지 못했습니다

journal.window.body.title.couldn.t.recover.that.workout = 그 운동을 복원하지 못했습니다

journal.window.body.title.delete.this.workout = 이 운동을 삭제하시겠습니까?

journal.window.body.title.erase.this.workout.now = 이 운동을 지금 영구 삭제하시겠습니까?

journal.window.body.title.moved.to.the.trash = 휴지통으로 이동됨

journal.window.body.title.workout.erased.from.your.journal = 내 저널에서 운동이 영구 삭제됨

journal.window.body.title.workout.recovered = 운동이 복원됨

journal.window.body.title.your.journal.didn.t.answer = 내 저널이 응답하지 않았습니다

journal.window.body.visible.text.nothing.for.this.day = 이날은 아무것도 없습니다.

journal.window.body.visible.text.part.of.this.day.couldn.t = 이날의 일부를 읽지 못했습니다.

journal.window.body.visible.text.strava = · Strava

journal.window.body.visible.text.strava.variant2 = Strava

journal.window.body.window.explanation.your.body.brought.into.your.journal = 내 저널로 가져온 내 신체 데이터.

journal.window.body.window.state.text.loading.body.data = 신체 데이터를 불러오는 중…

journal.window.body.window.state.text.loading.body.day = 이날의 신체 데이터를 불러오는 중…

journal.window.body.workout.copy.again.importing.a.strava.download.again.brings = Strava 다운로드 파일을 다시 가져오면 이 운동이 돌아옵니다. 숨긴 날은 다시 가져와도 계속 숨겨집니다.

journal.window.body.workout.copy.back.back = 뒤로

journal.window.body.workout.copy.cancel.cancel = 취소

journal.window.body.workout.copy.erase.now.erase.now = 지금 영구 삭제

journal.window.body.workout.copy.move.to.trash.move.to.trash = 휴지통으로 옮기기

journal.window.body.workout.copy.open.trash.open.trash = 휴지통 열기

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and = 이 운동은 지금 내 저널에서 사라지며 복원할 수 없습니다.

journal.window.body.workout.copy.reach.it.leaves.your.journal.now.and.variant2 = 이 운동은 지금 내 저널에서 휴지통으로 이동해 대기한 뒤 영구 삭제됩니다. 그전까지 복원할 수 있습니다.

journal.window.body.workout.copy.recover.recover = 복원

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from = 내 저널의 다른 곳에서 이 운동으로 만든 활동, 요약, 개체는 영구 삭제되지 않으며 여전히 이 운동을 언급할 수 있습니다.

journal.window.body.workout.copy.stays.activities.summaries.and.entities.made.from.variant2 = 내 저널의 다른 곳에서 이 운동으로 만든 활동, 요약, 개체는 그 자리에 남으며 여전히 이 운동을 언급할 수 있습니다.

journal.window.body.workout.delete.name = { $workout_name } 삭제

journal.window.body.workout.strava.additional.count = { $quantity ->
       *[other] 그 밖의 Strava 항목 · { $count }개
    }

journal.window.body.workout.strava.figures = Strava 수치: { $figures }

journal.window.body.workout.trash.recovers.until.when = { $when ->
        [today] 복원하지 않으면 오늘 영구 삭제됩니다.
        [tomorrow] 복원하지 않으면 내일 영구 삭제됩니다.
       *[date] 복원하지 않으면 { $erase_day }에 영구 삭제됩니다.
    }

journal.window.import.accessible.label.notebook = 노트

journal.window.import.accessible.name.choose.file.to.upload = 업로드할 파일 선택

journal.window.import.accessible.name.close = 닫기

journal.window.import.accessible.name.filter.by.month = 월별 필터

journal.window.import.answer.yes = 예

journal.window.import.apple.export.too.large = 이 내보내기 파일은 이 페이지에서 업로드할 수 있는 최대 크기인 4.3 { $slot1 }보다 큽니다. 대신 다음을 실행하세요: { $slot2 }

journal.window.import.apple.words.cancel.cancel = 취소

journal.window.import.apple.words.keeps.running.this.keeps.running.if.you.close = 이 페이지를 닫아도 계속 실행됩니다. 이력이 길면 한 시간 이상 걸릴 수 있습니다.

journal.window.import.apple.words.reading.reading.your.export = 내보내기 파일을 읽는 중…

journal.window.import.body.facet.apple.ask.make.body = 운동, 수면 및 기타 신체 데이터를 위한 신체 패싯을 만드시겠습니까?

journal.window.import.body.facet.apple.ask.named = 운동, 수면 및 기타 신체 데이터를 직접 이름을 붙인 { $facet_name } 패싯에 정리하시겠습니까?

journal.window.import.body.facet.apple.ask.unmute = 신체 패싯이 일시 중지되어 있습니다. 운동, 수면 및 기타 신체 데이터를 위해 다시 켜시겠습니까?

journal.window.import.body.facet.apple.files.named = 활동 화면에 이미 있는 항목을 포함해 이 내보내기 파일의 모든 내용을 { $facet_name } 패싯에 정리합니다. 그중 최대 몇 개가 옮겨질 수 있는지는 미리보기에 나옵니다.

journal.window.import.body.facet.apple.no.means = 아니요를 선택하면 새 운동과 수면이 활동 화면에 표시되지 않으며, 일부 패싯만 볼 수 있는 에이전트는 이를 볼 수 없습니다. 검색과 신체 화면에는 계속 표시됩니다.

journal.window.import.body.facet.apple.none.hint = 이 가져오기의 새 운동과 수면은 활동 화면에 표시되지 않고, 일부 패싯으로 제한된 에이전트에는 보이지 않습니다. 검색과 신체 화면에는 계속 표시됩니다.

journal.window.import.body.facet.shared.answer.failed = 답변을 저장하지 못했습니다. 다시 시도하세요.

journal.window.import.body.facet.shared.ask.make.body = 운동을 위한 신체 패싯을 만드시겠습니까?

journal.window.import.body.facet.shared.ask.named = 운동을 직접 이름을 붙인 { $facet_name } 패싯에 정리하시겠습니까?

journal.window.import.body.facet.shared.ask.unmute = 신체 패싯이 일시 중지되어 있습니다. 운동을 위해 다시 켜시겠습니까?

journal.window.import.body.facet.shared.files.named = 활동 화면에 이미 있는 운동을 포함해 이 다운로드 파일의 모든 운동을 { $facet_name } 패싯에 정리합니다. 그중 몇 개가 옮겨지는지는 미리보기에 나옵니다.

journal.window.import.body.facet.shared.heading = 패싯

journal.window.import.body.facet.shared.no = 아니요

journal.window.import.body.facet.shared.no.means = 아니요를 선택하면 새 운동이 활동 화면에 표시되지 않고, 운동에서 사람이나 사물을 찾아내지 않으며, 일부 패싯만 볼 수 있는 에이전트는 이를 볼 수 없습니다. 검색과 신체 화면에는 계속 표시됩니다.

journal.window.import.body.facet.shared.none.hint = 이 가져오기의 새 운동은 활동 화면에 표시되지 않고, 운동에서 사람이나 사물을 찾아내지 않으며, 일부 패싯으로 제한된 에이전트에는 보이지 않습니다. 검색과 신체 화면에는 계속 표시됩니다.

journal.window.import.body.facet.shared.none.option = 패싯 없음

journal.window.import.body.facet.shared.offer.changed = 패싯 질문을 본 뒤에 그 질문이 바뀌어 답변이 저장되지 않았습니다. 이제 카드에 현재 상태가 표시됩니다.

journal.window.import.body.facet.shared.this.import = 이 가져오기의 패싯

journal.window.import.body.facet.shared.unanswered = 먼저 패싯 질문에 답한 다음 다시 미리 보세요.

journal.window.import.body.facet.shared.yes = 예

journal.window.import.body.history.busy = { $reason }{ $slot1 }그 가져오기가 끝나면 내보내기 파일을 다시 가져오세요.

journal.window.import.body.history.carried = 완료되기 전에 중지되었습니다.{ $slot1 }{ $time } 가져오기가 이어서 진행했습니다.

journal.window.import.body.history.carried.running = 완료되기 전에 중지되었습니다. 지금 실행 중인{ $slot1 }{ $time } 가져오기가 이어서 진행합니다.

journal.window.import.body.history.followed.done = 완료되기 전에 중지되었습니다.{ $slot1 }{ $time }{ $slot2 }가져오기가 그 뒤에 실행되었습니다.

journal.window.import.body.history.followed.running = 완료되기 전에 중지되었습니다.{ $slot1 }{ $time }{ $slot2 }가져오기가 지금 실행 중입니다.

journal.window.import.body.history.partly.saved.many = 내 저널에서 저장을 마치지 못한 부분이{ $slot1 }{ $count }개 있습니다. 어떤 { $slot2 } 내보내기 파일이든 다시 가져오면 그 부분을 다시 시도합니다.

journal.window.import.body.history.partly.saved.one = 내 저널에서 저장을 마치지 못한 부분이 1개 있습니다. 어떤 { $slot1 } 내보내기 파일이든 다시 가져오면 그 부분을 다시 시도합니다.

journal.window.import.body.history.partly.saved.unknown = 내 저널의 일부가 저장을 마치지 못했습니다. 어떤 { $slot1 } 내보내기 파일이든 다시 가져오면 그 부분을 다시 시도합니다.

journal.window.import.body.history.stopped.default = 완료되기 전에 중지되었습니다. 마치려면 내보내기 파일을 다시 가져오세요.

journal.window.import.body.history.time.label = { $month }{ $slot1 }{ $day }일{ $slot2 }{ $clock }

journal.window.import.body.label.didnt.start = 시작되지 않음

journal.window.import.body.label.failed = 가져오지 못함

journal.window.import.body.label.partly.saved = 일부 저장됨

journal.window.import.body.label.saved = 저장됨

journal.window.import.body.label.stopped = 중지됨

journal.window.import.body.phase.words.place.sorting.what.it.read = 읽은 내용 분류 중

journal.window.import.body.phase.words.repair.checking.what.an.earlier.import.left = 이전 가져오기가 남긴 항목 확인 중

journal.window.import.body.phase.words.retry.trying.again.what.didn.t.save = 저장되지 않은 항목 다시 시도 중

journal.window.import.body.phase.words.scan.reading.your.export = 내보내기 파일 읽는 중

journal.window.import.body.phase.words.write.saving = 저장 중

journal.window.import.body.status.reason.busy = 다른 { $slot1 } 가져오기가 실행 중이어서 이 가져오기는 시작되지 않았습니다.

journal.window.import.body.status.reason.disk.full = 완료되기 전에 내 저널이 실행되는 컴퓨터의 디스크가 가득 찼습니다.

journal.window.import.body.status.reason.export.incomplete = 이 내보내기 파일이 불완전해 보여 아무것도 저장하지 않았습니다. { $slot1 }에서 다시 내보낸 다음 새 사본을 가져오세요.

journal.window.import.body.status.reason.export.too.large = 이 내보내기 파일은 압축을 풀면 가져오기 한 번에 읽을 수 있는 최대 크기인 68.7 { $slot1 }보다 큽니다.

journal.window.import.body.status.reason.export.unreadable = 이 내보내기 파일을 읽지 못했습니다. { $slot1 }에서 다시 내보낸 다음 새 사본을 가져오세요.

journal.window.import.body.status.reason.facet = 이 가져오기에 선택한 패싯이 일시 중지되었거나 없어져 아무것도 가져오지 않았습니다.

journal.window.import.body.status.reason.go.ahead = 진행해도 된다는 승인을 받지 않아 아무것도 가져오지 않았습니다.

journal.window.import.body.status.reason.no.room = 내 저널이 실행되는 컴퓨터에 가져오기를 시작할 공간이 없어 아무것도 가져오지 않았습니다. 공간을 확보한 다음 내보내기 파일을 다시 가져오세요.

journal.window.import.body.status.reason.not.started = 가져오기가 시작되지 않아 아무것도 가져오지 않았습니다.

journal.window.import.body.status.reason.not.this.import = 이 가져오기에는 그 내보내기 파일이 없어 아무것도 가져오지 않았습니다.

journal.window.import.body.status.reason.other = 완료되기 전에 중지되었습니다.

journal.window.import.body.status.reason.permission = 저널에 내보내기 파일을 열 권한이 없었습니다.

journal.window.import.body.status.reason.preview.again = 미리보기 뒤에 패싯, 시간대 또는 내보내기 파일이 바뀌어 아무것도 가져오지 않았습니다. { $slot1 } 카드에서 내보내기 파일을 다시 가져오세요.

journal.window.import.body.status.reason.whole.export = { $slot1 } 가져오기는 항상 내보내기 파일 전체를 읽으므로 아무것도 가져오지 않았습니다.

journal.window.import.body.status.reason.windows.not.saving = 내 저널의 너무 많은 부분을 연달아 저장하지 못해 중지되었습니다.

journal.window.import.body.status.stop.disk = { $reason }{ $slot1 }공간을 확보한 다음 내보내기 파일을 다시 가져오세요.

journal.window.import.body.status.stop.resume = { $reason }{ $slot1 }마치려면 내보내기 파일을 다시 가져오세요.

journal.window.import.body.status.upload.limit.mac = 이 내보내기 파일은 이 페이지에서 업로드할 수 있는 최대 크기인 4.3 { $slot1 }보다 큽니다. 대신 저널 앱의 journal 메뉴에서 관리자 터미널 열기를 선택하고 다음을 실행하세요: { $slot2 }

journal.window.import.body.status.upload.limit.other = 이 내보내기 파일은 이 페이지에서 업로드할 수 있는 최대 크기인 4.3 { $slot1 }보다 큽니다. 대신 내 저널이 실행되는 컴퓨터의 터미널에서 다음을 실행하세요: { $slot2 }

journal.window.import.bulk.keep.file = 이 파일의 사본 보관

journal.window.import.bulk.keep.zip = 전체 { $slot1 } 사본 보관

journal.window.import.bulk.paused = 이전 날짜 처리가 일시 중지되었습니다. 그 날짜들은 재개할 때까지 대기합니다.

journal.window.import.bulk.thoughts.zero = 생각 0개

journal.window.import.button.label.check.status = 상태 확인

journal.window.import.button.label.choose.folder = 폴더 선택

journal.window.import.button.label.next = 다음

journal.window.import.button.label.prev = 이전

journal.window.import.button.label.preview.import = 가져오기 미리보기

journal.window.import.button.label.validate = 유효성 검사

journal.window.import.catalog.empty = "{ $query }"에 맞는 가져오기 도구가 없습니다.

journal.window.import.catalog.facets.aria = 분류별로 가져오기 도구 필터링

journal.window.import.catalog.heading = 앱 또는 내보내기 파일에서 가져오기

journal.window.import.catalog.reset = 모든 가져오기 도구 표시

journal.window.import.catalog.search.aria = 가져오기 도구 검색

journal.window.import.catalog.search.clear = 검색 지우기

journal.window.import.catalog.search.placeholder = 앱 또는 형식 검색…

journal.window.import.column.heading.entries = 항목

journal.window.import.column.heading.file = 파일

journal.window.import.column.heading.imported.at = 가져온 시각

journal.window.import.column.heading.imported.to = 들어간 날짜

journal.window.import.column.heading.source = 소스

journal.window.import.column.heading.status = 상태

journal.window.import.consent.import.removal.erasenow.erase.now = 지금 영구 삭제

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and = 감지된 개체에서도 이 가져오기의 참조가 삭제되고, 여기서 나온 목소리 샘플은 아는 목소리에서 빠집니다. 직접 돌보는 개체는 남으며, 내 저널이 그 개체에 대해 쓴 내용은 여전히 이 가져오기를 언급할 수 있습니다.

journal.window.import.consent.import.removal.found.detected.entities.drop.it.too.and.variant2 = 감지된 개체에서도 이 가져오기의 참조가 삭제되고, 여기서 나온 목소리 샘플은 아는 목소리에서 빠집니다. 직접 돌보는 개체는 영구 삭제되지 않으며, 내 저널이 그 개체에 대해 쓴 내용은 여전히 이 가져오기를 언급할 수 있습니다.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and = 감지된 개체에서도 이 가져오기들의 참조가 삭제되고, 여기서 나온 목소리 샘플은 아는 목소리에서 빠집니다. 직접 돌보는 개체는 남으며, 내 저널이 그 개체에 대해 쓴 내용은 여전히 이 가져오기들을 언급할 수 있습니다.

journal.window.import.consent.import.removal.foundmany.detected.entities.drop.them.too.and.variant2 = 감지된 개체에서도 이 가져오기들의 참조가 삭제되고, 여기서 나온 목소리 샘플은 아는 목소리에서 빠집니다. 직접 돌보는 개체는 영구 삭제되지 않으며, 내 저널이 그 개체에 대해 쓴 내용은 여전히 이 가져오기들을 언급할 수 있습니다.

journal.window.import.consent.import.removal.lead.this.erases.the.import.s.own = 이 가져오기에 속한 다음 항목을 영구 삭제합니다:

journal.window.import.consent.import.removal.lead.this.moves.the.import.s.own = 이 가져오기에 속한 다음 항목을 옮깁니다:

journal.window.import.consent.import.removal.movetotrash.move.to.trash = 휴지통으로 옮기기

journal.window.import.consent.import.removal.ownmany.this.erases.each.import.s.own = 각 가져오기에 속한 구간, 보관된 원본 파일이 있으면 그 파일, 가져오기 기록의 해당 행을 영구 삭제합니다.

journal.window.import.consent.import.removal.ownmany.this.moves.each.import.s.own = 각 가져오기에 속한 구간, 보관된 원본 파일이 있으면 그 파일, 가져오기 기록의 해당 행을 옮깁니다.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and = 이 가져오기는 지금 내 저널에서 사라지며 복원할 수 없습니다.

journal.window.import.consent.import.removal.reach.it.leaves.your.journal.now.and.variant2 = 이 가져오기는 지금 내 저널에서 휴지통으로 이동해 대기한 뒤 영구 삭제됩니다. 그전까지 복원할 수 있습니다.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and = 이 가져오기들은 지금 내 저널에서 사라지며 복원할 수 없습니다.

journal.window.import.consent.import.removal.reachmany.they.leave.your.journal.now.and.variant2 = 이 가져오기들은 지금 내 저널에서 휴지통으로 이동해 대기한 뒤 영구 삭제됩니다. 그전까지 각각 복원할 수 있습니다.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in = 이 가져오기들이 가져온 내용 중 일부는 내 저널의 이전 가져오기가 먼저 가져온 것이어서 남을 수 있습니다. 그 내용은 이전 가져오기를 삭제할 때 함께 사라집니다.

journal.window.import.consent.import.removal.sharedset.some.of.what.they.brought.in.variant2 = 이 가져오기들이 가져온 내용 중 일부는 내 저널의 이전 가져오기가 먼저 가져온 것이어서 영구 삭제되지 않고 남을 수 있습니다. 그 내용은 이전 가져오기를 삭제할 때 함께 사라집니다.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in = 이 가져오기가 가져온 내용 중 일부는 내 저널의 이전 가져오기가 먼저 가져온 것이어서 남을 수 있습니다. 그 내용은 이전 가져오기를 삭제할 때 함께 사라집니다.

journal.window.import.consent.import.removal.sharedunknown.some.of.what.it.brought.in.variant2 = 이 가져오기가 가져온 내용 중 일부는 내 저널의 이전 가져오기가 먼저 가져온 것이어서 영구 삭제되지 않고 남을 수 있습니다. 그 내용은 이전 가져오기를 삭제할 때 함께 사라집니다.

journal.window.import.consent.import.removal.stays.activities.made.from.it.drop.it = 이 가져오기로 만든 활동에서는 지금 그 참조가 삭제되고, 해당 날짜와 주의 정리 글은 검색에서 빠집니다. 그런 다음 내 저널이 남은 내용으로, 선택한 생각 방식을 써서 정리 글을 다시 작성합니다.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from = 내 저널의 다른 곳에서 이 가져오기로 만든 활동, 요약, 개체는 영구 삭제되지 않으며 여전히 이 가져오기를 언급할 수 있습니다.

journal.window.import.consent.import.removal.staysbody.activities.summaries.and.entities.made.from.variant2 = 내 저널의 다른 곳에서 이 가져오기로 만든 활동, 요약, 개체는 그 자리에 남으며 여전히 이 가져오기를 언급할 수 있습니다.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from = 내 저널의 다른 곳에서 이 가져오기들로 만든 활동, 요약, 개체는 영구 삭제되지 않으며 여전히 이 가져오기들을 언급할 수 있습니다.

journal.window.import.consent.import.removal.staysbodymany.activities.summaries.and.entities.made.from.variant2 = 내 저널의 다른 곳에서 이 가져오기들로 만든 활동, 요약, 개체는 그 자리에 남으며 여전히 이 가져오기들을 언급할 수 있습니다.

journal.window.import.consent.import.removal.staysmany.activities.made.from.them.drop.them = 이 가져오기들로 만든 활동에서는 지금 그 참조가 삭제되고, 해당 날짜와 주의 정리 글은 검색에서 빠집니다. 그런 다음 내 저널이 남은 내용으로, 선택한 생각 방식을 써서 정리 글을 다시 작성합니다.

journal.window.import.consent.import.removal.title.delete.this.import = 이 가져오기를 삭제하시겠습니까?

journal.window.import.consent.import.removal.title.erase.this.import.now = 이 가져오기를 지금 영구 삭제하시겠습니까?

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.and = 이 가져오기가 가져온 내용은 모두 내 저널의 이전 가져오기가 먼저 가져온 것이어서 영구 삭제되지 않고 남습니다. 그 내용은 이전 가져오기를 삭제할 때 함께 사라집니다.

journal.window.import.consent.import.removal.tooknothing.everything.it.brought.in.stays.because = 이 가져오기가 가져온 내용은 모두 내 저널의 이전 가져오기가 먼저 가져온 것이어서 남습니다. 그 내용은 이전 가져오기를 삭제할 때 함께 사라집니다.

journal.window.import.consent.removal.again.apple.health.erase = Apple Health 내보내기 파일에는 매번 전체 이력이 들어 있으므로, 다시 가져오면 이 작업으로 영구 삭제한 내용이 돌아옵니다.

journal.window.import.consent.removal.again.apple.health.move = Apple Health 내보내기 파일에는 매번 전체 이력이 들어 있으므로, 다시 가져오면 이 작업으로 삭제한 내용이 돌아옵니다.

journal.window.import.consent.removal.again.oura.erase = Oura 동기화는 이 작업으로 영구 삭제한 내용을 제외합니다. 해당 날짜를 지정해 요청한 동기화는 그 내용을 다시 가져옵니다.

journal.window.import.consent.removal.again.oura.move = Oura 동기화는 이 작업으로 삭제한 내용을 제외합니다. 해당 날짜를 지정해 요청한 동기화는 그 내용을 다시 가져옵니다.

journal.window.import.consent.removal.again.strava.erase = Strava 다운로드 파일을 다시 가져오면 이 작업으로 영구 삭제한 운동이 돌아옵니다.

journal.window.import.consent.removal.again.strava.move = Strava 다운로드 파일을 다시 가져오면 이 작업으로 삭제한 운동이 돌아옵니다.

journal.window.import.consent.removal.multiple.erase = { $quantity ->
       *[other] 가져오기 { $import_count }건을 지금 영구 삭제하시겠습니까?
    }

journal.window.import.consent.removal.multiple.move = { $quantity ->
       *[other] 가져오기 { $import_count }건을 삭제하시겠습니까?
    }

journal.window.import.consent.removal.never.started.many = 시작된 적이 없어 내 저널에 아무것도 가져오지 않았습니다.

journal.window.import.consent.removal.never.started.one = 시작된 적이 없어 내 저널에 아무것도 가져오지 않았습니다.

journal.window.import.consent.removal.never.started.own.erase = 각 가져오기에 보관된 원본 파일이 있으면 그 파일과 가져오기 기록의 해당 행을 영구 삭제합니다.

journal.window.import.consent.removal.never.started.own.move = 각 가져오기에 보관된 원본 파일이 있으면 그 파일과 가져오기 기록의 해당 행을 옮깁니다.

journal.window.import.consent.removal.storage.total = 총 크기: { $storage }

journal.window.import.content.fallback.activity.numbered = 활동 { $number }

journal.window.import.content.fallback.audio = 오디오 가져오기

journal.window.import.content.fallback.conversation.numbered = 대화 { $number }

journal.window.import.content.fallback.conversation.segment = 대화 구간

journal.window.import.content.fallback.event.untitled = 제목 없는 일정

journal.window.import.content.fallback.image = 이미지 가져오기

journal.window.import.content.fallback.note = 메모

journal.window.import.content.month.heading.count = { $quantity ->
       *[other] { $year }년 { $month }, 항목 { $count }개
    }

journal.window.import.content.speaker.assistant = 어시스턴트

journal.window.import.content.speaker.human = 사람

journal.window.import.content.speaker.unknown = 알 수 없음

journal.window.import.content.speaker.you = 나

journal.window.import.content.type.audio = 오디오

journal.window.import.content.type.conversation = 채팅

journal.window.import.content.type.document = 문서

journal.window.import.content.type.event = 일정

journal.window.import.content.type.highlight.group = 하이라이트

journal.window.import.content.type.image = 이미지

journal.window.import.content.type.note = 메모

journal.window.import.content.type.pdf = PDF

journal.window.import.day.one.conflicts = 버전이 충돌하는 항목

journal.window.import.day.one.damaged = 읽지 못한 첨부 파일

journal.window.import.day.one.files = 내 저널이 이 { $slot2 }의 파일을 읽지 못했습니다. 새 { $slot1 } 내보내기 파일로 시도하세요.

journal.window.import.day.one.future = 날짜가 오늘 이후인 항목

journal.window.import.day.one.identity = { $slot1 } ID가 없는 항목

journal.window.import.day.one.invalid = 내 저널이 이 내보내기 파일의 항목을 읽지 못했습니다. 새 { $slot1 } 내보내기 파일로 시도하세요.

journal.window.import.day.one.matched = 이미 내 저널에 있는 항목

journal.window.import.day.one.missing = 내보내기 파일에 없는 첨부 파일

journal.window.import.day.one.removed = 이전에 제거한 항목

journal.window.import.day.one.saved = 내 저널이 { $slot1 } 항목 하나를 어디에 저장했는지 알 수 없었습니다.

journal.window.import.day.one.size = 이 내보내기 파일은 너무 커서 읽을 수 없습니다. 더 작은 { $slot1 } 내보내기 파일로 시도하세요.

journal.window.import.day.one.unlinked = 일치하는 항목이 없는 파일

journal.window.import.day.one.unplaced = 사용할 수 있는 날짜가 없는 항목

journal.window.import.day.one.unsupported = 내 저널이 읽을 수 없는 형식의 첨부 파일

journal.window.import.day.one.verify = 내 저널이 이 내보내기 파일의 첨부 파일 하나를 검증하지 못했습니다.

journal.window.import.day.one.version = 내 저널은 형식 버전 1.0의 { $slot1 } { $slot2 } 내보내기 파일을 읽을 수 있습니다.

journal.window.import.daylio.added = { $count ->
       *[other] 항목 { $count }개가 추가되었습니다.
    }

journal.window.import.daylio.choice.add = { $sample } 항목을 별도 항목으로 추가

journal.window.import.daylio.choice.edit = { $sample } 항목을 이 Daylio 항목으로 업데이트

journal.window.import.daylio.choice.include = { $sample } 항목 가져오기

journal.window.import.daylio.choice.keep = { $sample } 항목은 이미 내 저널에 있는 것을 유지

journal.window.import.daylio.choice.keep.on = 이 항목을 { $when } 시각에 그대로 두기

journal.window.import.daylio.choice.move.to = 이 항목을 { $when } 시각으로 이동

journal.window.import.daylio.choice.omit = { $sample } 항목 제외

journal.window.import.daylio.choice.replace = { $sample } 항목을 이 미리보기에 표시된 시각으로 이동합니다.

journal.window.import.daylio.conflict = 해당 날짜들이 변경되었습니다. 아무것도 쓰지 않았습니다.

journal.window.import.daylio.days = { $count ->
       *[other] { $count }일.
    }

journal.window.import.daylio.edited = { $count ->
       *[other] 항목 { $count }개가 업데이트되었습니다.
    }

journal.window.import.daylio.fold.ask = { $when } 시각이 두 번 있었습니다. 어느 쪽입니까?

journal.window.import.daylio.fold.earlier = 앞의 시각

journal.window.import.daylio.fold.later = 뒤의 시각

journal.window.import.daylio.interrupted = 가져오기가 완료되기 전에 중지되었습니다. 파일이 아직 여기 있으므로 다시 시도할 수 있습니다.

journal.window.import.daylio.kept = 원본 파일은 내 저널에 남습니다.

journal.window.import.daylio.moved = { $count ->
       *[other] 항목 { $count }개가 이동되었습니다.
    }

journal.window.import.daylio.page = 페이지

journal.window.import.daylio.review.add = { $count ->
       *[other] 추가할 항목 { $count }개.
    }

journal.window.import.daylio.review.move = { $count ->
       *[other] 이동할 항목 { $count }개.
    }

journal.window.import.daylio.review.omit = { $count ->
       *[other] 제외할 항목 { $count }개.
    }

journal.window.import.daylio.review.update = { $count ->
       *[other] 업데이트할 항목 { $count }개.
    }

journal.window.import.daylio.row.date = 항목 { $record }의 날짜를 읽지 못했습니다.

journal.window.import.daylio.row.fields = 항목 { $record }의 열 개수가 CSV 헤더와 다릅니다.

journal.window.import.daylio.row.gap = 항목 { $record }의 시각은 선택한 시간대에서 시계가 건너뛴 시각입니다.

journal.window.import.daylio.row.time = 항목 { $record }의 시각을 읽지 못했습니다.

journal.window.import.daylio.selection = 가져오기 선택 항목 중 하나를 더 이상 사용할 수 없습니다. 선택 항목을 검토하고 다시 시도하세요.

journal.window.import.daylio.skipped = { $count ->
       *[other] 항목 { $count }개가 제외되었습니다.
    }

journal.window.import.daylio.stale = 이 미리보기가 더 이상 내 저널과 일치하지 않습니다. 가져오기를 다시 검토하세요.

journal.window.import.daylio.unchanged = 새로 추가된 항목이 없습니다.

journal.window.import.daylio.zone = 시간대

journal.window.import.daylio.zone.unknown = { $zone } 시간대를 인식할 수 없습니다.

journal.window.import.detail.audio.gap.part = 녹음 파일의 { $start }~{ $end } 부분

journal.window.import.detail.audio.gap.recording = { $recorded } 녹음 파일의 { $start }~{ $end } 부분

journal.window.import.detail.audio.gap.said = { $quantity ->
       *[other] 녹음 파일 { $count }개에서 일부를 읽지 못해 그 부분은 내 저널에 없습니다. 나머지 부분은 내 저널에 있습니다.
    }

journal.window.import.detail.audio.gap.step.app = { $app }에 원본이 아직 있으면 거기서 재생하여 빠진 부분을 확인하세요. 내 저널은 다시 시도하지 않습니다.

journal.window.import.detail.audio.gap.step.file = 원본이 아직 있으면 재생하여 빠진 부분을 확인하세요. 내 저널은 다시 시도하지 않습니다.

journal.window.import.detail.content.attendees = { $quantity ->
       *[other] 참석자 { $count }명
    }

journal.window.import.detail.content.duration.minutes = { $minutes }분

journal.window.import.detail.content.highlights = { $quantity ->
       *[other] 하이라이트 { $count }개
    }

journal.window.import.detail.content.messages = { $quantity ->
       *[other] 메시지 { $count }개
    }

journal.window.import.detail.content.summary.count = { $quantity ->
       *[other] { $source_name }, 항목 { $count }개
    }

journal.window.import.detail.count.entities = { $quantity ->
       *[other] 개체 { $count }개
    }

journal.window.import.detail.count.entries = { $quantity ->
       *[other] 항목 { $count }개
    }

journal.window.import.detail.count.files = { $quantity ->
       *[other] 파일 { $count }개
    }

journal.window.import.detail.details.label = 세부 정보

journal.window.import.detail.duration.completed.day = { $quantity ->
       *[other] { $count }일 만에 완료됨
    }

journal.window.import.detail.duration.completed.hour = { $quantity ->
       *[other] { $count }시간 만에 완료됨
    }

journal.window.import.detail.duration.completed.minute = { $quantity ->
       *[other] { $count }분 만에 완료됨
    }

journal.window.import.detail.duration.completed.short = 1분 이내에 완료됨

journal.window.import.detail.duration.elapsed.day = { $quantity ->
       *[other] { $count }일
    }

journal.window.import.detail.duration.elapsed.hour = { $quantity ->
       *[other] { $count }시간
    }

journal.window.import.detail.duration.elapsed.minute = { $quantity ->
       *[other] { $count }분
    }

journal.window.import.detail.duration.elapsed.short = 1분 미만

journal.window.import.detail.failed.lead.detect = 파일을 확인하는 중에 이 가져오기가 실패했습니다.

journal.window.import.detail.failed.lead.execution = 파일을 처리하는 중에 이 가져오기가 실패했습니다.

journal.window.import.detail.failed.lead.generic = 처리하는 중에 이 가져오기가 실패했습니다.

journal.window.import.detail.failed.lead.publication = 내 저널에 저장하는 중에 이 가져오기가 실패했습니다.

journal.window.import.detail.failed.lead.timeout = 이 가져오기는 끝나기 전에 시간이 초과되었습니다.

journal.window.import.detail.heading.timestamp = 가져오기: { $date } · { $clock_time }

journal.window.import.detail.merge.body.days.hidden = { $quantity ->
       *[other] 내보내기 파일에서 신체 데이터 { $count }일 치가 숨겨져 있었으므로 이 저널에서도 숨겨집니다.
    }

journal.window.import.detail.merge.clock.hours = { $quantity ->
       *[other] { $source } 데이터 { $count }시간분이 잘못된 시각에 표시될 수 있습니다. 이 저널에 있는 { $source } 데이터의 시간대와 다른 시간대로 저장되었기 때문입니다.
    }

journal.window.import.detail.merge.clock.under.hour = 1시간 미만의 { $source } 데이터가 잘못된 시각에 표시될 수 있습니다. 이 저널에 있는 { $source } 데이터의 시간대와 다른 시간대로 저장되었기 때문입니다.

journal.window.import.detail.merge.copied = { $quantity ->
       *[other] { $count }개 복사됨
    }

journal.window.import.detail.merge.entities.created = { $quantity ->
       *[other] { $count }개 생성됨
    }

journal.window.import.detail.merge.entities.merged = { $quantity ->
       *[other] { $count }개 합쳐짐
    }

journal.window.import.detail.merge.errored = { $quantity ->
       *[other] { $count }개 오류
    }

journal.window.import.detail.merge.facets.created = { $quantity ->
       *[other] { $count }개 생성됨
    }

journal.window.import.detail.merge.facets.merged = { $quantity ->
       *[other] { $count }개 합쳐짐
    }

journal.window.import.detail.merge.imports.copied = { $quantity ->
       *[other] { $count }개 복사됨
    }

journal.window.import.detail.merge.imports.skipped = { $quantity ->
       *[other] { $count }개 건너뜀
    }

journal.window.import.detail.merge.links.left.out = { $quantity ->
       *[other] 개체 연결 { $count }개 제외됨
    }

journal.window.import.detail.merge.owner.collision = 이 저널의 소유자는 { $journal_owner } 님이며, 가져온 저널에는 { $archive_owner } 님이 소유자로 표시되어 있습니다. 이 저널의 소유자는 바뀌지 않았고, 다른 사람은 일반 개체로 들어왔습니다.

journal.window.import.detail.merge.owner.collision.staged = 이 저널의 소유자는 { $journal_owner } 님이며, 가져온 저널에는 { $archive_owner } 님이 소유자로 표시되어 있습니다. 이 저널의 소유자는 바뀌지 않았고, 다른 사람의 세부 정보는 보류되어 추가되지 않았습니다.

journal.window.import.detail.merge.skipped = { $quantity ->
       *[other] { $count }개 건너뜀
    }

journal.window.import.detail.merge.staged = { $quantity ->
       *[other] { $count }개 보류됨, 추가되지 않음
    }

journal.window.import.detail.merge.staged.omitted = { $quantity ->
       *[other] { $count }개 더 보류됨
    }

journal.window.import.detail.outcome.next.check.before.reimport = 이 파일의 내용이 이미 내 저널에 있는지 확인한 다음 다시 가져오세요.

journal.window.import.detail.outcome.next.detect = 파일이 정상적으로 열리고 지원되는 형식인지 확인한 다음 다시 가져와 보세요.

journal.window.import.detail.outcome.next.execution = 파일이 정상적으로 열리고 지원되는 형식인지 확인하고, 다시 가져오기 전에 내 저널을 확인하세요.

journal.window.import.detail.outcome.next.failed.generic = 파일과 내 저널을 확인한 다음 다시 가져와 보세요.

journal.window.import.detail.outcome.next.interrupted = 이 가져오기가 실행되는 동안 내 저널이 다시 시작되었을 수 있습니다. 이 파일의 내용이 이미 있는지 확인한 다음 다시 가져오세요.

journal.window.import.detail.outcome.next.publication.failed = 내 저널에 여유 공간이 있는지, 이 파일의 내용이 이미 있는지 확인한 다음 다시 가져오세요.

journal.window.import.detail.outcome.next.reload.or.check = 이 페이지를 새로 고치거나, 이 파일의 내용이 이미 내 저널에 있는지 확인하세요.

journal.window.import.detail.outcome.next.timeout = 이 파일의 내용이 이미 내 저널에 있는지 확인한 다음 다시 시도하세요.

journal.window.import.detail.preview.other.units = { $count } { $unit }

journal.window.import.detail.preview.pages.unavailable = { $quantity ->
       *[other] { $count }페이지를 추출하지 못함
    }

journal.window.import.detail.preview.recordings = { $recording_quantity ->
       *[other] { $day_quantity ->
           *[other] { $days }일에 걸친 구간 { $recordings }개
        }
    }

journal.window.import.detail.provenance.importer = { $source_type } 가져오기 도구

journal.window.import.detail.provenance.processed = 처리 완료: { $finished_at }

journal.window.import.detail.unavailable.lead.storage = 내 저널이 이 가져오기의 저장된 상태를 확인하지 못했습니다.

journal.window.import.detail.unconfirmed.lead.finalization = 내 저널이 이 가져오기가 끝났는지 확인하지 못했습니다.

journal.window.import.detail.unconfirmed.lead.interrupted = 이 가져오기는 끝나기 전에 중단되었습니다.

journal.window.import.detail.unconfirmed.lead.publication = 내 저널이 이 가져오기가 저장을 마쳤는지 확인하지 못했습니다.

journal.window.import.detail.unconfirmed.lead.timeout = 내 저널이 이 가져오기가 끝났는지 확인하기 전에 시간이 초과되었습니다.

journal.window.import.drop.already.imported = 이미 내 저널에 있습니다.

journal.window.import.drop.analyzing = { $filename } 확인 중…

journal.window.import.drop.aria = 가져올 파일 끌어다 놓기

journal.window.import.drop.choose = 파일 선택…

journal.window.import.drop.clear = 지우기

journal.window.import.drop.confirm.cta = 세부 정보 확인

journal.window.import.drop.continue.cta = { $source } 가져오기 계속

journal.window.import.drop.error.generic = 이 파일을 읽지 못했습니다. 다시 시도하세요.

journal.window.import.drop.fallback = { $source } · { $filename }

journal.window.import.drop.heading = 여기에 파일을 끌어다 놓으세요

journal.window.import.drop.open.existing = 기존 가져오기 열기

journal.window.import.drop.override.error = 가져오기 도구를 바꾸지 못했습니다. 다시 시도하세요.

journal.window.import.drop.override.label = 가져오기 도구가 잘못되었습니까?

journal.window.import.drop.override.saving = 가져오기 도구 바꾸는 중…

journal.window.import.drop.paste = 텍스트 붙여넣기

journal.window.import.drop.recognized = { $source } 인식됨 · { $filename }

journal.window.import.drop.review.cta = 가져오기 전에 검토

journal.window.import.drop.subtitle = Day One, Google 테이크아웃, ChatGPT, PDF, 오디오 또는 이미지. 무엇인지는 내 저널이 알아냅니다.

journal.window.import.drop.sync.prompt.ics.body = iphone, ipad 또는 android의 solstone 앱에서 일정을 계속 이어서 가져오거나, 이 파일을 한 번만 가져올 수 있습니다.

journal.window.import.drop.sync.prompt.ics.heading = 일정을 계속 이어서 가져오시겠습니까, 아니면 이 파일을 한 번만 가져오시겠습니까?

journal.window.import.drop.sync.prompt.ics.once = 이 파일을 한 번만 가져오기

journal.window.import.drop.sync.prompt.ics.sync = 소스에서 캘린더 보기

journal.window.import.field.label.context = 맥락

journal.window.import.field.label.date = 날짜

journal.window.import.field.label.keep.originals = 원본 보관

journal.window.import.field.label.manifest.filename = 매니페스트 파일 이름

journal.window.import.field.label.source = 소스

journal.window.import.field.label.time.zone.in.recording.filenames = 녹음 파일 이름의 시간대

journal.window.import.field.placeholder.e.g.paste.from.notes.app = 예: 메모 앱에서 붙여넣기

journal.window.import.field.placeholder.e.g.rae.lunch.with.joe = 예: rae, joe와 점심

journal.window.import.field.placeholder.e.g.weekly.planning = 예: 주간 계획

journal.window.import.field.placeholder.paste.text.here = 여기에 텍스트 붙여넣기…

journal.window.import.field.placeholder.search.items = 항목 검색…

journal.window.import.guide.apple.health.line1 = { $slot1 } 내보내기 파일 받기

journal.window.import.guide.apple.health.line11 = 가져오기 전에

journal.window.import.guide.apple.health.line13 = 이 가져오기는 운동, 수면, 마음 챙기기 시간, 심박수와 그 밖의 측정값, 걸음 수와 거리 같은 일일 합계, 음식과 증상처럼 입력한 항목을 읽습니다. 내보내기 파일의 나머지는 모두 제외되며, 건너뛴 다른 항목 종류의 이름은 요약에 표시됩니다. 가져온 내용은 내 저널 폴더에 보관되므로 그 폴더가 복사되는 곳이면 어디든 함께 가고, 암호화 백업을 사용하면 백업에도 포함됩니다. 내보내기 파일 자체는 가져온 뒤에 보관되지 않습니다.

journal.window.import.guide.apple.health.line15 = 같은 내보내기 파일을 다시 가져오면 삭제한 내용만 돌아오고, 더 새로운 내보내기 파일은 새로운 내용도 추가합니다. 신체 화면에서 숨긴 날은 계속 숨겨집니다.

journal.window.import.guide.apple.health.line3.v2 = iphone에서 **건강** 앱을 여세요

journal.window.import.guide.apple.health.line4.v2 = **요약**을 탭한 다음 오른쪽 위에 있는 프로필 사진이나 이니셜을 탭하세요

journal.window.import.guide.apple.health.line5.v2 = **모든 건강 데이터 내보내기**를 탭한 다음 **내보내기**를 탭하세요. 기록이 길면 시간이 걸릴 수 있으니 끝날 때까지 앱을 열어 두세요

journal.window.import.guide.apple.health.line6 = 업로드에 사용할 기기로 { $slot1 } 파일을 보내세요. { $slot2 } 기능으로 mac에 보내거나, 파일 앱에 저장한 뒤 복사해도 됩니다

journal.window.import.guide.apple.health.line7 = 여기에 업로드하세요

journal.window.import.guide.apple.health.line9 = 내보내기가 거의 바로 끝나고 파일이 아주 작으면 제대로 되지 않은 것입니다. 다시 내보내세요.

journal.window.import.guide.apple.journal.line1 = { $slot1 } 내보내기 파일 받기

journal.window.import.guide.apple.journal.line11 = 같은 내보내기 파일을 다시 가져오면 이미 있는 항목, 사진, 녹음 파일은 건너뛰고, 더 새로운 내보내기 파일은 바뀌었거나 새로운 내용을 추가합니다. 내보내기 파일 자체는 가져온 뒤에 보관되지 않습니다.

journal.window.import.guide.apple.journal.line3.v2 = iphone 또는 ipad에서 **설정**을 열고 **앱**을 탭한 다음 **일기**를 탭하세요. 이어서 **모든 일기 입력 항목 내보내기**를 탭하고 { $slot1 } 폴더를 **파일**에 저장하세요.

journal.window.import.guide.apple.journal.line4.v2 = mac에서 **일기**를 열고 **파일 > 내보내기**를 선택한 다음 { $slot1 } 폴더를 저장하세요.

journal.window.import.guide.apple.journal.line5 = { $slot1 } 폴더를 .zip 파일로 압축해 여기에 업로드하거나, iphone, ipad 또는 mac의 solstone 앱으로 폴더를 가져오세요.

journal.window.import.guide.apple.journal.line7 = 가져오기 전에

journal.window.import.guide.apple.journal.line9 = 이 가져오기는 항목, 질문, 기분, 장소, 운동 카드, 사진, 음성 녹음을 읽습니다. 음성 녹음은 백그라운드에서 전사됩니다. HEIC 사진을 포함하려면 iphone, ipad 또는 mac의 solstone 앱으로 폴더를 가져오세요. 이 앱은 사진을 JPEG 형식으로 변환한 다음 내 저널에 넣습니다. .zip 파일을 직접 업로드하면 HEIC 사진은 건너뛰고 몇 장이 제외되었는지 알려 줍니다.

journal.window.import.guide.chatgpt.line1 = { $slot1 } 기록 내보내기

journal.window.import.guide.chatgpt.line3 = [{ $slot1 }]({ $slot2 }) 사이트를 여세요

journal.window.import.guide.chatgpt.line4 = 왼쪽 아래 모서리의 프로필 아이콘을 클릭하세요

journal.window.import.guide.chatgpt.line5 = { $slot1 } 항목을 선택하세요

journal.window.import.guide.chatgpt.line6 = { $slot1 } 메뉴로 이동하세요

journal.window.import.guide.chatgpt.line7 = { $slot1 } 버튼을 클릭하세요

journal.window.import.guide.chatgpt.line8 = 다운로드 링크가 담긴 이메일을 받게 됩니다. 몇 분 걸릴 수 있습니다

journal.window.import.guide.chatgpt.line9 = 이메일에서 { $slot1 } 파일을 다운로드하세요

journal.window.import.guide.claude.line1 = { $slot1 } 기록 내보내기

journal.window.import.guide.claude.line3 = [{ $slot1 }]({ $slot2 }) 사이트를 여세요

journal.window.import.guide.claude.line4 = 왼쪽 아래 모서리의 프로필 아이콘을 클릭하세요

journal.window.import.guide.claude.line5 = { $slot1 } 항목을 선택하세요

journal.window.import.guide.claude.line6 = 사이드바에서 { $slot1 } 항목을 선택한 다음 { $slot2 } 섹션까지 스크롤하세요

journal.window.import.guide.claude.line7 = { $slot1 } 버튼을 클릭하세요

journal.window.import.guide.claude.line8 = 다운로드 링크가 담긴 이메일을 받게 됩니다

journal.window.import.guide.claude.line9 = 이메일에서 { $slot1 } 파일을 다운로드하세요

journal.window.import.guide.day.one.copy = 원본을 보관하면 선택한 날짜 밖의 항목까지 포함하여 { $slot1 } 파일 전체가 저장됩니다.

journal.window.import.guide.day.one.export = { $slot1 }에서 저널을 { $slot2 } 형식으로 내보낼 때 가져올 미디어를 포함하세요. 내보내기 파일은 압축된 상태로 두세요.

journal.window.import.guide.day.one.review = 내 저널이 { $slot1 } 파일을 확인한 뒤 날짜 범위를 선택하면 이 가져오기로 며칠이 바뀌는지 볼 수 있습니다.

journal.window.import.guide.daylio.export = { $slot1 }에서 { $slot2 }, { $slot3 } 순으로 연 다음 { $slot4 } 형식을 선택하세요.

journal.window.import.guide.daylio.media = 사진과 음성 메모는 { $slot1 }에 남습니다. { $slot2 } 파일에는 항목이 텍스트로 들어 있습니다.

journal.window.import.guide.daylio.share = 파일을 solstone 앱에 공유하거나 여기서 선택하세요.

journal.window.import.guide.daylio.title = { $slot1 } 내보내기 파일 받기

journal.window.import.guide.facebook.download = 파일이 준비되면 { $slot1 }에서 알려 줍니다. 링크가 만료되므로 빨리 다운로드하세요.

journal.window.import.guide.facebook.encrypted = 종단 간 암호화된 { $slot1 } 채팅은 별도의 다운로드 파일로 제공됩니다. 이 가져오기로는 그 { $slot2 } 파일을 가져올 수 없습니다.

journal.window.import.guide.facebook.format = 형식은 { $slot1 }, 날짜 범위는 전체 기간으로 선택하세요. 다른 값으로 설정되어 있을 수 있습니다.

journal.window.import.guide.facebook.left = 내 저널은 게시물과 앨범에 있는 사진의 작은 사본을 보관하며, 선택하면 채팅에 있는 사진의 작은 사본도 보관합니다. 이 가져오기는 동영상, { $slot1 } 음성 메시지, 원본 크기 사진은 가져오지 않습니다.

journal.window.import.guide.facebook.open = { $slot1 }에서 설정을 열고 내 정보를 내보내는 옵션을 찾으세요. 내 기기로 내보내도록 선택하세요.

journal.window.import.guide.facebook.several = { $slot1 } 파일을 두 개 이상 받으면 게시물이나 채팅이 들어 있는 파일부터 시작하세요. 사진과 동영상만 있는 파일은 가져오기를 시작하기 전에 거기에 추가할 수 있습니다.

journal.window.import.guide.facebook.sign.in = 내 저널은 가져온 뒤에 { $slot1 } 파일을 보관하지 않습니다. 다운로드한 파일에는 저장된 { $slot2 } 로그인 정보가 들어 있을 수 있으므로 작업이 끝나면 삭제하세요.

journal.window.import.guide.gemini.line1 = { $slot1 } 기록 내보내기

journal.window.import.guide.gemini.line10 = 준비되면 { $slot1 } 파일을 다운로드하세요

journal.window.import.guide.gemini.line3 = [{ $slot1 }]({ $slot2 }) 사이트로 이동하세요

journal.window.import.guide.gemini.line4 = { $slot1 } 버튼을 클릭하세요

journal.window.import.guide.gemini.line5 = 아래로 스크롤하여 { $slot1 } 항목만 선택하세요

journal.window.import.guide.gemini.line6 = { $slot1 } 버튼을 클릭한 다음 { $slot2 } 항목만 남기고 모두 선택 해제하세요

journal.window.import.guide.gemini.line7 = { $slot1 } 버튼을 클릭한 다음 아래로 스크롤하여 { $slot2 } 버튼을 클릭하세요

journal.window.import.guide.gemini.line8 = { $slot1 }, 파일 형식 { $slot2 }, 원하는 크기를 선택하세요

journal.window.import.guide.gemini.line9 = { $slot1 } 버튼을 클릭하세요. 기록의 양에 따라 몇 분에서 몇 시간까지 걸릴 수 있습니다

journal.window.import.guide.ics.line1 = { $slot1 }

journal.window.import.guide.ics.line10 = 사이드바에서 내보낼 캘린더를 선택하세요

journal.window.import.guide.ics.line11 = { $slot1 } 메뉴로 이동하세요

journal.window.import.guide.ics.line12 = { $slot1 } 파일을 저장하세요

journal.window.import.guide.ics.line13 = 여기에 업로드하세요

journal.window.import.guide.ics.line15 = { $slot1 }

journal.window.import.guide.ics.line17 = [{ $slot1 } 캘린더]({ $slot2 }) 사이트를 여세요

journal.window.import.guide.ics.line18 = { $slot1 } 메뉴로 이동하세요

journal.window.import.guide.ics.line19 = { $slot1 } 항목을 선택하세요

journal.window.import.guide.ics.line20 = { $slot1 } 아래에서 캘린더를 선택하고 { $slot2 } 옵션을 선택하세요

journal.window.import.guide.ics.line21 = { $slot1 } 링크를 클릭하여 다운로드하세요

journal.window.import.guide.ics.line22 = 여기에 { $slot1 } 파일을 업로드하세요

journal.window.import.guide.ics.line3 = [{ $slot1 } 설정]({ $slot2 }) 페이지를 여세요

journal.window.import.guide.ics.line4 = { $slot1 } 버튼을 클릭하세요. 캘린더마다 { $slot3 } 파일이 하나씩 들어 있는 { $slot2 } 파일이 다운로드됩니다

journal.window.import.guide.ics.line5 = 여기에 { $slot1 } 파일을 업로드하세요

journal.window.import.guide.ics.line7 = { $slot1 }

journal.window.import.guide.ics.line9 = Mac에서 { $slot1 } 앱을 여세요

journal.window.import.guide.journal.archive.line1 = 저널 옮기기

journal.window.import.guide.journal.archive.line3 = 옮기려는 저널에서 가져오기 화면을 여세요.

journal.window.import.guide.journal.archive.line4 = { $slot1 } 항목을 고르고 { $slot2 } 항목을 선택하세요.

journal.window.import.guide.journal.archive.line5 = 다운로드한 { $slot1 } 파일을 이 저널로 가져오세요.

journal.window.import.guide.journal.archive.line6 = 여기에 { $slot1 } 파일을 업로드하고, { $slot2 } 버튼을 선택하여 들어 있는 날짜를 확인한 다음, { $slot3 } 버튼을 선택하여 합치세요.

journal.window.import.guide.journal.archive.line8 = 다른 저널이 다른 컴퓨터에 있으면 먼저 그 저널의 가져오기 화면에서 { $slot1 } 파일을 다운로드한 다음 여기에 업로드하세요.

journal.window.import.guide.journal.archive.v2.heading = 다른 저널의 내보내기 파일 합치기

journal.window.import.guide.journal.archive.v2.intro = 합치기는 이 저널에 추가만 하며, 이전 상태로 되돌릴 수는 없습니다.

journal.window.import.guide.journal.archive.v2.note = 이 .zip 파일은 내용을 읽을 수 있는 내 저널의 사본입니다. 합치기가 끝나면 다운로드 폴더에서 제거하세요.

journal.window.import.guide.journal.archive.v2.step1 = 다른 저널에서 내보내기를 열어 전체 .zip 사본을 준비하세요.

journal.window.import.guide.journal.archive.v2.step2 = 그 .zip 파일을 이 컴퓨터로 옮긴 다음 아래에 업로드하세요.

journal.window.import.guide.journal.archive.v2.step3 = 미리보기를 선택하여 들어 있는 내용을 살펴본 다음, 확인하여 이 저널에 합치세요.

journal.window.import.guide.linkedin.also = 이 가져오기는 작성한 아티클, 추천서, 프로필, 그리고 직접 메시지를 쓴 채팅도 가져옵니다.

journal.window.import.guide.linkedin.choose = 더 큰 데이터 압축 파일을 선택한 다음 요청하세요. 더 작은 선택지에는 게시물, 댓글, 반응이 빠져 있습니다.

journal.window.import.guide.linkedin.discard = 내 저널은 가져온 뒤에 { $slot1 } 파일을 보관하지 않습니다. 다운로드한 파일에는 메시지와 계정 세부 정보가 여전히 들어 있을 수 있으므로 작업이 끝나면 삭제하세요.

journal.window.import.guide.linkedin.download = 그 이메일을 받으면 곧 { $slot1 } 파일을 다운로드하세요. 링크는 72시간이 지나면 작동하지 않습니다.

journal.window.import.guide.linkedin.left = 사진이나 동영상, 메시지로 보낸 파일은 가져오지 않습니다.

journal.window.import.guide.linkedin.open = 컴퓨터에서 { $slot1 } 데이터 개인정보 설정을 열고 내 데이터의 사본을 받는 옵션을 찾으세요.

journal.window.import.guide.linkedin.wait = { $slot1 }에서 몇 분 안에 이메일 한 통을 보내고, 최대 이틀 뒤에 한 통을 더 보낼 수 있습니다. 모든 내용이 들어 있는 두 번째 이메일을 기다리세요.

journal.window.import.guide.mem.also = 각 메모는 { $slot1 }에서 만든 날짜에 컬렉션 이름과 함께 들어갑니다. 메모에 있는 사진도 같은 날짜에 들어갑니다. 회의 전사문은 메모 안에 있거나 메모에 연결된 텍스트 파일에 있을 때 들어옵니다.

journal.window.import.guide.mem.choose = "{ $slot1 }" 항목을 선택하고 내보내기를 시작하세요.

journal.window.import.guide.mem.discard = 내 저널은 가져온 뒤에 { $slot1 } 파일의 사본을 삭제합니다. 다운로드한 파일은 보관하세요. { $slot2 } 서비스는 2027년 1월 15일에 종료되며, 그 뒤에는 다시 내보낼 수 없습니다.

journal.window.import.guide.mem.download = 준비되면 { $slot1 } 파일을 다운로드하고 그대로 가져오세요. 압축을 풀지 마세요.

journal.window.import.guide.mem.left = 녹음 파일, PDF, 그 밖의 파일은 아직 들어오지 않습니다. 녹음 파일을 보관하려면 오디오 녹음을 선택하여 한 번 더 내보내고, 그 { $slot1 } 파일을 보관하세요.

journal.window.import.guide.mem.open = 컴퓨터의 { $slot1 }에서 설정을 열고 "{ $slot2 }", "{ $slot3 }" 순으로 선택하세요.

journal.window.import.guide.step.number = { $step_number }단계

journal.window.import.guide.strava.line1 = { $slot1 } 다운로드 파일 받기

journal.window.import.guide.strava.line10 = 다운로드 파일에는 사진과 그 밖의 항목도 들어 있어 클 수 있습니다. 이 가져오기는 그 안의 운동 목록인 { $slot1 } 파일만 엽니다. 나머지를 업로드하고 싶지 않으면 압축을 풀고 그 파일만 업로드하세요.

journal.window.import.guide.strava.line12 = 가져오기 전에

journal.window.import.guide.strava.line14 = 이 운동은 내 저널 폴더에 보관되므로 그 폴더가 복사되는 곳이면 어디든 함께 가고, 암호화 백업을 사용하면 백업에도 포함됩니다. { $slot1 } 다운로드 파일 자체는 가져온 뒤에 보관되지 않습니다.

journal.window.import.guide.strava.line3 = 컴퓨터에서 strava.com에 로그인하세요. { $slot1 } 다운로드는 앱이 아니라 웹사이트에서만 제공됩니다

journal.window.import.guide.strava.line4 = 오른쪽 위의 이름에 마우스를 올리고 { $slot1 } 항목을 선택하세요

journal.window.import.guide.strava.line5 = { $slot1 } 항목을 선택한 다음 { $slot3 } 아래의 { $slot2 } 버튼을 선택하세요

journal.window.import.guide.strava.line6 = { $slot1 } 항목을 선택하세요

journal.window.import.guide.strava.line7 = { $slot1 }에서 링크를 이메일로 보냅니다. 몇 시간 걸릴 수 있습니다. { $slot2 } 파일을 다운로드하세요

journal.window.import.guide.strava.line8 = 여기에 업로드하세요

journal.window.import.handoff.busy = 앱이 아직 파일을 추가하고 있습니다. 잠시 후 다시 시도하세요.

journal.window.import.handoff.cancelled = 선택한 파일 없음

journal.window.import.handoff.date = 날짜를 선택하거나, 내 저널이 선택하도록 비워 두세요.

journal.window.import.handoff.delivered = { $name } 내 저널에 도착함

journal.window.import.handoff.device = { $device }에서

journal.window.import.handoff.health.expiry = 내 저널이 대기 중인 사본을 삭제하기 전에, 한 시간 안에 이 내보내기 파일을 검토하세요.

journal.window.import.handoff.health.review = Apple Health 가져오기 검토

journal.window.import.handoff.health.unavailable = 이 내보내기 파일을 열지 못했습니다. 검토하려면 다시 선택하세요.

journal.window.import.handoff.notebook = 노트 이름(선택 사항)

journal.window.import.handoff.origin.android = android용 solstone 앱에서

journal.window.import.handoff.origin.browser = 내 브라우저에서

journal.window.import.handoff.origin.cli = 명령줄에서

journal.window.import.handoff.origin.desktop = 컴퓨터에서

journal.window.import.handoff.origin.ios = iphone 및 ipad용 solstone 앱에서

journal.window.import.handoff.origin.linux = linux용 solstone 앱에서

journal.window.import.handoff.origin.macos = mac용 solstone 앱에서

journal.window.import.handoff.origin.mobile = 모바일 기기에서

journal.window.import.handoff.origin.windows = windows용 solstone 앱에서

journal.window.import.handoff.refused = 앱이 이 파일을 추가하지 못했습니다. 다시 시도하세요.

journal.window.import.handoff.sending = { $name } 보내는 중

journal.window.import.handoff.waiting = { $name } 전송 대기 중

journal.window.import.history.archive.left.out = { $quantity ->
       *[other] 파일 { $count }개 제외됨
    }

journal.window.import.history.archive.processing = { $quantity ->
       *[other] { $count }개 처리 대기 중
    }

journal.window.import.history.archive.rejected = { $quantity ->
       *[other] 부분 { $count }개 거부됨
    }

journal.window.import.history.archive.remaining = { $quantity ->
       *[other] 저장할 항목 { $count }개 남음
    }

journal.window.import.history.archive.saved = { $quantity ->
       *[other] 부분 { $count }개 저장됨
    }

journal.window.import.history.archive.unavailable = { $quantity ->
       *[other] { $count }개 사용할 수 없음
    }

journal.window.import.history.count.entries.unknown = { $import_quantity ->
       *[other] 가져오기 { $imports }건, 항목 개수를 확인할 수 없습니다.
    }

journal.window.import.history.count.imports = { $import_quantity ->
       *[other] 가져오기 { $imports }건
    }

journal.window.import.history.count.summary = { $import_quantity ->
       *[other] { $entry_quantity ->
           *[other] 가져오기 { $imports }건, 항목 { $entries }개.
        }
    }

journal.window.import.history.label.added = 추가된 시각

journal.window.import.history.load.more.count = { $total_quantity ->
       *[other] { $shown_quantity ->
           *[other] 더 불러오기({ $total_count }건 중 { $shown_count }건 표시)
        }
    }

journal.window.import.history.stalled.import = 멈춤: 10분 동안 업데이트가 없습니다. 가져오기 ID: { $import_id }.

journal.window.import.import.delete.copy.back.back = 뒤로

journal.window.import.import.delete.copy.bodyunknown.the.body.data.it.brought.in = 가져온 신체 데이터

journal.window.import.import.delete.copy.busy.this.is.already.being.moved.or = 이미 옮기거나 영구 삭제하는 중입니다. 잠시 후 새로 고침하여 확인하세요.

journal.window.import.import.delete.copy.cancel.cancel = 취소

journal.window.import.import.delete.copy.delete.delete = 삭제

journal.window.import.import.delete.copy.done.done = 완료

journal.window.import.import.delete.copy.eraseimporting.this.wasn.t.erased.because.it = 아직 가져오는 중이어서 영구 삭제하지 않았습니다. 끝나면 다시 시도하세요.

journal.window.import.import.delete.copy.eraseother.this.wasn.t.erased.try.again = 영구 삭제되지 않았습니다. 다시 시도하세요.

journal.window.import.import.delete.copy.hideday.a.day.you.hide.on.the = 신체 화면에서 숨긴 날은 다시 가져오거나 동기화해도 계속 숨겨집니다.

journal.window.import.import.delete.copy.importing.this.wasn.t.moved.because.it = 아직 가져오는 중이어서 옮기지 않았습니다. 끝나면 다시 시도하세요.

journal.window.import.import.delete.copy.message.it.may.already.be.back.in = 이미 내 저널에 돌아와 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.import.import.delete.copy.message.it.may.already.be.erased.reload = 이미 영구 삭제되었을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.import.import.delete.copy.message.it.may.already.be.in.the = 이미 휴지통에 들어가 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.import.import.delete.copy.message.it.s.back.in.your.journal = 내 저널에 돌아왔습니다.

journal.window.import.import.delete.copy.message.it.s.in.the.trash.you = 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.

journal.window.import.import.delete.copy.message.it.s.still.in.the.trash = 아직 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.

journal.window.import.import.delete.copy.message.it.s.still.in.your.journal = 아직 내 저널에 있습니다.

journal.window.import.import.delete.copy.message.they.may.already.be.back.in = 이미 내 저널에 돌아와 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.import.import.delete.copy.message.they.may.already.be.erased.reload = 이미 영구 삭제되었을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.import.import.delete.copy.message.they.may.already.be.in.the = 이미 휴지통에 들어가 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.import.import.delete.copy.message.they.re.back.in.your.journal = 내 저널에 돌아왔습니다.

journal.window.import.import.delete.copy.message.they.re.still.in.the.trash = 아직 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.

journal.window.import.import.delete.copy.oneunknown.any.of.its.segments.waiting.in = 이 가져오기의 구간 중 따로 휴지통에서 대기 중인 구간도 함께 영구 삭제됩니다.

journal.window.import.import.delete.copy.opentrash.open.trash = 휴지통 열기

journal.window.import.import.delete.copy.originals.go.many = 휴지통에 있는 이 가져오기들의 구간 원본 미디어도 함께 영구 삭제됩니다.

journal.window.import.import.delete.copy.originals.go.one = 휴지통에 있는 이 가져오기의 구간 원본 미디어도 함께 영구 삭제됩니다.

journal.window.import.import.delete.copy.originals.stay.many = 이 가져오기들의 구간에서 나온 손상된 원본은 영구 삭제 예정일까지 휴지통에 남습니다. 가져오기들을 영구 삭제한 뒤에는 그 원본을 복원할 수 없습니다.

journal.window.import.import.delete.copy.originals.stay.one = 이 가져오기의 구간에서 나온 손상된 원본은 영구 삭제 예정일까지 휴지통에 남습니다. 가져오기를 영구 삭제한 뒤에는 그 원본을 복원할 수 없습니다.

journal.window.import.import.delete.copy.originalunknown.any.original.file.it.kept = 보관된 원본 파일(있는 경우)

journal.window.import.import.delete.copy.other.this.wasn.t.moved.try.again = 옮기지 않았습니다. 다시 시도하세요.

journal.window.import.import.delete.copy.recover.recover = 복원

journal.window.import.import.delete.copy.row.its.row.in.your.import.history = 가져오기 기록의 해당 행

journal.window.import.import.delete.copy.segmentsunknown.the.segments.it.brought.in = 가져온 구간

journal.window.import.import.delete.copy.select.select = 선택

journal.window.import.import.delete.copy.selectall.select.all = 모두 선택

journal.window.import.import.delete.copy.shared.note = 이 가져오기는 그대로 남았습니다. { $day } { $time } 항목에 대한 내 저널의 기록이 손상되었기 때문입니다. 다른 가져오기와 공유하는 그 항목이 남아 있는 유일한 사본일 수 있습니다. 기억 화면에서 그 항목을 삭제한 다음 다시 시도하세요.

journal.window.import.import.delete.copy.title.couldn.t.erase.those = 영구 삭제하지 못했습니다

journal.window.import.import.delete.copy.title.couldn.t.move.that.to.the = 휴지통으로 옮기지 못했습니다

journal.window.import.import.delete.copy.title.couldn.t.move.those.to.the = 휴지통으로 옮기지 못했습니다

journal.window.import.import.delete.copy.title.couldn.t.recover.those = 복원하지 못했습니다

journal.window.import.import.delete.copy.title.moved.to.the.trash = 휴지통으로 이동됨

journal.window.import.import.delete.copy.title.your.journal.didn.t.answer = 내 저널이 응답하지 않았습니다

journal.window.import.import.delete.copy.waits.erase = 다른 가져오기나 삭제가 아직 실행 중이어서 영구 삭제하지 않았습니다. 끝나면 다시 시도하세요.

journal.window.import.import.delete.copy.waits.move = 다른 가져오기나 삭제가 아직 실행 중이어서 옮기지 않았습니다. 끝나면 다시 시도하세요.

journal.window.import.import.delete.copy.workoutsunknown.the.workouts.it.brought.in = 가져온 운동

journal.window.import.import.source.names.audio.archive.audio.archive = 오디오 보관함

journal.window.import.import.source.names.audio.audio.folder = 오디오 폴더

journal.window.import.import.source.names.document.document = 문서

journal.window.import.import.source.names.ics.calendar = 캘린더

journal.window.import.import.source.names.image.image = 이미지

journal.window.import.import.source.names.journal.archive.journal = 저널

journal.window.import.import.source.names.quick.quick.import = 빠른 가져오기

journal.window.import.import.source.names.recording.meeting.audio = 회의 오디오

journal.window.import.import.source.names.text.text = 텍스트

journal.window.import.import.view.choose.the.time.zone.in.the = 녹음 파일 이름의 시간대를 선택하거나 매니페스트 파일 이름을 입력하세요.

journal.window.import.import.view.could.not.read.the.archive.size = 보관함 크기를 읽지 못했습니다

journal.window.import.import.view.could.not.read.the.import.size = 가져오기 크기를 읽지 못했습니다

journal.window.import.import.view.import.failed = 가져오기 실패

journal.window.import.import.view.import.status.unavailable = 가져오기 상태를 확인할 수 없음

journal.window.import.import.view.import.unconfirmed = 가져오기 확인되지 않음

journal.window.import.import.view.nothing.new = 새로운 항목 없음

journal.window.import.import.view.path.not.found = 경로를 찾을 수 없음

journal.window.import.import.view.please.enter.the.path.to.your = 폴더 경로를 입력하세요.

journal.window.import.import.view.please.select.a.file.to.import = 가져올 파일을 선택하세요.

journal.window.import.import.view.recordings.saved = 가져오기 저장됨

journal.window.import.import.view.recordings.saved.processing.continues = 녹음 파일 저장됨, 처리 계속 중

journal.window.import.import.view.validation.failed = 유효성 검사 실패

journal.window.import.journal.archive.confirm.action = 저널에 합치기

journal.window.import.journal.archive.confirm.body.days = { $days_quantity ->
       *[other] 이 저널에 날짜 { $days }일, 사람, 패싯, 가져오기 항목을 추가합니다. 이 합치기는 되돌리거나 가져오기 하나로 제거할 수 없으며, 이 저널의 설정, 연결, 백업은 그대로 유지됩니다.
    }

journal.window.import.journal.archive.confirm.body.generic = 이 저널에 날짜, 사람, 패싯, 가져오기 항목을 추가합니다. 이 합치기는 되돌리거나 가져오기 하나로 제거할 수 없으며, 이 저널의 설정, 연결, 백업은 그대로 유지됩니다.

journal.window.import.journal.archive.confirm.cancel = 합치지 않기

journal.window.import.journal.archive.confirm.title = 이 내보내기 파일을 내 저널에 합치시겠습니까?

journal.window.import.journal.archive.start.merge = 합치기 시작

journal.window.import.keep.description = Google 테이크아웃 내보내기 파일에서 Google Keep 메모, 체크리스트, 첨부 파일, Blogger 블로그 가져오기

journal.window.import.keep.guide = Google 테이크아웃에서 Keep, Blogger 또는 둘 다를 선택하고 ZIP 파일로 내보내세요. 여기서 그 ZIP 파일을 선택해 들어올 내용을 검토하세요. Keep 메모의 경우 첨부 파일의 사본을 보관할지도 선택할 수 있습니다.

journal.window.import.keep.name = Google 테이크아웃

journal.window.import.keep.pick = Google 테이크아웃 ZIP 파일 선택

journal.window.import.label.source.obsidian = { $slot1 }

journal.window.import.label.source.oura = { $slot1 }

journal.window.import.label.source.plaud = { $slot1 }

journal.window.import.leave.file.question = 선택한 파일은 가져오지 않은 상태입니다. 지금 나가면 파일을 다시 선택해야 합니다. 그래도 나가시겠습니까?

journal.window.import.link.label.back.to.imports = ← 가져오기로 돌아가기

journal.window.import.link.label.back.to.sources = ← 소스로 돌아가기

journal.window.import.link.label.browse.by.kind = 종류별로 찾아보기

journal.window.import.link.label.browse.what.was.imported = 가져온 내용 찾아보기 →

journal.window.import.link.label.choose.a.source = 소스 선택 →

journal.window.import.link.label.download.this.journal = 이 저널 다운로드

journal.window.import.link.label.import.another.source = 다른 소스 가져오기

journal.window.import.link.label.open.export = 내보내기 열기

journal.window.import.link.label.see.it.in.the.body.app = 신체 화면에서 보기 →

journal.window.import.link.label.see.when.your.devices.last.added.something = 내 기기가 마지막으로 추가한 때 보기 →

journal.window.import.link.label.view.import.details = 가져오기 세부 정보 보기

journal.window.import.link.label.view.imported.content = 가져온 내용 보기

journal.window.import.option.label.all.months = 모든 달

journal.window.import.option.label.all.sources = 모든 소스

journal.window.import.option.label.choose.a.time.zone = 시간대 선택

journal.window.import.owner.desc.import.from.any.source.above = 위의 소스에서 가져오세요.

journal.window.import.owner.heading.couldn.t.load.your.import.history = 가져오기 기록을 불러오지 못했습니다

journal.window.import.owner.heading.no.imports.match.this.filter = 이 필터에 맞는 가져오기가 없습니다

journal.window.import.owner.heading.no.imports.yet = 아직 가져오기가 없습니다

journal.window.import.owner.message.check.your.import.history.before.trying = 다시 시도하기 전에 가져오기 기록을 확인하세요.

journal.window.import.owner.title.upload.interrupted = 업로드 중단됨

journal.window.import.ox.detail.add.zip.adding = 그 { $slot1 } 파일의 사진을 추가하는 중…

journal.window.import.ox.detail.add.zip.button = 다른 { $slot1 } 파일 추가

journal.window.import.ox.detail.add.zip.done = 이 가져오기에 사진 { $slot1 } 파일을 추가했습니다.

journal.window.import.ox.detail.add.zip.hint = { $slot2 }에서는 내보내기 하나를 여러 { $slot1 } 파일로 나눌 수 있습니다. 가져오기를 시작하기 전에 사진과 동영상만 있는 파일을 여기에 추가하세요.

journal.window.import.ox.detail.back.to.imports = 가져오기로 돌아가기

journal.window.import.ox.detail.checking = { $name } 내용 확인 중…

journal.window.import.ox.detail.context.hint = 나중에 찾기 쉽도록 무엇인지 적는 짧은 메모

journal.window.import.ox.detail.context.label = 맥락(선택 사항)

journal.window.import.ox.detail.discard.body = 시작하지 않은 파일을 내 저널에서 제거합니다. 아직 아무것도 가져오지 않았습니다.

journal.window.import.ox.detail.discard.button = 대기 중인 사본 버리기

journal.window.import.ox.detail.discard.cancel = 취소

journal.window.import.ox.detail.discard.confirm = 버리기

journal.window.import.ox.detail.discard.title = 대기 중인 이 사본을 버리시겠습니까?

journal.window.import.ox.detail.expired.badge = 만료됨

journal.window.import.ox.detail.expired.body = 대기 중이던 이 사본은 시작되지 않은 채 한 시간이 지나 삭제되었습니다.

journal.window.import.ox.detail.expired.recovery = solstone 앱에서 추가했다면 그 앱에서 가져오기를 열어 다시 보내거나, 가져오기로 돌아가 파일을 다시 선택하세요.

journal.window.import.ox.detail.expiry.note = 시작하지 않고 나가면 내 저널이 한 시간 뒤에 대기 중인 사본을 삭제합니다.

journal.window.import.ox.detail.facet.label = 이 항목들을 어느 패싯에 넣으시겠습니까?

journal.window.import.ox.detail.found.heading = 내 저널이 찾은 내용

journal.window.import.ox.detail.document.choice = 이 파일은 내 저널이 인식하는 내보내기 파일이 아닙니다. 그래도 문서로 가져와 읽고 검색할 수 있습니다.

journal.window.import.ox.detail.keep.originals.hint = 이 가져오기와 앞으로 하는 같은 종류의 가져오기에 적용됩니다. 끄면 업로드한 사본은 읽은 뒤 내 저널에서 삭제되며, 이전 가져오기는 그대로 유지됩니다.

journal.window.import.ox.detail.no.facet = 패싯 없음

journal.window.import.ox.detail.nothing.new = 이 파일에는 새로 가져올 내용이 없습니다.

journal.window.import.ox.detail.space.available = 약 { $need } 필요 · 내 저널이 있는 곳의 여유 공간 { $free }

journal.window.import.ox.detail.space.insufficient = 내 저널이 있는 곳에 이 파일을 가져올 여유 공간이 부족합니다. 그곳의 공간을 확보하고 다시 시도하세요.

journal.window.import.ox.detail.try.preview.again = 미리보기 다시 시도

journal.window.import.ox.discard.already.started = 가져오기가 이미 시작되었거나 처리됨

journal.window.import.ox.discard.import.active = 가져오기가 현재 활성 상태임

journal.window.import.ox.discard.import.locked = 가져오기가 잠겨 있음

journal.window.import.ox.discard.journal.busy = 저널이 사용 중임

journal.window.import.ox.discard.metadata.unverified = 가져오기 메타데이터를 검증할 수 없음

journal.window.import.ox.discard.not.waiting = 가져오기가 더 이상 시작 대기 중이 아님

journal.window.import.ox.history.review.link = 검토 및 확인

journal.window.import.ox.status.ready.to.review = 검토할 준비가 됨

journal.window.import.ox.tray.attention.badge = 확인 필요

journal.window.import.ox.tray.attention.remove = 제거하려면 solstone 앱에서 가져오기를 여세요.

journal.window.import.ox.tray.attention.retryable = 다시 시도하거나 제거하려면 solstone 앱에서 가져오기를 여세요.

journal.window.import.ox.tray.completed.summary = 완료됨 · { $summary }

journal.window.import.ox.tray.heading = 이 기기에서

journal.window.import.ox.tray.in.journal = 내 저널에 있음

journal.window.import.ox.tray.in.journal.stage = 내 저널에 있음 · { $stage }

journal.window.import.ox.tray.review.action = 검토 및 확인

journal.window.import.ox.tray.review.detail = 내 저널에 저장되었습니다. 시작하려면 미리 보고 확인하세요.

journal.window.import.ox.tray.review.heading = 검토 대기 중

journal.window.import.ox.tray.sending.device = 내 { $device }에서 보내는 중…

journal.window.import.ox.tray.sending.generic = 내 저널로 보내는 중…

journal.window.import.ox.tray.view.import = 가져오기 보기

journal.window.import.ox.tray.waiting = solstone 앱에서 대기 중

journal.window.import.preview.apple.daily.totals = { $quantity ->
       *[other] 일일 합계 { $count }개
    }

journal.window.import.preview.apple.daily.totals.label = { $quantity ->
       *[other] 일일 합계
    }

journal.window.import.preview.apple.left.out = { $quantity ->
       *[other] 그 밖의 종류 { $count }개 제외됨, 요약에 이름 표시
    }

journal.window.import.preview.apple.logged = { $quantity ->
       *[other] 입력한 항목 { $count }개
    }

journal.window.import.preview.apple.logged.label = { $quantity ->
       *[other] 입력한 항목
    }

journal.window.import.preview.apple.mindful = { $quantity ->
       *[other] 마음 챙기기 세션 { $count }회
    }

journal.window.import.preview.apple.mindful.label = { $quantity ->
       *[other] 마음 챙기기 세션
    }

journal.window.import.preview.apple.move.listed = { $quantity ->
       *[other] 예를 선택하면 활동 화면에 이미 표시된 항목을 최대 { $count }개까지 이 가져오기의 패싯으로 옮길 수 있습니다
    }

journal.window.import.preview.apple.nights = { $quantity ->
       *[other] 수면 단계로 구성한 밤 { $count }일
    }

journal.window.import.preview.apple.nights.label = { $quantity ->
       *[other] 수면 단계로 구성한 밤
    }

journal.window.import.preview.apple.readings = { $quantity ->
       *[other] 측정값 { $count }개
    }

journal.window.import.preview.apple.readings.label = { $quantity ->
       *[other] 측정값
    }

journal.window.import.preview.apple.workouts = { $quantity ->
       *[other] 운동 { $count }회
    }

journal.window.import.preview.apple.workouts.label = { $quantity ->
       *[other] 운동
    }

journal.window.import.preview.archive.days = { $quantity ->
       *[other] { $count }일
    }

journal.window.import.preview.archive.left.out = { $quantity ->
       *[other] { $count }개 제외됨
    }

journal.window.import.preview.archive.recording.bytes = { $quantity ->
       *[other] 녹음 파일 { $count }바이트
    }

journal.window.import.preview.archive.saved = { $quantity ->
       *[other] 오디오 부분 { $count }개 이미 저장됨
    }

journal.window.import.preview.archive.source.files = { $quantity ->
       *[other] 원본 파일 { $count }개
    }

journal.window.import.preview.date.range = { $first_date }~{ $last_date }

journal.window.import.preview.skipped = { $quantity ->
       *[other] { $count }개 건너뜀
    }

journal.window.import.preview.storage.available = 여유 공간 약 { $needed } 필요, 현재 { $free } 사용 가능

journal.window.import.preview.workouts.move.listed = { $quantity ->
       *[other] 활동 화면에 이미 표시된 운동 { $count }회가 { $sources }에서 이 가져오기의 패싯으로 옮겨지게 됩니다
    }

journal.window.import.progress.archive.left.out = { $quantity ->
       *[other] { $count }개 제외됨
    }

journal.window.import.progress.archive.processed = { $quantity ->
       *[other] { $count }개 처리됨
    }

journal.window.import.progress.archive.processing = { $quantity ->
       *[other] { $count }개 처리 대기 중
    }

journal.window.import.progress.archive.remaining = { $quantity ->
       *[other] 저장할 항목 { $count }개 남음
    }

journal.window.import.progress.archive.saved = { $quantity ->
       *[other] 오디오 부분 { $count }개 저장됨
    }

journal.window.import.progress.body.days = { $days_total }일 중 { $days_done }일째

journal.window.import.progress.completed.pages = { $quantity ->
       *[other] 일부만 추출됨({ $count }페이지 사용할 수 없음)
    }

journal.window.import.progress.completed.time = { $elapsed_time } 걸림

journal.window.import.progress.count.entities = { $quantity ->
       *[other] 개체 { $count }개
    }

journal.window.import.progress.count.entities.found = { $quantity ->
       *[other] 개체 { $count }개 찾음
    }

journal.window.import.progress.count.entries = { $quantity ->
       *[other] 항목 { $count }개
    }

journal.window.import.progress.date.end = { $last_date }까지

journal.window.import.progress.date.start = { $first_date }부터

journal.window.import.progress.items.ratio = { $total_quantity ->
       *[other] 항목 { $processed }/{ $total }개
    }

journal.window.import.progress.reading.source = { $source } 읽는 중…

journal.window.import.progress.repeat.document = 다른 문서 가져오기

journal.window.import.progress.repeat.image = 다른 이미지 가져오기

journal.window.import.progress.stage.saving = 저장 중…

journal.window.import.progress.thinking.held = { $quantity ->
       *[other] { $count }개 보류됨 · { $health_link_start }상태에서 검토{ $health_link_end }
    }

journal.window.import.progress.thinking.held.status = { $quantity ->
       *[other] { $count }개 보류됨 · { $health_link_start }상태에서 검토{ $health_link_end }
    }

journal.window.import.progress.thinking.ready = { $total_quantity ->
       *[other] 구간 { $total }개 중 { $ready }개 검색 준비됨
    }

journal.window.import.progress.thinking.unreadable = { $quantity ->
       *[other] { $count }개 확인하지 못함
    }

journal.window.import.progress.thinking.waiting = { $quantity ->
       *[other] { $count }개 대기 중
    }

journal.window.import.progress.time.elapsed = { $elapsed_time } 경과

journal.window.import.progress.time.hours.minutes = { $hours }시간 { $minutes }분

journal.window.import.progress.time.minutes.seconds = { $minutes }분 { $seconds }초

journal.window.import.progress.time.seconds = { $seconds }초

journal.window.import.progress.time.stage.total = { $stage_time }(총 { $total_time })

journal.window.import.removal.date.added = { $day } 추가됨

journal.window.import.removal.date.imported = { $day } 가져옴

journal.window.import.removal.items.body.day = { $day }의 신체 데이터

journal.window.import.removal.items.body.span = { $first_day }~{ $last_day }의 신체 데이터

journal.window.import.removal.items.originals = { $quantity ->
       *[other] 보관된 원본 파일 { $original_count }개
    }

journal.window.import.removal.items.segment.day = { $quantity ->
       *[other] { $day }의 구간 { $segment_count }개
    }

journal.window.import.removal.items.segment.span = { $quantity ->
       *[other] { $first_day }~{ $last_day }의 구간 { $segment_count }개
    }

journal.window.import.removal.items.workout.day = { $quantity ->
       *[other] { $day }의 운동 { $workout_count }회
    }

journal.window.import.removal.items.workout.span = { $quantity ->
       *[other] { $first_day }~{ $last_day }의 운동 { $workout_count }회
    }

journal.window.import.removal.receipt.erase.when.many = { $when ->
        [today] 복원하지 않으면 오늘 영구 삭제됩니다.
        [tomorrow] 복원하지 않으면 내일 영구 삭제됩니다.
       *[date] 복원하지 않으면 { $erase_day }에 영구 삭제됩니다.
    }

journal.window.import.removal.receipt.erase.when.one = { $when ->
        [today] 복원하지 않으면 오늘 영구 삭제됩니다.
        [tomorrow] 복원하지 않으면 내일 영구 삭제됩니다.
       *[date] 복원하지 않으면 { $erase_day }에 영구 삭제됩니다.
    }

journal.window.import.removal.receipt.erased.import = 가져오기가 내 저널에서 영구 삭제됨

journal.window.import.removal.receipt.erased.imports = { $quantity ->
       *[other] 가져오기 { $import_count }건이 내 저널에서 영구 삭제됨
    }

journal.window.import.removal.receipt.gone.more = { $quantity ->
       *[other] 그 외 { $no_longer_listed }건은 더 이상 목록에 없습니다.
    }

journal.window.import.removal.receipt.import.erase.failed = 그 가져오기를 영구 삭제하지 못했습니다

journal.window.import.removal.receipt.import.recover.failed = 그 가져오기를 복원하지 못했습니다

journal.window.import.removal.receipt.marked = { $quantity ->
       *[other] { $marked_count }건은 옮기지 못했으며 아래에 표시되어 있습니다.
    }

journal.window.import.removal.receipt.moved.imports = { $quantity ->
       *[other] 가져오기 { $import_count }건이 휴지통으로 이동됨
    }

journal.window.import.removal.receipt.none.erased.note = { $quantity ->
       *[other] 아래 목록이나 휴지통에서 찾으세요.
    }

journal.window.import.removal.receipt.none.gone = { $quantity ->
       *[other] 더 이상 여기 목록에 없습니다.
    }

journal.window.import.removal.receipt.none.still = { $quantity ->
       *[other] { $still_listed }건은 아직 내 저널에 있으며 아래에 표시되어 있습니다.
    }

journal.window.import.removal.receipt.others.gone = { $quantity ->
       *[other] 나머지는 더 이상 여기 목록에 없습니다.
    }

journal.window.import.removal.receipt.part.erased.note = { $quantity ->
       *[other] 나머지는 영구 삭제되지 않았습니다. 아래 목록이나 휴지통에서 찾으세요.
    }

journal.window.import.removal.receipt.part.recovered.note = { $quantity ->
       *[other] 나머지는 아직 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.
    }

journal.window.import.removal.receipt.partial.erase = { $quantity ->
       *[other] { $completed_quantity ->
           *[other] { $import_count }건 중 { $completed_count }건 영구 삭제됨
        }
    }

journal.window.import.removal.receipt.partial.move = { $quantity ->
       *[other] { $completed_quantity ->
           *[other] { $import_count }건 중 { $completed_count }건 휴지통으로 이동됨
        }
    }

journal.window.import.removal.receipt.partial.recover = { $quantity ->
       *[other] { $completed_quantity ->
           *[other] { $import_count }건 중 { $completed_count }건 복원됨
        }
    }

journal.window.import.removal.receipt.recovered.import = 가져오기 복원됨

journal.window.import.removal.receipt.recovered.imports = { $quantity ->
       *[other] 가져오기 { $import_count }건 복원됨
    }

journal.window.import.removal.receipt.still = { $quantity ->
       *[other] { $still_listed }건은 옮기지 못해 아직 내 저널에 있으며, 아래에 표시되어 있습니다.
    }

journal.window.import.removal.shared.erase = { $quantity ->
       *[other] 날짜 { $shared_days }일의 경우, 이 가져오기가 가져온 내용 중 일부가 내 저널의 이전 가져오기가 먼저 가져온 것이어서 영구 삭제되지 않고 남습니다. 그 내용은 이전 가져오기를 삭제할 때 함께 사라집니다.
    }

journal.window.import.removal.shared.move = { $quantity ->
       *[other] 날짜 { $shared_days }일의 경우, 이 가져오기가 가져온 내용 중 일부가 내 저널의 이전 가져오기가 먼저 가져온 것이어서 남습니다. 그 내용은 이전 가져오기를 삭제할 때 함께 사라집니다.
    }

journal.window.import.removal.waiting.many.imports = { $quantity ->
       *[other] 이 가져오기들의 구간 중 따로 휴지통에서 대기 중인 { $waiting_segments }개도 함께 영구 삭제됩니다.
    }

journal.window.import.removal.waiting.one.import = { $quantity ->
       *[other] 이 가져오기의 구간 중 따로 휴지통에서 대기 중인 { $waiting_segments }개도 함께 영구 삭제됩니다.
    }

journal.window.import.response.apple.insufficient.space = 시스템에 따르면 이 가져오기에는 여유 공간이 약{ $slot1 }{ $need }{ $slot2 }필요하고, 이 디스크에는{ $slot3 }{ $free }{ $slot4 }남아 있습니다. 공간을 약{ $slot5 }{ $difference } 확보한 다음 시작하세요.

journal.window.import.response.apple.journal.heic.skipped = { $quantity ->
       *[other] HEIC 사진 { $count }장이 제외되었습니다. HEIC 사진을 포함하려면 iphone, ipad 또는 mac의 solstone 앱으로 폴더를 가져오세요.
    }

journal.window.import.response.error.a.required.field.is.missing = 필수 입력란이 비어 있습니다.

journal.window.import.response.error.add.already.there = 그 { $slot1 } 파일의 사진은 이미 추가되어 있습니다.

journal.window.import.response.error.add.encrypted.chats = 그 { $slot1 } 파일은 암호화된 채팅의 별도 다운로드 파일이며, 아직 가져올 수 없습니다.

journal.window.import.response.error.add.holds.records = 그 { $slot1 } 파일에는 게시물, 채팅 또는 다른 활동이 들어 있어 별도로 가져와야 합니다. 그 안에 이 가져오기에 해당하는 사진이 있어도 추가할 수 없습니다.

journal.window.import.response.error.add.no.space = 내 저널이 실행되는 컴퓨터에 그 { $slot1 } 파일을 추가할 여유 공간이 부족합니다. 공간을 확보한 다음 다시 추가하세요.

journal.window.import.response.error.add.none.wanted = 그 { $slot1 } 파일에는 가져오기로 선택한 게시물과 채팅에 해당하는 사진이 없습니다.

journal.window.import.response.error.add.not.waiting = 이 가져오기가 다른 곳에서 시작되었거나 버려졌거나 변경되어 그 { $slot1 } 파일을 추가하지 않았습니다. 가져오기로 돌아가 지금 무엇이 있는지 확인하세요.

journal.window.import.response.error.add.several.folders = 그 { $slot1 } 파일에는 다운로드 파일이 두 개 이상 들어 있어 아무것도 추가하지 않았습니다. { $slot2 }에서 받은 그대로 { $slot1 } 파일을 하나씩 추가하세요.

journal.window.import.response.error.add.too.large = 그 { $slot1 } 파일을 더하면 이 가져오기가 너무 커집니다. 여기서 더 짧은 날짜 범위를 선택하고 그 { $slot1 } 파일을 다시 추가하거나, 지금 있는 내용으로 시작하세요.

journal.window.import.response.error.add.unreadable = 그 { $slot1 } 파일 또는 거기서 필요한 사진을 읽지 못했습니다. 다시 다운로드한 다음 여기에 추가하세요.

journal.window.import.response.error.could.not.read.progress = 가져오기 진행 상황을 읽지 못했습니다

journal.window.import.response.error.one.of.those.values.couldn.t = 그 값 중 하나를 사용하지 못했습니다.

journal.window.import.response.error.something.changed.so.choose.the.source = 변경된 내용이 있으니 소스를 다시 선택하세요.

journal.window.import.response.error.that.action.isn.t.available.in = 현재 상태에서는 그 작업을 사용할 수 없습니다.

journal.window.import.response.error.that.archive.couldn.t.be.previewed = 그 내보내기 파일을 미리 보지 못했습니다.

journal.window.import.response.error.that.delete.couldn.t.be.read = 삭제 요청을 읽지 못해 아무것도 삭제하지 않았습니다.

journal.window.import.response.error.that.file.is.too.large.to = 그 파일은 너무 커서 가져올 수 없습니다.

journal.window.import.response.error.that.file.isn.t.available = 그 파일을 사용할 수 없습니다.

journal.window.import.response.error.that.import.couldn.t.be.moved = 그 가져오기를 옮기지 못해 아무것도 삭제하지 않았습니다.

journal.window.import.response.error.that.import.couldn.t.be.started = 그 가져오기는 이미 있어 시작하지 못했습니다.

journal.window.import.response.error.that.import.isn.t.in.your = 그 가져오기는 내 저널에 없습니다.

journal.window.import.response.error.that.import.metadata.couldn.t.be = 그 가져오기의 메타데이터를 업데이트하지 못했습니다.

journal.window.import.response.error.that.import.metadata.couldn.t.be.variant2 = 그 가져오기의 메타데이터를 읽지 못했습니다.

journal.window.import.response.error.that.imported.content.couldn.t.be = 가져온 그 내용을 읽지 못했습니다.

journal.window.import.response.error.the.import.could.not.be.prepared = 가져오기를 준비하지 못했습니다.

journal.window.import.response.error.there.are.no.files.to.bring = 가져올 파일이 없습니다.

journal.window.import.response.error.there.is.nothing.new.in.this = 이 소스에는 새로 가져올 내용이 없습니다.

journal.window.import.response.error.there.s.nothing.to.browse.for = 이 가져오기에는 찾아볼 내용이 없습니다.

journal.window.import.response.error.this.export.is.over.gb.in = 이 내보내기 파일은 2 { $slot1 }보다 큽니다. { $slot2 }에서 더 작게 나누어 다시 내보내세요.

journal.window.import.response.error.this.import.can.t.be.deleted = 여기서는 이 가져오기를 삭제할 수 없습니다.

journal.window.import.response.error.this.import.has.already.started = 이 가져오기는 이미 시작되었습니다.

journal.window.import.response.error.this.import.or.its.source.wasn = 이 가져오기 또는 그 소스를 찾지 못했습니다. 소스를 다시 선택하세요.

journal.window.import.response.error.this.import.s.source.or.date = 이 가져오기의 소스 또는 날짜가 올바르지 않습니다.

journal.window.import.response.error.this.journal.couldn.t.be.exported = 이 저널을 내보내지 못했습니다.

journal.window.import.response.error.this.looks.like.a.strava.download = { $slot1 } 다운로드 파일로 보여 내 저널이 보관하지 않았습니다. 운동만 읽도록 { $slot2 } 카드를 사용하세요.

journal.window.import.response.error.your.journal.can.t.open.heic = 내 저널은 { $slot1 } 또는 { $slot2 } 사진을 직접 열 수 없습니다. 휴대전화나 컴퓨터의 solstone 앱으로 추가하거나, 먼저 { $slot3 } 형식으로 변환하세요.

journal.window.import.response.error.your.journal.couldn.t.finish.that = 내 저널이 그 삭제를 마치지 못했습니다. 새로 고침하여 확인하세요.

journal.window.import.response.error.your.journal.couldn.t.move.that = 내 저널이 휴지통으로 옮기지 못해 아무것도 삭제하지 않았습니다.

journal.window.import.response.error.your.journal.s.background.service.isn = 내 저널의 백그라운드 서비스가 실행 중이 아닙니다. 서비스를 시작한 다음 다시 시도하세요.

journal.window.import.response.evernote.count.attachment = { $quantity ->
       *[other] 첨부 파일 { $count }개
    }

journal.window.import.response.evernote.count.note = { $quantity ->
       *[other] 메모 { $count }개
    }

journal.window.import.response.evernote.empty = 이 내보내기 파일에는 메모가 없습니다.

journal.window.import.response.evernote.ended.empty = 이 내보내기 파일이 중간에 끝났습니다. 들어온 메모는 0개입니다.

journal.window.import.response.evernote.finish.already.in.journal = 이 메모들은 이미 내 저널에 있습니다.

journal.window.import.response.evernote.finish.attachments = { $quantity ->
       *[other] 첨부 파일 { $count }개도 함께 들어왔습니다.
    }

journal.window.import.response.evernote.finish.attachments.single.note = { $quantity ->
       *[other] 첨부 파일 { $count }개도 함께 들어왔습니다.
    }

journal.window.import.response.evernote.finish.brought.in = { $quantity ->
       *[other] 메모 { $count }개를 가져왔습니다.
    }

journal.window.import.response.evernote.finish.brought.in.both = { $new_part } { $changed_part }

journal.window.import.response.evernote.finish.brought.in.changed = { $quantity ->
       *[other] 이미 있던 메모 { $count }개에서 변경된 내용을 가져왔습니다.
    }

journal.window.import.response.evernote.finish.dated.after.today = { $quantity ->
       *[other] 메모 { $count }개는 날짜가 오늘 이후여서 제외되었습니다.
    }

journal.window.import.response.evernote.finish.ended.early = { $quantity ->
       *[other] 이 내보내기 파일이 중간에 끝났습니다. 들어온 메모는 { $count }개입니다.
    }

journal.window.import.response.evernote.finish.no.date = { $quantity ->
       *[other] 메모 { $count }개는 날짜가 없어 제외되었습니다.
    }

journal.window.import.response.evernote.notebook = 이 이름이 같은 메모는 함께 묶입니다.

journal.window.import.response.evernote.preview.dated = { $notes }, { $first }~{ $last }. { $attachments }.

journal.window.import.response.evernote.preview.encrypted = { $quantity ->
       *[other] 메모 { $count }개에 암호화된 부분이 있으며, 그 부분은 제외됩니다.
    }

journal.window.import.response.evernote.preview.undated = { $notes }. { $attachments }.

journal.window.import.response.evernote.type = 이 파일은 { $slot1 } 내보내기 파일이 아닙니다.

journal.window.import.response.originals.read = 이 선택을 불러오지 못했습니다.

journal.window.import.response.originals.unknown.source = 알 수 없는 가져오기 소스

journal.window.import.response.originals.write = 이 선택을 저장하지 못했습니다. 다시 시도하세요.

journal.window.import.response.preview.apple.go.ahead = { $slot1 } 내보내기 파일을 저장하려면 승인이 필요하므로 아무것도 가져오지 않았습니다.{ $slot2 }{ $where }: { $slot3 }{ $slot4 }

journal.window.import.response.preview.apple.other.records = { $slot1 } 항목

journal.window.import.response.preview.archive.other.files = 압축 파일의 그 밖의 파일

journal.window.import.response.preview.embedded.body = { $slot1 } 내보내기 파일과 { $slot2 } 데이터는 컴퓨터의 저널에서 가져오므로 아무것도 가져오지 않았습니다.

journal.window.import.response.preview.force.day = 안내: 이 파일에는{ $slot1 }{ $fileday } 날짜가 있고, 이전 가져오기는{ $slot2 }{ $previous } 날짜를 사용했습니다. 이 { $slot3 } 가져오기는{ $slot4 }{ $planned } 날짜를 사용합니다. 기존 구간은 옮기지 않습니다.{ $slot5 }

journal.window.import.response.removal.set.failed = 내 저널이 휴지통으로 옮기지 못했습니다.

journal.window.import.response.removal.set.held = { $reason }.

journal.window.import.response.removal.set.not.allowed = 여기서는 이 가져오기를 삭제할 수 없습니다.

journal.window.import.response.removal.set.unreadable = 이 가져오기의 일부를 읽지 못해 아무것도 삭제하지 않았습니다

journal.window.import.scope.audio.video = 오디오 또는 동영상

journal.window.import.scope.blog.export = 블로그 내보내기 파일

journal.window.import.scope.calendar.file = 캘린더 파일

journal.window.import.scope.desktop.export.zip = 내보내기 ZIP · 컴퓨터에서 하는 것이 가장 좋음

journal.window.import.scope.document.file = 문서

journal.window.import.scope.export.csv = 내보내기 CSV

journal.window.import.scope.export.zip = 내보내기 ZIP

journal.window.import.scope.export.zip.csv = 내보내기 ZIP 또는 CSV

journal.window.import.scope.export.zip.json = 내보내기 ZIP 또는 JSON

journal.window.import.scope.image.file = 이미지

journal.window.import.scope.local.folder = 로컬 폴더

journal.window.import.scope.notebook.file = 노트 파일

journal.window.import.scope.paste.text = 붙여넣은 텍스트

journal.window.import.section.heading.confirm.import.details = 가져오기 세부 정보 확인

journal.window.import.section.heading.import.history = 가져오기 기록

journal.window.import.section.heading.quick.import = 빠른 가져오기

journal.window.import.section.heading.sync.sources = 동기화 소스

journal.window.import.selection.additional = { $quantity ->
       *[other] 외 { $additional_count }건
    }

journal.window.import.selection.count = { $quantity ->
       *[other] { $selected_count }건 선택됨
    }

journal.window.import.selection.file.name = { $file_name } 선택

journal.window.import.source.apple.health.description = { $slot1 } 내보내기 파일에서 운동, 수면, 측정값 가져오기

journal.window.import.source.apple.health.name = { $slot1 }

journal.window.import.source.apple.health.upload.prompt = iphone의 건강 앱에서 받은 export.zip 업로드

journal.window.import.source.apple.journal.description = { $slot1 } 내보내기 파일에서 항목, 사진, 음성 녹음 가져오기

journal.window.import.source.apple.journal.name = { $slot1 }

journal.window.import.source.apple.journal.upload.prompt = iphone, ipad 또는 mac의 { $slot1 } 업로드

journal.window.import.source.apple.notes.name = { $slot1 }

journal.window.import.source.audio.archive.description = { $slot1 } 녹음 파일을 원래 녹음 시각과 함께 가져오기

journal.window.import.source.audio.archive.name = 오디오 보관함

journal.window.import.source.audio.archive.upload.prompt = 녹음 파일 폴더의 전체 경로 붙여넣기

journal.window.import.source.blog.description = 예전 블로그의 게시물과 댓글을 내 저널로 가져오기

journal.window.import.source.blog.name = 예전 블로그

journal.window.import.source.blog.upload.prompt = 블로그 내보내기 파일 선택

journal.window.import.source.chatgpt.description = { $slot1 } 대화 기록 가져오기

journal.window.import.source.chatgpt.name = { $slot1 }

journal.window.import.source.chatgpt.upload.prompt = { $slot1 } 내보내기 { $slot2 } 파일 업로드

journal.window.import.source.claude.description = { $slot1 } 대화 기록 가져오기

journal.window.import.source.claude.name = { $slot1 }

journal.window.import.source.claude.upload.prompt = { $slot1 } 내보내기 { $slot2 } 파일 업로드

journal.window.import.source.day.one.description = { $slot1 } 저널의 항목과 첨부 파일

journal.window.import.source.day.one.name = { $slot1 }

journal.window.import.source.day.one.upload.prompt = { $slot1 } { $slot2 } 내보내기의 { $slot3 } 파일 선택

journal.window.import.source.daylio.choose = { $slot1 } { $slot2 } 파일 선택

journal.window.import.source.daylio.description = { $slot1 }에 저장한 기분, 활동, 메모 가져오기

journal.window.import.source.daylio.name = { $slot1 }

journal.window.import.source.document.description = { $slot1 } 문서 가져오기

journal.window.import.source.document.name = 문서

journal.window.import.source.document.upload.prompt = { $slot1 } 파일 업로드

journal.window.import.source.evernote.description = { $slot1 } 내보내기 파일에서 메모 가져오기

journal.window.import.source.evernote.name = { $slot1 }

journal.window.import.source.evernote.upload.prompt = { $slot1 } 내보내기 파일 업로드

journal.window.import.source.facebook.description = { $slot1 } 내보내기 파일의 게시물, 댓글, 이벤트, 채팅

journal.window.import.source.facebook.name = { $slot1 }

journal.window.import.source.facebook.upload.prompt = { $slot1 } 내보내기의 { $slot2 } 파일 선택

journal.window.import.source.gemini.description = Google { $slot1 } 활동 기록 가져오기

journal.window.import.source.gemini.name = { $slot1 }

journal.window.import.source.gemini.upload.prompt = { $slot1 } { $slot2 } 파일 업로드

journal.window.import.source.ics.description = { $slot1 }, { $slot2 } 또는 { $slot3 }에서 일정 가져오기

journal.window.import.source.ics.name = 캘린더

journal.window.import.source.ics.upload.prompt = { $slot1 } 파일 또는 { $slot2 } 내보내기 파일 업로드

journal.window.import.source.image.description = 사진이나 스크린샷을 추가하면 모델이 내용을 설명합니다

journal.window.import.source.image.name = 이미지

journal.window.import.source.image.upload.prompt = 이미지 업로드({ $slot1 }, { $slot2 }, { $slot3 }, { $slot4 })

journal.window.import.source.journal.archive.description = 다른 저널의 전체 저널 내보내기 파일 가져오기

journal.window.import.source.journal.archive.name = 저널

journal.window.import.source.journal.archive.upload.prompt = 저널 내보내기 { $slot1 } 파일 업로드

journal.window.import.source.linkedin.description = { $slot1 } 내보내기 파일의 게시물, 댓글, 1촌, 이벤트, 메시지

journal.window.import.source.linkedin.name = { $slot1 }

journal.window.import.source.linkedin.upload.prompt = { $slot2 } 내보내기의 { $slot1 } 파일 선택

journal.window.import.source.mem.description = { $slot1 } 내보내기 파일의 메모와 사진

journal.window.import.source.mem.name = { $slot1 }

journal.window.import.source.mem.upload.prompt = { $slot2 } 내보내기의 { $slot1 } 파일 선택

journal.window.import.source.quick.description = 텍스트를 붙여넣거나 아무 파일이나 놓아 빠르게 가져오기

journal.window.import.source.quick.name = 빠른 가져오기

journal.window.import.source.quick.upload.prompt = 텍스트를 붙여넣거나 파일을 끌어다 놓기

journal.window.import.source.recording.description = 회의나 대화의 오디오 가져오기

journal.window.import.source.recording.name = 회의 오디오

journal.window.import.source.recording.upload.prompt = 오디오, 동영상 또는 이미지 파일 업로드

journal.window.import.source.strava.description = { $slot1 } 다운로드 파일에서 운동 가져오기

journal.window.import.source.strava.name = { $slot1 }

journal.window.import.source.strava.upload.prompt = { $slot1 } 다운로드 { $slot2 } 파일 또는 그 안의 { $slot3 } 파일만 업로드

journal.window.import.stage.names.audio.segmenting.splitting.audio = 오디오 나누는 중…

journal.window.import.stage.names.cleanup.finishing.up = 마무리 중…

journal.window.import.stage.names.detection.detecting.content.type = 내용 유형 감지 중…

journal.window.import.stage.names.entities.merging.entities = 개체 합치는 중…

journal.window.import.stage.names.execution.reading.the.import = 가져올 내용 읽는 중…

journal.window.import.stage.names.facets.merging.facets = 패싯 합치는 중…

journal.window.import.stage.names.importing.reading.the.import = 가져올 내용 읽는 중…

journal.window.import.stage.names.imports.copying.prior.imports = 이전 가져오기 복사 중…

journal.window.import.stage.names.indexing.building.search.index = 검색 색인 만드는 중…

journal.window.import.stage.names.initialization.preparing = 준비 중…

journal.window.import.stage.names.processing.processing.entries = 항목 처리 중…

journal.window.import.stage.names.segmenting.preparing.segments = 구간 준비 중…

journal.window.import.stage.names.segments.merging.segments = 구간 합치는 중…

journal.window.import.stage.names.transcribing.transcribing.audio = 오디오 전사 중…

journal.window.import.stage.names.transcription.transcribing.audio = 오디오 전사 중…

journal.window.import.stage.names.writing.writing.to.journal = 저널에 쓰는 중…

journal.window.import.status.completed = 완료됨

journal.window.import.status.conflict.already.imported = 이미 가져온 파일입니다. 일부를 삭제했다면 휴지통에서 복원하거나, 가져오기 전체를 삭제하고 파일을 다시 가져오세요.

journal.window.import.status.conflict.already.started = 이 가져오기는 이미 시작되었습니다. 가져오기에서 진행 상황을 확인하세요.

journal.window.import.status.conflict.changed = 이 가져오기가 변경되었습니다. 페이지를 새로 고치고 다시 시도하세요.

journal.window.import.status.error.failed = 가져오기 실패

journal.window.import.status.error.never.completed = 가져오기가 완료되지 않음

journal.window.import.status.error.unavailable = 가져오기 상태를 확인할 수 없음

journal.window.import.status.error.unconfirmed = 이 가져오기가 끝났는지 확인하지 못했습니다.

journal.window.import.status.error.with.stage = { $error }({ $stage })

journal.window.import.status.failed = 실패

journal.window.import.status.failed.line.detect = 파일을 확인하는 중 실패

journal.window.import.status.failed.line.execution = 파일을 처리하는 중 실패

journal.window.import.status.failed.line.publication = 내 저널에 저장하는 중 실패

journal.window.import.status.failed.line.timeout = 끝나기 전에 시간 초과됨

journal.window.import.status.pending = 대기 중

journal.window.import.status.running = 실행 중

journal.window.import.status.stage.detect = 파일 확인 중

journal.window.import.status.stage.execution = 파일 처리 중

journal.window.import.status.stage.finalization = 마무리 중

journal.window.import.status.stage.interrupted = 중단됨

journal.window.import.status.stage.publication = 내 저널에 저장 중

journal.window.import.status.stage.storage = 저장된 상태 확인 중

journal.window.import.status.stage.timeout = 시간 초과됨

journal.window.import.status.stage.unknown = 처리 중

journal.window.import.status.status.unavailable = 상태를 확인할 수 없음

journal.window.import.status.stopped = 중지됨

journal.window.import.status.text.any.supported.file = 지원되는 모든 파일

journal.window.import.status.text.failed = 실패

journal.window.import.status.text.paste.the.full.path.to.your = 폴더의 전체 경로 붙여넣기

journal.window.import.status.text.please.provide.a.file.or.paste = 파일을 제공하거나 텍스트를 붙여넣으세요

journal.window.import.status.text.select.a.file.to.import = 가져올 파일 선택

journal.window.import.status.text.the.date.is.required.before.starting = 가져오기를 시작하기 전에 날짜를 지정해야 합니다.

journal.window.import.status.text.unknown.error = 알 수 없는 오류

journal.window.import.status.text.validation.failed = 유효성 검사 실패

journal.window.import.status.unavailable.line.storage = 저장된 상태를 확인하지 못함

journal.window.import.status.unconfirmed = 확인되지 않음

journal.window.import.status.unconfirmed.line.finalization = 끝났는지 확인하지 못함

journal.window.import.status.unconfirmed.line.interrupted = 끝나기 전에 중단됨

journal.window.import.status.unconfirmed.line.publication = 내 저널에 저장되었는지 확인하지 못함

journal.window.import.status.unconfirmed.line.timeout = 확인하지 못한 채 시간 초과됨

journal.window.import.strings.activities.activities = 활동

journal.window.import.strings.artifact.paths.artifact.paths = 결과물 경로

journal.window.import.strings.body.didnt.start.didn.t.start = 시작되지 않음

journal.window.import.strings.body.failed.not.brought.in = 가져오지 못함

journal.window.import.strings.body.partly.saved.partly.saved = 일부 저장됨

journal.window.import.strings.body.stopped.stopped = 중지됨

journal.window.import.strings.check.status.check.status = 상태 확인

journal.window.import.strings.checking.status.checking.status = 상태 확인 중…

journal.window.import.strings.collision.title.owner.identity.differs.between.journals = 두 저널의 소유자 신원이 서로 다름

journal.window.import.strings.completed.at.completed.at = 완료 시각

journal.window.import.strings.completed.completed = 완료됨

journal.window.import.strings.created.files.created.files = 생성된 파일

journal.window.import.strings.date.range.date.range = 날짜 범위

journal.window.import.strings.date.source.date.source = 날짜 소스

journal.window.import.strings.date.source.fallback.import.time.no.date.in.photo = 가져온 시각(사진에 날짜 없음)

journal.window.import.strings.date.source.owner.chosen.by.you = 직접 선택함

journal.window.import.strings.date.source.photo.from.photo = 사진에서

journal.window.import.strings.decisions.decisions = 결정 사항

journal.window.import.strings.delete.import.delete.this.import = 이 가져오기 삭제

journal.window.import.strings.detected.time.detected.time = 감지된 시각

journal.window.import.strings.drawer.unavailable.drawer.renderer.unavailable = 세부 정보 창 렌더러를 사용할 수 없음

journal.window.import.strings.entities.entities = 개체

journal.window.import.strings.entries.entries = 항목

journal.window.import.strings.error.error = 오류

journal.window.import.strings.facets.facets = 패싯

journal.window.import.strings.failed.at.failed.at = 실패 시각

journal.window.import.strings.failed.failed = 실패

journal.window.import.strings.failed.line.failed.while.processing = 처리하는 중 실패

journal.window.import.strings.failed.stage.failed.stage = 실패한 단계

journal.window.import.strings.file.file = 파일

journal.window.import.strings.file.size.file.size = 파일 크기

journal.window.import.strings.files.created.files.created = 생성된 파일

journal.window.import.strings.files.files = 파일

journal.window.import.strings.has.gaps.contains.gaps = 빈 구간 있음

journal.window.import.strings.image.description.gap.detail.image.saved.without.visual.description = 시각적 설명 없이 이미지 저장됨

journal.window.import.strings.import.time.import.time = 가져온 시각

journal.window.import.strings.imports.imports = 가져오기 항목

journal.window.import.strings.merge.highlights.merge.highlights = 합치기 주요 내용

journal.window.import.strings.merge.summary.merge.summary = 합치기 요약

journal.window.import.strings.mime.type.mime.type = MIME 유형

journal.window.import.strings.not.started.not.started = 시작되지 않음

journal.window.import.strings.nothing.to.import.nothing.to.import = 가져올 내용 없음

journal.window.import.strings.original.file.original.file = 원본 파일

journal.window.import.strings.pending.pending = 대기 중

journal.window.import.strings.photo.fallback.notice.no.date.in.photo.placed.at = 사진에 날짜 없음 · 가져온 시각에 배치됨

journal.window.import.strings.preparing.preview.preparing.preview = 미리보기 준비 중…

journal.window.import.strings.preview.failed.couldn.t.prepare.a.preview.try = 미리보기를 준비하지 못했습니다. 다시 시도하세요.

journal.window.import.strings.preview.import.preview.import = 가져오기 미리보기

journal.window.import.strings.processing.facts.processing.facts = 처리 정보

journal.window.import.strings.processing.processing = 처리 중…

journal.window.import.strings.profile.link.review.profile.settings = 프로필 설정 검토

journal.window.import.strings.raw.payload.raw.payload = 원시 페이로드

journal.window.import.strings.running.running = 실행 중

journal.window.import.strings.saved.saved = 저장됨

journal.window.import.strings.segments.segments = 구간

journal.window.import.strings.setting.setting = 배경

journal.window.import.strings.source.source = 소스

journal.window.import.strings.stage.stage = 단계

journal.window.import.strings.staged.entities.staged.entities = 보류되어 추가되지 않은 개체

journal.window.import.strings.staging.staging = 보류 폴더

journal.window.import.strings.start.import.start.import = 가져오기 시작

journal.window.import.strings.start.unconfirmed.couldn.t.confirm.whether.the.import = 가져오기가 시작되었는지 확인하지 못했습니다. 다른 작업을 하기 전에 상태를 확인하세요.

journal.window.import.strings.start.unknown.detail.this.file.is.saved.but.its = 이 파일은 저장되었지만, 기록만으로는 가져오기가 시작되었는지 확인되지 않습니다.

journal.window.import.strings.start.unknown.start.status.unknown = 시작 상태 알 수 없음

journal.window.import.strings.starting.starting = 시작 중…

journal.window.import.strings.status.failed.couldn.t.load.the.import.s = 가져오기 상태를 불러오지 못했습니다. 다시 확인하세요.

journal.window.import.strings.status.unavailable.import.status.unavailable = 가져오기 상태를 확인할 수 없음

journal.window.import.strings.summary.errors.summary.errors = 요약 오류

journal.window.import.strings.target.day.target.day = 대상 날짜

journal.window.import.strings.unavailable.pages.unavailable.pages = 사용할 수 없는 페이지

journal.window.import.strings.unconfirmed.explanation.this.import.couldn.t.be.confirmed = 이 가져오기가 끝났는지 확인하지 못했습니다.

journal.window.import.strings.unconfirmed.import.unconfirmed = 가져오기 확인되지 않음

journal.window.import.strings.untimed.transcript = 이 파일에서 발언 시각을 찾지 못해 가져오기 시작 시각에 구간 하나로 들어갔으며, 각 줄은 쓰인 그대로입니다. 전사문에 저널이 아직 읽지 못하는 방식으로 시각이 표시되어 있다면 { $ask_start }추가해 달라고 요청{ $ask_end }하세요.

journal.window.import.strings.upload.facts.upload.facts = 업로드 정보

journal.window.import.strings.uploaded.at.uploaded.at = 업로드한 시각

journal.window.import.strings.view.day.view.that.day = 해당 날짜 보기

journal.window.import.switcher.lede = 직접 선택하여 가져온 파일과 내보내기 파일입니다.

journal.window.import.switcher.review.sr = ({ $count }건 검토할 준비가 됨)

journal.window.import.takeoutphotos.action.cancel = 가져오기 취소

journal.window.import.takeoutphotos.action.confirm = { $quantity ->
       *[other] 사진 { $display }장 가져오기
    }

journal.window.import.takeoutphotos.action.confirmremaining = { $quantity ->
       *[other] 남은 사진 { $display }장 가져오기
    }

journal.window.import.takeoutphotos.action.finish = 가져오기 마치기

journal.window.import.takeoutphotos.action.tryagain = 다시 시도

journal.window.import.takeoutphotos.action.viewimport = 이 가져오기 보기

journal.window.import.takeoutphotos.back = 가져오기로 돌아가기

journal.window.import.takeoutphotos.cancelled.heading = 가져오기 취소됨

journal.window.import.takeoutphotos.cancelled.nomore = 사진이 더 들어오지 않습니다. 내보내기 파일은 원래 위치에 그대로 있습니다.

journal.window.import.takeoutphotos.cancelled.none = 내 저널에 아무것도 추가되지 않았습니다. 내보내기 파일은 원래 위치에 그대로 있습니다.

journal.window.import.takeoutphotos.checked = { $quantity ->
       *[other] 사진 { $display }장을 원래 위치에서 확인했습니다.
    }

journal.window.import.takeoutphotos.confirmed.body = 확인되었습니다. 이제 컴퓨터의 solstone 앱이 선택한 사진을 가져올 수 있습니다. 진행 상황을 보려면 solstone 앱으로 돌아가세요. 내보내기 파일은 기본 사본으로 원래 위치에 그대로 있습니다.

journal.window.import.takeoutphotos.confirmed.bodydevice = 확인되었습니다. 이제 { $device } 기기의 solstone 앱이 선택한 사진을 가져올 수 있습니다. 진행 상황을 보려면 solstone 앱으로 돌아가세요. 내보내기 파일은 기본 사본으로 원래 위치에 그대로 있습니다.

journal.window.import.takeoutphotos.confirmed.heading = Google 테이크아웃 사진 가져오는 중

journal.window.import.takeoutphotos.confirmed.waitingclaim = solstone 앱이 사진을 가져오기 시작하기를 기다리고 있습니다.

journal.window.import.takeoutphotos.fromdevice = { $device }에서

journal.window.import.takeoutphotos.heading = Google 테이크아웃 사진 검토

journal.window.import.takeoutphotos.heading.finish = Google 테이크아웃 사진 가져오기 마치기

journal.window.import.takeoutphotos.heading.resuming = 남은 Google 테이크아웃 사진 확인

journal.window.import.takeoutphotos.idle.body = 컴퓨터의 solstone 앱에 있는 가져오기에서 스캔을 시작한 다음, 거기서 검토 링크를 여세요.

journal.window.import.takeoutphotos.idle.heading = 검토 대기 중인 Google 테이크아웃 사진 없음

journal.window.import.takeoutphotos.leftout.ambiguous = 날짜 또는 일치 여부가 불분명함

journal.window.import.takeoutphotos.leftout.busymoments = 촬영이 많은 순간의 추가 사진

journal.window.import.takeoutphotos.leftout.footer = 제외된 항목의 사진 내용은 전혀 보관하지 않습니다. 내보내기 파일은 그대로 유지됩니다.

journal.window.import.takeoutphotos.leftout.localdups = 이 내보내기 파일 안의 중복 사본

journal.window.import.takeoutphotos.leftout.localdupsnote = 내보내기 파일 안의 여분 사본을 로컬에서 하나로 정리함

journal.window.import.takeoutphotos.leftout.neardups = 거의 같은 사진

journal.window.import.takeoutphotos.leftout.noise = 제외된 그 밖의 사진

journal.window.import.takeoutphotos.leftout.other = 제외된 그 밖의 항목

journal.window.import.takeoutphotos.leftout.outsiderange = 선택한 날짜 범위 밖

journal.window.import.takeoutphotos.leftout.rejected = 휴지통에 있거나 제외됨

journal.window.import.takeoutphotos.leftout.screenshots = 스크린샷

journal.window.import.takeoutphotos.leftout.shared = 공유 사진

journal.window.import.takeoutphotos.leftout.sharednote = 즐겨찾기에 추가하지 않은 공유 사진 또는 파트너 공유 사진

journal.window.import.takeoutphotos.leftout.trigger = { $quantity ->
       *[other] 항목 { $display }개 제외됨
    }

journal.window.import.takeoutphotos.leftout.uncertain = 출처 또는 세부 정보가 불확실함

journal.window.import.takeoutphotos.leftout.undated = 촬영 날짜 없음

journal.window.import.takeoutphotos.leftout.undatednote = 신뢰할 수 있는 촬영 날짜가 없는 항목은 제외됩니다

journal.window.import.takeoutphotos.leftout.unreadable = 읽을 수 없는 항목

journal.window.import.takeoutphotos.leftout.unsupportedformat = 지원되지 않는 형식의 사진

journal.window.import.takeoutphotos.leftout.unsupportedformatnote = HEIC처럼 JPEG와 PNG가 아닌 형식

journal.window.import.takeoutphotos.leftout.videos = 동영상

journal.window.import.takeoutphotos.localdups = { $quantity ->
       *[other] 이 내보내기 파일 안의 중복 사본 { $display }개를 로컬에서 하나로 정리했습니다.
    }

journal.window.import.takeoutphotos.pinnedrange = 이전에 선택한 날짜 범위를 유지합니다: { $range }.

journal.window.import.takeoutphotos.range.all = 전체

journal.window.import.takeoutphotos.range.allsince = 전체({ $earliest }부터)

journal.window.import.takeoutphotos.range.empty = 이 날짜 범위에는 선택된 사진이 없습니다. 사진을 가져오려면 더 넓은 범위를 선택하세요.

journal.window.import.takeoutphotos.range.heading = 가져올 날짜

journal.window.import.takeoutphotos.range.oneyear = 지난 1년

journal.window.import.takeoutphotos.range.sixmonths = 지난 6개월

journal.window.import.takeoutphotos.range.thirtydays = 지난 30일

journal.window.import.takeoutphotos.recap.leftout = { $quantity ->
       *[other] 선택된 사진 { $display }장은 이전에 내 저널에서 제외되어 이번에도 들어오지 않았습니다.
    }

journal.window.import.takeoutphotos.recap.matched = { $quantity ->
       *[other] 선택된 사진 { $display }장은 이미 내 저널에 있는 사진과 일치하여 연결된 상태로 유지됩니다.
    }

journal.window.import.takeoutphotos.recap.received = { $quantity ->
       *[other] 사진 { $display }장은 이미 내 저널에 도착했으며 그대로 유지됩니다.
    }

journal.window.import.takeoutphotos.recap.suppressed = { $quantity ->
       *[other] 선택된 사진 { $display }장은 이전에 내 저널에서 제거되어 이번에도 들어오지 않았습니다.
    }

journal.window.import.takeoutphotos.resuming.lostack = 선택된 사진은 모두 이미 내 저널에서 확인되었습니다. 사진을 더 보내지 않고 이 가져오기를 마치려면 확인하세요.

journal.window.import.takeoutphotos.resuming.remaining = { $quantity ->
       *[other] 가져올 사진이 { $display }장 남았습니다.
    }

journal.window.import.takeoutphotos.stale.body = 이 검토는 끝났거나 취소되었거나 만료되었을 수 있습니다. 컴퓨터의 solstone 앱에 있는 가져오기에서 스캔을 시작하거나 다시 스캔하세요.

journal.window.import.takeoutphotos.stale.heading = 이 검토 링크는 더 이상 활성 상태가 아닙니다

journal.window.import.takeoutphotos.stalenotice = 이 검토가 변경되어 아래에 최신 개수가 표시됩니다.

journal.window.import.takeoutphotos.summary.plain = { $quantity ->
       *[other] 내 저널이 기억에 남는 사진 { $display }장을 선택했습니다.
    }

journal.window.import.takeoutphotos.summary.single = { $quantity ->
       *[other] 내 저널이 기억에 남는 사진 { $display }장을 선택했습니다({ $date }).
    }

journal.window.import.takeoutphotos.summary.span = 내 저널이 기억에 남는 사진 { $display }장을 선택했습니다({ $earliest }~{ $latest }).

journal.window.import.takeoutphotos.tgznote = TGZ 압축 파일은 확인한 뒤 컴퓨터에서 로컬로 한 번 더 읽어야 합니다.

journal.window.import.takeoutphotos.thinkingnotsetup = 생각이 아직 설정되지 않았습니다. 그래도 이 사진들은 지금 들어와 설명을 기다릴 수 있습니다.

journal.window.import.takeoutphotos.unavailable.body = 내 저널이 아직 Google 테이크아웃 사진 검토를 지원하지 않습니다. 내 저널을 업데이트한 다음, 컴퓨터의 solstone 앱에 있는 가져오기에서 스캔을 시작하세요.

journal.window.import.takeoutphotos.unavailable.heading = Google 테이크아웃 사진을 검토하려면 내 저널을 업데이트하세요

journal.window.import.takeoutphotos.units.days = { $quantity ->
       *[other] { $display }일
    }

journal.window.import.takeoutphotos.units.gloss = 새 사진은 검색할 수 있도록 각각 한 번씩 설명됩니다. 내 저널은 이미 있는 사진과 완전히 같은 사본을 찾으면, 사본을 더 추가하지 않고 도착할 때 연결합니다. 이전 날짜는 최근 날짜 다음에, 최신 날짜부터 차례로 실행됩니다. 내보내기 파일은 기본 사본으로 원래 위치에 그대로 있습니다.

journal.window.import.takeoutphotos.units.heading = 이 가져오기가 처리할 내용

journal.window.import.takeoutphotos.units.photos = { $quantity ->
       *[other] 사진 { $display }장
    }

journal.window.import.takeoutphotos.units.segments = { $quantity ->
       *[other] 구간 약 { $display }개
    }

journal.window.import.takeoutphotos.units.thoughts = { $quantity ->
       *[other] 생각 약 { $display }개
    }

journal.window.import.takeoutphotos.unreadableskipped = { $quantity ->
       *[other] 항목 { $display }개를 스캔 중에 읽지 못해 건너뛰었습니다.
    }

journal.window.import.takeoutphotos.unsupportedskipped = { $quantity ->
       *[other] 지원되지 않는 형식의 사진 { $display }장을 스캔 중에 건너뛰었습니다.
    }

journal.window.import.takeoutphotos.updateerror = 내 저널에 연결하지 못해 이 검토를 업데이트하지 못했습니다. 다시 시도하세요.

journal.window.import.transfer.action.cancel = 취소

journal.window.import.transfer.browser.note = 끝날 때까지 이 페이지를 열어 두세요. 중지되면 이 브라우저에서 같은 파일을 다시 선택하여 중지된 곳부터 이어갈 수 있습니다.

journal.window.import.transfer.checking = { $filename } · 전체 파일 확인 중

journal.window.import.transfer.detail.progress = { $filename } · { $total } 중 { $sent }({ $percent }%)

journal.window.import.transfer.discard.action = 업로드 버리기

journal.window.import.transfer.discard.body.device = 지금까지 내 저널에 업로드된 { $sent } 분량을 버리므로 업로드를 다시 시작해야 합니다. 내 { $device }에서는 아무것도 바뀌지 않습니다.

journal.window.import.transfer.discard.body.empty = 이 업로드를 중지하므로 다시 시작해야 합니다. 내 기기에서는 아무것도 바뀌지 않습니다.

journal.window.import.transfer.discard.body.generic = 지금까지 내 저널에 업로드된 { $sent } 분량을 버리므로 업로드를 다시 시작해야 합니다. 내 기기에서는 아무것도 바뀌지 않습니다.

journal.window.import.transfer.discard.keep.paused = 일시 중지된 업로드 유지

journal.window.import.transfer.discard.keep.uploading = 계속 업로드

journal.window.import.transfer.discard.title = 이 업로드를 버리시겠습니까?

journal.window.import.transfer.error.expired = 완료되지 않은 이 가져오기는 더 이상 열려 있지 않습니다. 처음부터 다시 시도하세요.

journal.window.import.transfer.error.integrity = 파일이 온전하게 도착하지 않았습니다. 다시 보내세요.

journal.window.import.transfer.error.no.space = 지금은 이 { $total } 파일을 저장할 공간이 부족합니다. 내 저널이 있는 곳의 공간을 확보하거나 완료되지 않은 가져오기를 취소하고 다시 시도하세요.

journal.window.import.transfer.paused.device.detail = { $filename } · { $total } 중 { $sent } · 내 { $device }에서 전송이 재개되면 여기서부터 이어집니다

journal.window.import.transfer.paused.device.heading = 일시 중지됨 · 내 { $device }에서

journal.window.import.transfer.paused.generic.detail = { $filename } · { $total } 중 { $sent } · 전송이 재개되면 여기서부터 이어집니다

journal.window.import.transfer.paused.generic.heading = 일시 중지됨 · 페어링된 기기에서

journal.window.import.transfer.paused.other.browser.detail = { $filename } · { $total } 중 { $sent } · 여기서부터 이어가려면 그 브라우저에서 같은 파일을 다시 선택하세요

journal.window.import.transfer.paused.other.browser.heading = 일시 중지됨 · 브라우저에서

journal.window.import.transfer.paused.retrying.detail = { $filename } · { $total } 중 { $sent } · 이 페이지가 열려 있는 동안 계속 시도합니다

journal.window.import.transfer.paused.this.browser.detail = { $filename } · { $total } 중 { $sent } · 여기서부터 이어가려면 이 브라우저에서 같은 파일을 다시 선택하세요

journal.window.import.transfer.paused.this.browser.heading = 일시 중지됨 · 이 브라우저에서

journal.window.import.transfer.receiving.browser = 브라우저에서 받는 중

journal.window.import.transfer.receiving.device = 내 { $device }에서 받는 중

journal.window.import.transfer.receiving.generic = 페어링된 기기에서 받는 중

journal.window.import.transfer.sending.this.browser = 이 브라우저에서 보내는 중

journal.window.import.unit.record = 항목

journal.window.import.unit.records = 항목

journal.window.import.upload.accepted.formats = 지원 형식: { $formats }

journal.window.import.upload.duplicate.running = 이 가져오기는 이미 진행 중입니다.

journal.window.import.upload.duplicate.running.named = 이 가져오기는 이미 { $import_id } 항목으로 진행 중입니다.

journal.window.import.upload.duplicate.saved = 이 파일은 이미 처리 대기 중입니다.

journal.window.import.upload.duplicate.saved.named = 이 파일은 이미 { $import_id } 항목으로 처리 대기 중입니다.

journal.window.import.upload.saved.named = { $name }: 저장됨

journal.window.import.upload.saved.setup.unconfirmed = { $name }: 저장되었지만 가져오기 설정을 확인하지 못했습니다. 다시 선택하기 전에 가져오기를 확인하세요.

journal.window.import.visible.text.a.short.note.about.what.this = 나중에 찾기 쉽도록 무엇인지 적는 짧은 메모

journal.window.import.visible.text.checking.import = 가져오기 확인 중…

journal.window.import.visible.text.completed = 완료됨

journal.window.import.visible.text.configure.and.start = 옵션

journal.window.import.visible.text.contains.gaps = 빈 구간 있음

journal.window.import.visible.text.content = 내용

journal.window.import.visible.text.couldn.t.check.status.reload.to = 상태를 확인하지 못했습니다. 다시 시도하려면 새로 고치세요.

journal.window.import.visible.text.couldn.t.load.import.details = 가져오기 세부 정보를 불러오지 못했습니다.

journal.window.import.visible.text.couldn.t.load.more.imports = 가져오기를 더 불러오지 못했습니다.

journal.window.import.visible.text.couldn.t.load.this.choice.reopen = 이 선택을 불러오지 못했습니다. 다시 시도하려면 가져오기를 다시 여세요.

journal.window.import.visible.text.couldn.t.save.this.choice.try = 이 선택을 저장하지 못했습니다. 다시 시도하세요.

journal.window.import.visible.text.date.range = 날짜 범위:

journal.window.import.visible.text.drop.a.file.here.or.choose = 여기에 파일을 놓거나 하나를 선택하세요

journal.window.import.visible.text.duration = 길이:

journal.window.import.visible.text.entities.seeded = 추가된 개체:

journal.window.import.visible.text.entries.written = 저장된 항목:

journal.window.import.visible.text.error = 오류:

journal.window.import.visible.text.error.loading.content = 내용을 불러오는 중 오류 발생

journal.window.import.visible.text.error.loading.content.variant2 = 내용을 불러오는 중 오류 발생

journal.window.import.visible.text.folder.saved.but.import.setup.could = 폴더는 저장되었지만 가져오기 설정을 확인하지 못했습니다. 다시 선택하기 전에 가져오기를 확인하세요.

journal.window.import.visible.text.import.id = 가져오기 ID:

journal.window.import.visible.text.leave.this.empty.to.use.recording = 녹음 파일 이름을 사용하려면 비워 두세요. 매니페스트와 해당 녹음 파일은 선택한 폴더에 함께 있어야 합니다. 매니페스트에서 자체 시각을 지정할 수 있습니다.

journal.window.import.visible.text.loading = 불러오는 중…

journal.window.import.visible.text.loading.content = 내용을 불러오는 중…

journal.window.import.visible.text.loading.imports = 가져오기를 불러오는 중…

journal.window.import.visible.text.no.content.available = 사용할 수 있는 내용 없음

journal.window.import.visible.text.no.creation.date.was.found.in = 이 파일에서 생성 날짜를 찾지 못했습니다. 날짜를 선택하거나 업로드 날짜를 그대로 두세요.

journal.window.import.visible.text.no.items.found = 찾은 항목 없음

journal.window.import.visible.text.optional = (선택 사항)

journal.window.import.visible.text.original.saved.description.unavailable = 원본 저장됨(설명 사용할 수 없음)

journal.window.import.visible.text.overview = 개요

journal.window.import.visible.text.overview.unavailable = 개요를 사용할 수 없음

journal.window.import.visible.text.paste.text.or.drop.a.file = 텍스트를 붙여넣거나 파일을 놓으세요. 들어가기 전에 날짜를 확인하게 됩니다.

journal.window.import.visible.text.preparing.preview = 미리보기 준비 중…

journal.window.import.visible.text.preview.import = 가져오기 미리보기

journal.window.import.visible.text.preview.then.merge.your.archive = 미리 본 다음 내보내기 파일 합치기

journal.window.import.visible.text.preview.your.recordings = 녹음 파일 미리보기

journal.window.import.visible.text.progress = 진행 상황

journal.window.import.visible.text.ready.to.sync.recordings.into.your = 녹음 파일을 내 저널로 동기화할 준비가 되었습니다.

journal.window.import.visible.text.saving.folder.this.can.take.a = 폴더 저장 중… 폴더가 크면 시간이 걸릴 수 있습니다.

journal.window.import.visible.text.select.this.tab.to.browse.imported = 가져온 내용을 찾아보려면 이 탭을 선택하세요

journal.window.import.visible.text.stalled = 멈춤

journal.window.import.visible.text.stalled.no.updates.in.minutes = 멈춤: 10분 동안 업데이트가 없습니다.

journal.window.import.visible.text.start.import = 가져오기 시작

journal.window.import.visible.text.starting = 시작 중

journal.window.import.visible.text.status.unavailable = 상태를 확인할 수 없음

journal.window.import.visible.text.still.working = 아직 처리 중…

journal.window.import.visible.text.the.zip.includes.your.settings.and = ZIP 파일에는 설정과 자격 증명이 포함됩니다. 처리 로그, 다시 만들 수 있는 색인과 캐시, 잠금 파일, 임시 파일은 제외됩니다. 합치기를 해도 받는 저널의 설정과 연결은 유지됩니다.

journal.window.import.visible.text.this.import.could.not.be.confirmed = 이 가져오기를 확인하지 못했습니다. 다시 선택하기 전에 가져오기를 확인하세요.

journal.window.import.visible.text.this.import.couldn.t.be.confirmed = 이 가져오기가 끝났는지 확인하지 못했습니다.

journal.window.import.visible.text.this.pdf.uses.its.own.dates = 이 { $slot1 } 파일은 자체 날짜를 사용합니다. 이 파일의 날짜를 선택할 수 있습니다.

journal.window.import.visible.text.to.take.a.copy.out.of.this.journal = 이 저널의 사본을 꺼내려면 내보내기 페이지에서 준비하세요.

journal.window.import.visible.text.turn.this.on.if.you.want = 이 가져오기와 앞으로 하는 같은 종류의 가져오기에 적용됩니다. 끄면 업로드한 사본은 읽은 뒤 내 저널에서 삭제되며, 이전 가져오기는 그대로 유지됩니다.

journal.window.import.visible.text.unconfirmed = 확인되지 않음

journal.window.import.visible.text.unknown.import.source = 알 수 없는 가져오기 소스

journal.window.import.visible.text.upload.your.file = 파일 업로드

journal.window.import.visible.text.uploading.your.file.keep.this.page = 파일 업로드 중… 끝날 때까지 이 페이지를 열어 두세요.

journal.window.import.visible.text.validate = 유효성 검사

journal.window.import.visible.text.validating = 유효성 검사 중

journal.window.import.waiting.heading = 검토 대기 중

journal.window.import.waiting.review = 검토

journal.window.import.window.explanation.could.not.preview.this.import = 이 가져오기를 미리 보지 못했습니다

journal.window.import.window.explanation.failed.to.save.import = 가져오기를 저장하지 못했습니다

journal.window.import.window.explanation.failed.to.save.import.settings = 가져오기 설정을 저장하지 못했습니다

journal.window.import.window.explanation.failed.to.start.import = 가져오기를 시작하지 못했습니다

journal.window.import.window.explanation.malformed.import.history.response = 가져오기 기록 응답의 형식이 잘못되었습니다

journal.window.import.window.explanation.stalled.no.updates.in.minutes = 멈춤: 10분 동안 업데이트가 없습니다

journal.window.import.window.explanation.thinking.progress.is.unavailable = 생각 진행 상황을 확인할 수 없음

journal.window.ingest.notice.app.newer = 그 기기의 solstone 앱이 내 저널보다 더 새로운 버전입니다. 내 저널을 업데이트하세요.

journal.window.ingest.notice.app.older = 그 기기의 solstone 앱이 내 저널에서 쓰기에는 너무 오래된 버전입니다. 그 기기의 solstone 앱을 업데이트하세요.

journal.window.ingest.notice.cleared.named = 내 저널이 { $device_name } 기기의 업로드를 다시 받고 있습니다

journal.window.ingest.notice.cleared.unnamed = 내 저널이 내 기기 중 한 대의 업로드를 다시 받고 있습니다

journal.window.ingest.notice.raised.named = 내 저널이 { $device_name } 기기의 업로드를 거부하고 있습니다

journal.window.ingest.notice.raised.unnamed = 내 저널이 내 기기 중 한 대의 업로드를 거부하고 있습니다

journal.window.ingest.notice.tmux.newer = 그 기기의 solstone for tmux가 내 저널보다 더 새로운 버전입니다. 내 저널을 업데이트하세요.

journal.window.ingest.notice.tmux.older = 그 기기의 solstone for tmux가 내 저널에서 쓰기에는 너무 오래된 버전입니다. solstone for tmux를 업데이트하세요.

journal.window.loading.activities = 활동을 불러오는 중…

journal.window.loading.agents = 에이전트를 불러오는 중…

journal.window.loading.backup = 백업을 불러오는 중…

journal.window.loading.day = 날짜를 불러오는 중…

journal.window.loading.entities = 개체를 불러오는 중…

journal.window.loading.facets = 패싯을 불러오는 중…

journal.window.loading.health = 시스템 상태를 불러오는 중…

journal.window.loading.home = 내 하루를 불러오는 중…

journal.window.loading.import = 가져오기를 불러오는 중…

journal.window.loading.map = 지도를 불러오는 중…

journal.window.loading.memories = 기억을 불러오는 중…

journal.window.loading.more = 더 보기를 불러오는 중…

journal.window.loading.network = 기기를 불러오는 중…

journal.window.loading.profile = 프로필을 불러오는 중…

journal.window.loading.records = 항목을 불러오는 중…

journal.window.loading.search = 검색을 불러오는 중…

journal.window.loading.settings = 설정을 불러오는 중…

journal.window.loading.sources = 소스를 불러오는 중…

journal.window.loading.speakers = 화자를 불러오는 중…

journal.window.loading.stats = 통계를 불러오는 중…

journal.window.loading.status = 상태를 불러오는 중…

journal.window.loading.support = 지원을 불러오는 중…

journal.window.loading.thinking = 생각 설정을 불러오는 중…

journal.window.loading.threads = 자주 나온 이름과 장소를 불러오는 중…

journal.window.loading.transcripts = 전사문을 불러오는 중…

journal.window.loading.year = 연도를 불러오는 중…

journal.window.local.access.consent.needed = 로컬 접근을 열면 내 저널이 있는 컴퓨터의 모든 계정과 거기서 실행되는 모든 프로그램이 묻지 않고 내 저널을 열 수 있습니다. 켜려면 확인하세요.

journal.window.local.access.heading = 내 저널 열기

journal.window.local.access.instruction.other = mac의 저널 앱에서 내 저널을 열거나, 터미널에서 { $open_command } 명령을 실행하세요.

journal.window.local.access.instruction.windows = 이 저널이 내 것이라면 저널 앱에서 열거나, 터미널에서 { $open_command } 명령을 실행하세요.

journal.window.local.access.invalid.open = 로컬 접근을 열지 여부를 지정하세요: { $slot1 } 또는 { $slot2 }.

journal.window.local.access.link.expired = 이 링크는 이미 사용되었거나 만료되었습니다.

journal.window.local.access.save.failed = 선택한 내용을 저장하지 못했습니다. 다시 시도하세요.

journal.window.local.access.unavailable = 이 선택에는 내 저널의 비공개 연결이 필요하지만, 지금 내 저널이 있는 컴퓨터에서 그 연결이 실행되고 있지 않습니다. 연결이 실행될 때까지 로컬 접근은 열린 상태로 유지됩니다.

journal.window.not.found.detail = 요청한 URL을 서버에서 찾을 수 없습니다. URL을 직접 입력했다면 철자를 확인하고 다시 시도하세요.

journal.window.not.found.heading = 찾을 수 없음

journal.window.not.found.title = 404 찾을 수 없음

journal.window.notifications.back = 알림

journal.window.notifications.device.mac.update.named.body = { $device_name } 기기에서 solstone 앱을 열어 확인하세요. 아직 다운로드가 필요할 수 있습니다.

journal.window.notifications.device.mac.update.named.title = { $device_name } 기기에서 사용할 수 있는 solstone 업데이트가 있었습니다

journal.window.notifications.device.mac.update.unnamed.body = 그 mac에서 solstone 앱을 열어 확인하세요. 아직 다운로드가 필요할 수 있습니다.

journal.window.notifications.device.mac.update.unnamed.title = 내 mac 중 한 대에서 사용할 수 있는 solstone 업데이트가 있었습니다

journal.window.notifications.device.windows.offline.named.body = { $device_name } 기기에서 내 저널에 연결할 수 없었습니다. 연결할 수 없는 동안 항목은 그 PC에 저장된 상태로 유지됩니다. { $device_name } 기기에서 solstone 앱을 열어 연결을 확인하세요.

journal.window.notifications.device.windows.offline.named.title = { $device_name } 기기가 내 저널에 연결하지 못했습니다

journal.window.notifications.device.windows.offline.resolved.named.body = { $device_name } 기기에서 내 저널에 연결할 수 없었지만, 나중에 다시 연결할 수 있게 되었습니다. 연결을 확인하려면 { $device_name } 기기에서 solstone 앱을 여세요.

journal.window.notifications.device.windows.offline.resolved.unnamed.body = 그 PC에서 내 저널에 연결할 수 없었지만, 나중에 다시 연결할 수 있게 되었습니다. 연결을 확인하려면 거기서 solstone 앱을 여세요.

journal.window.notifications.device.windows.offline.unnamed.body = 그 PC에서 내 저널에 연결할 수 없었습니다. 연결할 수 없는 동안 항목은 그 PC에 저장된 상태로 유지됩니다. 거기서 solstone 앱을 열어 연결을 확인하세요.

journal.window.notifications.device.windows.offline.unnamed.title = 내 windows PC 중 한 대가 내 저널에 연결하지 못했습니다

journal.window.notifications.device.windows.permission.named.body = { $device_name } 기기의 소스 하나에 windows 권한이 필요했습니다. { $device_name } 기기에서 solstone 앱을 열어 소스를 확인하세요.

journal.window.notifications.device.windows.permission.named.title = { $device_name } 기기의 소스 하나에 권한이 필요했습니다

journal.window.notifications.device.windows.permission.resolved.named.body = { $device_name } 기기의 소스 하나에 windows 권한이 필요했지만, 나중에 해결되었습니다. 소스를 확인하려면 { $device_name } 기기에서 solstone 앱을 여세요.

journal.window.notifications.device.windows.permission.resolved.unnamed.body = 그 PC의 소스 하나에 windows 권한이 필요했지만, 나중에 해결되었습니다. 소스를 확인하려면 그 PC에서 solstone 앱을 여세요.

journal.window.notifications.device.windows.permission.unnamed.body = 그 PC의 소스 하나에 windows 권한이 필요했습니다. 그 PC에서 solstone 앱을 열어 소스를 확인하세요.

journal.window.notifications.device.windows.permission.unnamed.title = 내 windows PC 중 한 대의 소스 하나에 권한이 필요했습니다

journal.window.notifications.device.windows.stopped.named.body = { $device_name } 기기의 수신에 문제가 발생했습니다. { $device_name } 기기에서 solstone 앱을 열어 무슨 일이 있었는지 확인하세요.

journal.window.notifications.device.windows.stopped.named.title = { $device_name } 기기의 수신에 문제가 발생했습니다

journal.window.notifications.device.windows.stopped.resolved.named.body = { $device_name } 기기의 수신에 문제가 발생했지만, 나중에 해결되었습니다. 확인하려면 { $device_name } 기기에서 solstone 앱을 여세요.

journal.window.notifications.device.windows.stopped.resolved.unnamed.body = 그 PC의 수신에 문제가 발생했지만, 나중에 해결되었습니다. 확인하려면 그 PC에서 solstone 앱을 여세요.

journal.window.notifications.device.windows.stopped.unnamed.body = 그 PC의 수신에 문제가 발생했습니다. 그 PC에서 solstone 앱을 열어 무슨 일이 있었는지 확인하세요.

journal.window.notifications.device.windows.stopped.unnamed.title = 내 windows PC 중 한 대의 수신에 문제가 발생했습니다

journal.window.notifications.devices.empty = 알림을 켠 기기가 없습니다

journal.window.notifications.devices.failed = 이 기기 목록을 불러오지 못했습니다

journal.window.notifications.door.count = { $count ->
       *[other] 내 저널에 읽지 않은 알림 { $count }개
    }

journal.window.notifications.door.cta = 알림 열기

journal.window.notifications.door.unknown = 최근 알림

journal.window.notifications.door.zero = 모두 확인함

journal.window.notifications.empty = 아직 알림이 없습니다

journal.window.notifications.failed = 이 안내를 열지 못했습니다

journal.window.notifications.filter.all = 전체

journal.window.notifications.filter.unread = { $count ->
       *[other] 읽지 않음({ $count })
    }

journal.window.notifications.group.earlier = 이전

journal.window.notifications.group.today = 오늘

journal.window.notifications.group.yesterday = 어제

journal.window.notifications.kind.security = 보안

journal.window.notifications.loading = 알림을 불러오는 중…

journal.window.notifications.locked = 이 저널은 잠겨 있습니다

journal.window.notifications.mark.all = { $count ->
       *[other] 읽지 않은 알림 { $count }개를 모두 읽음으로 표시
    }

journal.window.notifications.mark.read = 읽음으로 표시

journal.window.notifications.mark.shown = { $count ->
       *[other] 여기 표시된 알림 { $count }개를 읽음으로 표시
    }

journal.window.notifications.mark.unread = 읽지 않음으로 표시

journal.window.notifications.more = 이전 알림 불러오기

journal.window.notifications.notice.unread = 읽지 않음

journal.window.notifications.offline = 지금 내 저널에 연결할 수 없습니다

journal.window.notifications.old = 이 저널은 아직 안내 기록을 보관하지 않습니다

journal.window.notifications.open = 열기

journal.window.notifications.open.agents = 에이전트 열기

journal.window.notifications.open.backup = 백업 열기

journal.window.notifications.open.device = 이 기기 살펴보기

journal.window.notifications.open.network = 네트워크 열기

journal.window.notifications.open.status = 상태 열기

journal.window.notifications.open.storage = 저장 공간 설정 열기

journal.window.notifications.open.thinking = 생각 페이지 열기

journal.window.notifications.page.lede = 내 저널에 저장됩니다. 여기서 알림을 읽으면 내 브라우저에서도 그 알림이 닫힙니다.

journal.window.notifications.page.title = 알림

journal.window.notifications.permission.allow = 알림 허용

journal.window.notifications.permission.allowed = 알림 허용됨

journal.window.notifications.permission.blocked = 알림 차단됨

journal.window.notifications.placeholder.body = 알림을 열지 않고 읽음으로 표시할 수도 있습니다.

journal.window.notifications.placeholder.title = 알림을 선택하세요

journal.window.notifications.read = 읽음

journal.window.notifications.registration = 이 기기들은 알림을 표시할 수 있습니다. 어느 쪽이든 안내는 이 목록에 남습니다.

journal.window.notifications.rejected = 내 저널이 그 변경을 저장하지 않았습니다

journal.window.notifications.remote.sync = 다른 기기에서 업데이트되었습니다.

journal.window.notifications.remove = 제거

journal.window.notifications.remove.confirm.body = 모든 기기의 알림 기록에서 이 알림이 지워집니다.

journal.window.notifications.remove.confirm.cancel = 취소

journal.window.notifications.remove.confirm.ok = 제거

journal.window.notifications.remove.confirm.title = 목록에서 이 알림을 제거하시겠습니까?

journal.window.notifications.remove.note = 이 목록에서만 제거됩니다. 문제가 해결되는 것은 아닙니다.

journal.window.notifications.remove.short = 제거

journal.window.notifications.remove.warning = 목록에서 알림만 제거됩니다. 경고 자체는 해결될 때까지 활성 상태로 유지됩니다.

journal.window.notifications.retry = 다시 시도

journal.window.notifications.settings.browser.default = 이 브라우저에서 저널 탭이 열려 있는 동안 시스템 배너를 표시합니다.

journal.window.notifications.settings.browser.denied = 이 브라우저가 이 주소의 알림을 차단했습니다. 브라우저 설정에서 이 사이트의 알림을 허용한 다음 이 화면을 새로 고치세요.

journal.window.notifications.settings.browser.embedded = 내 저널이 solstone 앱 안에서 열리면 그 앱이 이 기기의 알림을 처리합니다.

journal.window.notifications.settings.browser.granted = 이 브라우저에서 알림이 켜져 있습니다.

journal.window.notifications.settings.browser.test = 테스트 알림 보내기

journal.window.notifications.settings.browser.test.failed = 저널에서 테스트를 확인하지 못했습니다.

journal.window.notifications.settings.browser.test.saved = 알림 기록에 저장되었습니다.

journal.window.notifications.settings.browser.title = 이 브라우저의 알림

journal.window.notifications.settings.browser.turn.on = 브라우저 알림 켜기

journal.window.notifications.settings.browser.unsupported = 이 브라우저는 시스템 알림 배너를 지원하지 않습니다. 그래도 알림 기록에서 모든 내용을 읽을 수 있습니다.

journal.window.notifications.settings.devices.ambiguous = 여기서는 일시 중지할 수 없음

journal.window.notifications.settings.devices.ambiguous.note = 이 알림 등록이 어느 기기의 것인지 여기서 확인할 수 없습니다. 대신 그 기기에서 알림을 변경하세요.

journal.window.notifications.settings.devices.empty = 아직 알림을 등록한 페어링된 기기가 없습니다. 휴대전화나 컴퓨터의 solstone 앱에서 알림을 켜세요.

journal.window.notifications.settings.devices.failed = 페어링된 기기 목록을 불러오지 못했습니다.

journal.window.notifications.settings.devices.lede = 각 기기가 마지막으로 알림을 등록한 시각입니다. 일시 중지하면 페어링은 해제하지 않고 그 기기의 새 알림만 중지합니다.

journal.window.notifications.settings.devices.network = 네트워크 열기

journal.window.notifications.settings.devices.pause = 알림 일시 중지

journal.window.notifications.settings.devices.paused = 알림 일시 중지됨

journal.window.notifications.settings.devices.paused.note = 재개하면 내 저널에서 보내는 알림의 일시 중지만 해제됩니다. 그 기기의 설정에서도 알림이 켜져 있어야 합니다.

journal.window.notifications.settings.devices.registered = 마지막 등록: { $time }

journal.window.notifications.settings.devices.resume = 알림 재개

journal.window.notifications.settings.devices.this = 이 기기

journal.window.notifications.settings.devices.title = 알림을 받는 기기

journal.window.notifications.settings.devices.unpair = 내 저널에서 기기의 페어링을 해제하려면 네트워크를 여세요.

journal.window.notifications.settings.history.body = 알림이 꺼져 있어도 내 저널에 저장된 모든 알림을 읽을 수 있습니다.

journal.window.notifications.settings.history.title = 알림 기록

journal.window.notifications.settled = 여기서 더 할 일이 없습니다.

journal.window.notifications.settled.day = 여기서 더 할 일이 없습니다. { $day }에 해결되었습니다.

journal.window.notifications.stale = 개수가 최신이 아닐 수 있습니다

journal.window.notifications.stale.saved = { $time } 기준 저장된 알림을 표시하고 있습니다. 읽지 않은 알림 개수가 최신이 아닐 수 있습니다.

journal.window.notifications.state.resolved = 해결됨

journal.window.notifications.state.withdrawn = 철회됨

journal.window.notifications.today = 오늘로 이동

journal.window.notifications.today.count = { $count ->
       *[other] 알림 · { $count }개
    }

journal.window.notifications.today.stale = 알림 · 개수가 최신이 아닐 수 있음

journal.window.notifications.today.unknown = 알림

journal.window.notifications.today.zero = 알림

journal.window.notifications.undo.action = 실행 취소

journal.window.notifications.undo.text = { $count ->
       *[other] 알림 { $count }개를 읽음으로 표시했습니다. 새로 도착한 알림은 읽지 않은 상태로 유지됩니다.
    }

journal.window.notifications.unread = 읽지 않음

journal.window.notifications.unread.count = { $count ->
       *[other] { $count }개 읽지 않음
    }

journal.window.notifications.unread.empty = 읽지 않은 알림 없음

journal.window.notifications.week.deleted.body = 그 주간 회고가 삭제되어 이 알림에서 요약이 제거되었습니다.

journal.window.notifications.week.deleted.title = 그 주는 더 이상 내 저널에 없습니다

journal.window.notifications.week.failed.body = 이 알림은 해당 주가 화면에 표시될 때까지 읽지 않은 상태로 유지됩니다.

journal.window.notifications.week.failed.title = 그 주를 불러오지 못했습니다

journal.window.notifications.week.loading = 내 저널에서 그 주를 불러오는 중…

journal.window.notifications.week.open = 해당 주 페이지 열기

journal.window.security.notice.device.body = 그 기기의 solstone 앱에 보안 수정이 적용되지 않았습니다. { $version } 이상으로 업데이트하세요.

journal.window.security.notice.device.named.title = "{ $device_name }" 기기의 solstone 앱에 보안 업데이트가 준비되었습니다

journal.window.security.notice.device.unnamed.title = 내 기기 중 한 대의 solstone 앱에 보안 업데이트가 준비되었습니다

journal.window.security.notice.journal.title = 내 저널에 보안 업데이트가 준비되었습니다

journal.window.security.notice.restart.title = 보안 업데이트를 마치려면 다시 시작하세요

journal.window.notifications.security.original = 원래 알림: { $title }

journal.window.import.detail.merge.choices.hidden = 내보내기 파일의 저널에서 숨긴 장소나 이름은 여기에서도 숨겨집니다.

journal.window.notifications.security.resolved = 보안 업데이트 알림 해결됨

journal.window.notifications.security.resolved.device = "{ $device_name }" 기기의 보안 업데이트 알림 해결됨

journal.window.notifications.security.withdrawn = 보안 업데이트 알림 철회됨

journal.window.notifications.security.withdrawn.device = "{ $device_name }" 기기의 보안 업데이트 알림 철회됨
