journal.cli.backfill.committed = 적용됨

journal.cli.backfill.day.missing = 저널에 { $day } 날짜가 없습니다

journal.cli.backfill.days = chronicle 날짜 목록을 가져오지 못했습니다: { $error }

journal.cli.backfill.flags.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: 오류: 인수 { $flag }: { $previous } 인수와 함께 사용할 수 없습니다

journal.cli.backfill.flags.missing = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: 오류: 인수 { $day_flag }: 인수 1개가 필요합니다

journal.cli.backfill.flags.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $command }: 오류: 인식할 수 없는 인수: { $argument }

journal.cli.backfill.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }헤더만 있는 상태로 멈춘 네이티브{ $line_break }{ $handlers } 출력에 빈 처리 레코드를 채웁니다{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $day_option }{ $gap_6 }{ $date_format } 형식의 날짜. 기본값은 모든 날짜{ $line_break }{ $indent_2 }{ $commit_option }{ $gap_7 }대상 { $jsonl_format } 헤더에 빈 처리 레코드를 넣어 다시 쓰기{ $line_break }{ $indent_2 }{ $dry_run_option }{ $gap_6 }변경 내용을 쓰지 않고 대상 출력 미리 보기{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_2 }자세한 출력 활성화{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_4 }디버그 로깅 활성화

journal.cli.backfill.identity.ambiguous = 이름이 "{ $default_stream }"인 스트림 디렉터리는 레코드 신원으로 표기할 수 없습니다: { $path }

journal.cli.backfill.identity.duplicate = 스트림 { $stream }, 키 { $key }에 해당하는 구간이 여러 개입니다

journal.cli.backfill.identity.encoding = 구간 경로를 { $encoding } 형식으로 표현할 수 없습니다: { $path }

journal.cli.backfill.invalid.day = 날짜는 { $date_format } 형식이어야 합니다

journal.cli.backfill.marker = { $path } 파일에 표시를 남겼지만 { $day } 날짜를 업데이트됨으로 표시하지 못했습니다: { $error }

journal.cli.backfill.preview = 시험 실행(변경하지 않음)

journal.cli.backfill.segment.directory = 구간 디렉터리 { $path } 목록을 가져오지 못했습니다: { $error }

journal.cli.backfill.segments = { $day } 날짜의 구간 목록을 가져오지 못했습니다: { $error }

journal.cli.backfill.stamp.changed = { $path } 파일에 표시를 남기지 못했습니다: 분류한 뒤에 파일이 변경되었습니다

journal.cli.backfill.stamp.read = { $path } 파일에 표시를 남기지 못했습니다: 파일을 다시 읽지 못했습니다: { $error }

journal.cli.backfill.stamp.write = { $path } 파일에 표시를 남기지 못했습니다: 쓰기 실패: { $error }

journal.cli.backfill.stream.directory = 스트림 디렉터리 { $path } 목록을 가져오지 못했습니다: 디렉터리가 아닙니다

journal.cli.backfill.stream.encoding = 구간 스트림을 { $encoding } 형식으로 표현할 수 없습니다: { $path }

journal.cli.maintenance.backup.erase = 백업에서 영구 삭제: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending }

journal.cli.maintenance.backup.erase.error.detail = 백업에서 영구 삭제: 오류 { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.erase.reason = 백업에서 영구 삭제: { $state } { $removed_field }{ $removed } { $shared_field }{ $shared } { $staying_field }{ $staying } { $unreached_field }{ $unreached } { $pending_field }{ $pending } { $reason_field }{ $reason }

journal.cli.maintenance.backup.error = 백업: 오류 { $reason_field }{ $reason }

journal.cli.maintenance.backup.error.detail = 백업: 오류 { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.ok = 백업: 성공 { $field }{ $snapshot }

journal.cli.maintenance.backup.paused = 백업: 건너뜀. 백업이 일시 중지되어 있어 아무것도 실행하지 않았습니다. 다시 시작하려면 `{ $resume }` 명령을 실행하세요.

journal.cli.maintenance.backup.prune.error = 백업 정리: 오류 { $reason_field }{ $reason }

journal.cli.maintenance.backup.prune.error.detail = 백업 정리: 오류 { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.prune.ok = 백업 정리: 성공

journal.cli.maintenance.backup.prune.paused = 백업 정리: 건너뜀. 백업이 일시 중지되어 있어 아무것도 실행하지 않았습니다. 다시 시작하려면 `{ $resume }` 명령을 실행하세요.

journal.cli.maintenance.backup.prune.skipped = 백업 정리: 건너뜀

journal.cli.maintenance.backup.prune.skipped.reason = 백업 정리: 건너뜀 { $reason_field }{ $reason }

journal.cli.maintenance.backup.skipped = 백업: 건너뜀

journal.cli.maintenance.backup.taken.over = 백업: 내 저널의 다른 사본이 암호화 백업을 넘겨받았으므로 여기에서는 꺼져 있습니다. 백업을 다시 설정하기 전에 도움을 받으세요: { $support_link }

journal.cli.maintenance.backup.unavailable = 백업 유지 관리 서비스를 사용할 수 없습니다.

journal.cli.maintenance.backup.usage.offload = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: 오류: 인식할 수 없는 인수: { $args }

journal.cli.maintenance.backup.usage.routine = usage: { $command } { $id }{ $options }{ $line_break }{ $command } { $id }: 오류: 인식할 수 없는 인수: { $args }

journal.cli.maintenance.backup.verify.error = 백업 확인: 오류 { $reason_field }{ $reason }

journal.cli.maintenance.backup.verify.error.detail = 백업 확인: 오류 { $reason_field }{ $reason } { $detail_field }{ $detail }

journal.cli.maintenance.backup.verify.ok = 백업 확인: 성공 { $field }{ $subset }

journal.cli.maintenance.backup.verify.paused = 백업 확인: 건너뜀. 백업이 일시 중지되어 있어 아무것도 실행하지 않았습니다. 다시 시작하려면 `{ $resume }` 명령을 실행하세요.

journal.cli.maintenance.backup.verify.skipped = 백업 확인: 건너뜀

journal.cli.maintenance.description.backup.erase = 영구 삭제한 항목을 백업에서도 제거합니다(그렇게 선택한 경우).

journal.cli.maintenance.description.backup.offload = 백업한 뒤, 확인을 마친 원본 미디어의 공간을 비웁니다.

journal.cli.maintenance.description.backup.prune = 암호화 백업 보존 정책을 적용합니다.

journal.cli.maintenance.description.backup.run = 암호화 백업을 실행합니다.

journal.cli.maintenance.description.backup.verify = 암호화 백업을 다시 읽어 확인합니다.

journal.cli.maintenance.description.faces.backfill = 지난 회의를 포함하여 회의에서 찾은 프로필 사진 추천을 새로 고칩니다.

journal.cli.maintenance.description.health.mark.raw = 제거할 준비가 된 원본 미디어의 목록을 만듭니다.

journal.cli.maintenance.description.health.prune.logs = 오래된 운영 로그를 정리합니다.

journal.cli.maintenance.description.retention.owner.voice.originals = "다른 사람 목소리 제외" 설정을 켠 상태로 처리한 최근 녹음 파일의 원본 오디오 삭제를 마칩니다.

journal.cli.maintenance.description.speakers.backfill.labels = 아직 화자 이름표가 없는 오디오에서 모델을 사용하지 않고 화자에 이름을 붙입니다.

journal.cli.maintenance.description.speakers.backfill.pool = 이미 전사한 오디오로 목소리 목록의 밀린 작업을 처리한 다음 내 목소리를 찾습니다.

journal.cli.maintenance.description.speakers.candidate.pair.suggestions = 제안 화면에 표시할, 같은 사람일 수 있는 목소리 쌍을 찾습니다.

journal.cli.maintenance.description.speakers.consolidate.pool = 같은 사람처럼 들리는 이름 없는 목소리를 합칩니다.

journal.cli.maintenance.description.speakers.discover.voices = 반복해서 나오는 목소리 찾기 캐시를 새로 고칩니다.

journal.cli.maintenance.description.speakers.name.variants = 제안에 표시할 화자 이름 변형을 찾습니다.

journal.cli.maintenance.description.trash.erase = 중지되어 끝나지 않은 휴지통 작업을 마치고, 정해진 일수가 지난 항목을 영구 삭제합니다.

journal.cli.maintenance.face.generation = 지난 사진의 얼굴 처리 세대가 통과되지 않았습니다

journal.cli.maintenance.face.log.cache = 지난 사진의 얼굴 처리 스캔 캐시를 저장하지 못했습니다: { $detail }

journal.cli.maintenance.face.log.deferred = 얼굴 참여 정보 복구를 나중으로 미뤘습니다: { $detail }

journal.cli.maintenance.face.log.failed = 지난 사진의 얼굴 처리 실패: { $detail }

journal.cli.maintenance.face.priority = 지난 사진의 얼굴 처리 우선순위를 사용할 수 없습니다: { $error }

journal.cli.maintenance.face.reconciliation = 얼굴 대조: { $error }

journal.cli.maintenance.health.config.days = { $field } 필드는 양의 정수여야 합니다

journal.cli.maintenance.health.config.enabled = { $field } 필드는 불린이어야 합니다

journal.cli.maintenance.health.keep = { $routine }: 내 보존 설정에 따라 모든 원본 미디어를 유지합니다.

journal.cli.maintenance.health.mark.entry = { $indent }{ $id }: { $reason }

journal.cli.maintenance.health.mark.refused = { $routine }: 일부 항목을 목록에 올리지 못했습니다:

journal.cli.maintenance.health.mark.summary = { $routine }: 새 항목: { $new }개.{ $line_break }  현재 합계: { $total }개.

journal.cli.maintenance.health.mark.unavailable = { $routine }: 목록을 만들지 못했습니다: { $error }

journal.cli.maintenance.health.prune.args.integer = usage: { $command } { $syntax }{ $line_break }{ $command }: 오류: 인수 { $flag }: 잘못된 정수 값: '{ $value }'

journal.cli.maintenance.health.prune.args.missing = usage: { $command } { $syntax }{ $line_break }{ $command }: 오류: 인수 { $flag }: 인수 1개가 필요합니다

journal.cli.maintenance.health.prune.args.positive = { $routine }: { $flag } 값은 양의 정수여야 합니다

journal.cli.maintenance.health.prune.args.unexpected = usage: { $command } { $syntax }{ $line_break }{ $command }: 오류: 인식할 수 없는 인수: { $value }

journal.cli.maintenance.health.prune.class = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $indent }{ $class }: 파일 { $files }개, 캐시 디렉터리 { $dirs }개, { $bytes }
    }
}

journal.cli.maintenance.health.prune.disabled = { $routine }: 비활성화됨

journal.cli.maintenance.health.prune.halted = { $routine }: { $message }

journal.cli.maintenance.health.prune.missing = 저널 디렉터리를 사용할 수 없습니다

journal.cli.maintenance.health.prune.preview = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: 정리 대상: 운영 로그 파일 { $files }개, 캐시 디렉터리 { $dirs }개, { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.queue = 로그를 제거했지만 검색 업데이트를 대기열에 넣지 못했습니다: { $error }

journal.cli.maintenance.health.prune.refused = { $routine }: 일부 로그를 정리하지 못했습니다: { $summary }

journal.cli.maintenance.health.prune.refused.unnamed = { $routine }: 일부 로그를 정리하지 못했습니다: 보존 도구가 항목 이름을 밝히지 않고 거부했습니다.

journal.cli.maintenance.health.prune.result = { $files_quantity ->
   *[other] { $dirs_quantity ->
       *[other] { $routine }: 정리함: 운영 로그 파일 { $files }개, 캐시 디렉터리 { $dirs }개, { $bytes } { $cutoff_field }{ $cutoff }
    }
}

journal.cli.maintenance.health.prune.unavailable = { $routine }: 로그를 정리하지 못했습니다: { $error }

journal.cli.maintenance.health.prune.undateable = { $indent }오류: 항목의 보존 날짜를 확인하지 못했습니다: 항목의 보존 날짜를 확인하지 못했습니다

journal.cli.maintenance.health.prune.unreadable = { $indent }오류: { $detail }: { $detail }

journal.cli.maintenance.health.unavailable = 저널의 유지 관리 서비스를 사용할 수 없습니다.

journal.cli.maintenance.health.usage = usage: { $command } { $id } { $syntax }{ $line_break }{ $command } { $id }: 오류: 인식할 수 없는 인수: { $args }

journal.cli.maintenance.help.list = usage: { $syntax }

journal.cli.maintenance.help.root = usage: { $syntax }

journal.cli.maintenance.help.run = usage: { $syntax }

journal.cli.maintenance.help.sync = usage: { $syntax }

journal.cli.maintenance.list.empty = 유지 관리 작업이 없습니다.

journal.cli.maintenance.list.heading.description = 설명

journal.cli.maintenance.list.heading.every = 주기

journal.cli.maintenance.list.heading.id = ID

journal.cli.maintenance.list.heading.runtime = 최대 실행 시간

journal.cli.maintenance.list.heading.status = 상태

journal.cli.maintenance.list.status.divergent = 다름

journal.cli.maintenance.list.status.missing = 누락됨

journal.cli.maintenance.list.status.nothere = 해당 없음

journal.cli.maintenance.list.status.synced = 동기화됨

journal.cli.maintenance.missing.root = usage: { $syntax }{ $line_break }{ $command }: 오류: 다음 인수가 필요합니다: { $argument }

journal.cli.maintenance.missing.run = usage: { $syntax }{ $line_break }{ $command }: 오류: 다음 인수가 필요합니다: { $argument }

journal.cli.maintenance.retention.import.owed = 가져온 오디오 정리를 마치지 못했습니다: { $error }

journal.cli.maintenance.retention.owed = 소유자 목소리 원본 정리를 마치지 못했습니다: { $error }

journal.cli.maintenance.retention.summary = { $routine }: 삭제 { $deleted }개, 기록을 남기지 못한 삭제 { $deleted_unrecorded }개, 이미 없음 { $gone }개, 아직 삭제해야 함 { $owed }개, 계속 유지 { $refused }개, 입증할 수 없음 { $not_provable }개, 삭제할 것 없음 { $not_owed }개, 사용 중이라 건너뜀 { $skipped }개, 이벤트를 읽을 수 없음 { $unknown }개

journal.cli.maintenance.retention.usage = usage: { $id } 작업은 인수를 받지 않습니다.

journal.cli.maintenance.routine.unimplemented = { $count_quantity ->
   *[other] 유지 관리 작업 { $id }: 아직 구현되지 않았습니다(전달된 인수 { $count }개).
}

journal.cli.maintenance.routine.unknown = 알 수 없는 유지 관리 작업: { $id }. 사용할 수 있는 작업을 보려면 `{ $command }` 명령을 실행하세요.

journal.cli.maintenance.schedule.error = { $path } 읽기/업데이트 오류: { $error } (원인: { $error })

journal.cli.maintenance.schedule.io = 예약 I/O 실패: { $detail }

journal.cli.maintenance.schedule.malformed = { $path } 파일의 예약 구성 형식이 잘못되었습니다

journal.cli.maintenance.schedule.metadata = 알 수 없는 예약 메타데이터 키: { $keys }

journal.cli.maintenance.schedule.shape = { $path }: 예약 구성은 JSON 객체여야 합니다

journal.cli.maintenance.schedule.state.shape = { $path } 파일의 예약 상태는 JSON 객체여야 합니다

journal.cli.maintenance.speakers.discovery.helper = 화자 찾기 도우미가 { $stage } 단계에서 실패했습니다: { $reason }

journal.cli.maintenance.speakers.discovery.input = 화자 찾기 실패: { $detail }

journal.cli.maintenance.speakers.error.owner.voice.look.failed = 소유자 목소리 찾기 실패: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.consolidation.failed = 화자 후보 합치기 실패: { $error }

journal.cli.maintenance.speakers.error.speaker.candidate.pair.refresh.failed = 화자 후보 쌍 새로 고침 실패: { $error }

journal.cli.maintenance.speakers.error.speaker.label.backfill.failed = 화자 이름표 밀린 작업 처리 실패: { $error }

journal.cli.maintenance.speakers.error.speaker.name.variant.refresh.failed = 화자 이름 변형 새로 고침 실패: { $error }

journal.cli.maintenance.speakers.not.admitted = 유지 관리를 시작할 때 화자 찾기 세대가 통과되지 않았습니다

journal.cli.maintenance.speakers.usage.backfill.labels = usage: { $command }

journal.cli.maintenance.speakers.usage.backfill.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.candidate.pair.suggestions = usage: { $command }

journal.cli.maintenance.speakers.usage.consolidate.pool = usage: { $command }

journal.cli.maintenance.speakers.usage.discover.voices = usage: { $command }

journal.cli.maintenance.speakers.usage.name.variants = usage: { $command }

journal.cli.maintenance.sync.added = 추가됨: { $count }개: { $ids }

journal.cli.maintenance.sync.added.empty = 추가됨: 0개

journal.cli.maintenance.sync.disabled = 비활성화됨: { $count }개: { $ids }

journal.cli.maintenance.sync.disabled.empty = 비활성화됨: 0개

journal.cli.maintenance.sync.divergent = 다름: { $count }개: { $ids }

journal.cli.maintenance.sync.divergent.empty = 다름: 0개

journal.cli.maintenance.sync.removed = 제거됨: { $count }개: { $ids }

journal.cli.maintenance.sync.removed.empty = 제거됨: 0개

journal.cli.maintenance.sync.synced = 동기화됨: { $count }개: { $ids }

journal.cli.maintenance.sync.synced.empty = 동기화됨: 0개

journal.cli.maintenance.sync.warning.disabled = 경고: { $id } 예약이 비활성화되어 있습니다. 비활성화된 상태로 유지했습니다

journal.cli.maintenance.sync.warning.divergent = 경고: { $id } 예약이 원래 정의와 다릅니다. 변경하지 않고 유지했습니다

journal.cli.maintenance.trash.erased = 휴지통: 영구 삭제 { $erased }개, 마무리 { $finished }개, 대기 { $waiting }개, 실패 { $failed }개

journal.cli.maintenance.trash.error = 휴지통: { $failure }

journal.cli.maintenance.trash.usage = usage: { $id } 작업은 인수를 받지 않습니다.

journal.cli.maintenance.usage.face = usage: { $syntax }{ $line_break }{ $command }: 오류: 인식할 수 없는 인수: 예상하지 못한 얼굴 대조 인수

journal.cli.maintenance.usage.unknown = usage: { $syntax }{ $line_break }{ $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.reprocess.empty.range = { $day }부터 { $through }까지 데이터가 있는 날짜가 없습니다

journal.cli.reprocess.facet.classification = { $path }: 패싯 분류가 잘못되었습니다

journal.cli.reprocess.facet.utf8 = { $encoding } 형식이 아닌 패싯

journal.cli.reprocess.help = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $line_break }지난 저널 날짜의 재처리 요청을 제출합니다{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $day_column }{ $date_format } 형식의 지난 날짜{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_9 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $through_option }{ $gap_2 }{ $date_format } 형식의 범위 마지막 날짜(그 날짜 포함){ $line_break }{ $syntax_continuation_13 }{ $line_break }{ $indent_2 }{ $unit_option }{ $gap_8 }실패한 일일 처리 단계 하나의 재시도 요청{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_6 }해당 작업의 패싯. 작업에 패싯이 있으면 필수{ $line_break }{ $indent_2 }{ $from_scratch_option }{ $gap_5 }일일 작업 전체를 강제로 다시 실행하고 표시는 유지{ $line_break }                     (날짜를 업데이트됨으로 지정하지 않음){ $line_break }{ $indent_2 }{ $mark_updated_option }{ $gap_5 }날짜에 새 원본 데이터가 있다고 지정해 일일 처리가{ $line_break }                     다시 대기열에 넣게 한 다음, 대기열 처리를 요청{ $line_break }{ $indent_2 }{ $owed_option }{ $gap_13 }날짜나 범위에서 만들어야 할 일일 출력과 이유를 나열.{ $line_break }                     아무것도 제출하지 않음{ $line_break }{ $indent_2 }{ $json_option }{ $gap_13 }{ $owed_flag } 옵션과 함께 쓰면 날짜마다 상태와 개수를 보고:{ $line_break }                     표시, 처리 범위, 있는 일일 출력의 개수,{ $line_break }                     만들어야 할 일일 출력의 원인별 개수{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_6 }자세한 출력 활성화{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_8 }디버그 로깅 활성화

journal.cli.reprocess.input.day = 잘못된 날짜: { $day }

journal.cli.reprocess.intent.busy = 요청한 날짜를 다른 실행기가 사용 중입니다

journal.cli.reprocess.intent.invalid.day = 잘못된 작업 날짜

journal.cli.reprocess.intent.uncertain = 처리 요청이 반영되었는지 확실하지 않습니다: { $outcome }

journal.cli.reprocess.intent.unrecognized = 인식할 수 없는 처리 요청

journal.cli.reprocess.native.arguments = 네이티브 { $binary } { $verb } 실패: 인수가 유효한 { $encoding } 형식이 아닙니다

journal.cli.reprocess.no.data = { $day } 날짜의 데이터가 없습니다

journal.cli.reprocess.no.engine = 아직 선택한 모델이 없습니다. 생각 화면에서 하나를 선택한 다음 다시 시도하세요

journal.cli.reprocess.owed.internal = { $flag } 플래그는 보고만 합니다. { $function } 함수를 사용하세요

journal.cli.reprocess.owed.only = { $owed_flag } 플래그는 보고만 합니다. 아무것도 제출하지 않았습니다

journal.cli.reprocess.owed.summary = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] 만들어야 할 출력 { $owed }개(지난 날짜 { $days }개). 읽을 수 없는 날짜 { $unreadable }개
        }
    }
}

journal.cli.reprocess.owed.summary.causes = { $owed_quantity ->
   *[other] { $days_quantity ->
       *[other] { $unreadable_quantity ->
           *[other] 만들어야 할 출력 { $owed }개(지난 날짜 { $days }개): { $summary }. 읽을 수 없는 날짜 { $unreadable }개
        }
    }
}

journal.cli.reprocess.past.only = 지난 날짜만 다시 처리할 수 있습니다(오늘이나 이후 날짜는 다시 처리할 수 없음)

journal.cli.reprocess.path.utf8 = { $encoding } 형식이 아닌 원본 경로

journal.cli.reprocess.range.plan = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] 처음부터 다시 처리 계획:{ $break }데이터가 있는 날짜 { $days }개(구간 { $segments }개)를 대기열에 넣습니다. 진행 상황은 { $top } 또는 { $health } 명령으로 볼 수 있습니다. 슈퍼바이저가 다시 시작되어도 요청은 유지됩니다. 처음부터 처리를 마칠 수 없는 날짜는 일반 재처리로 마칩니다.{ $break }처리하는 데 몇 시간이 걸릴 수 있으며, 작업과 작업 사이에는 오늘 작업을 먼저 처리합니다.{ $break }계속하려면 { $yes } 플래그를 붙여 다시 실행하세요
    }
}

journal.cli.reprocess.range.saved = { $days_quantity ->
   *[other] { $segments_quantity ->
       *[other] 날짜 { $days }개(구간 { $segments }개)를 처음부터 다시 처리하는 요청을 저장했습니다{ $break }진행 상황은 상태에서 볼 수 있으며, 오늘 작업을 먼저 처리합니다
    }
}

journal.cli.reprocess.record.invalid = 일일 작업 레코드의 형식이 잘못됨: 잘못된 일일 작업 신원

journal.cli.reprocess.record.io = I/O 오류: { $cause }

journal.cli.reprocess.record.mismatch = 일일 작업 레코드의 형식이 잘못됨: { $path } 경로의 레코드 신원 불일치: 예상 { $expected }, 실제 { $found }

journal.cli.reprocess.retry.accepted = 이 일일 출력은 이미 수락되었습니다

journal.cli.reprocess.retry.disabled = 일일 처리 모듈이 더 이상 활성화되어 있지 않습니다

journal.cli.reprocess.retry.invalid.day = 잘못된 재시도 날짜

journal.cli.reprocess.retry.invalid.unit = 잘못된 재시도 작업

journal.cli.reprocess.retry.missing = 일일 작업이 없습니다

journal.cli.reprocess.retry.missing.evidence = 보류 근거가 없습니다

journal.cli.reprocess.retry.no.longer.held = 작업이 더 이상 보류 상태가 아닙니다

journal.cli.reprocess.retry.not.daily = 일일 작업이 아닙니다

journal.cli.reprocess.retry.state = 현재 상태를 해결하지 않으면 이 일일 작업을 재시도할 수 없습니다

journal.cli.reprocess.schedule.lookback = 일일 예약 이전 조회 범위가 { $range } 밖입니다

journal.cli.reprocess.schema.missing = 스키마 프롬프트 경로가 없습니다

journal.cli.reprocess.schema.name = 스키마는 파일 이름이어야 합니다

journal.cli.reprocess.shape.invalid = { $path } 경로의 구조가 잘못되었습니다

journal.cli.reprocess.shape.object = 구조 사이드카가 객체가 아닙니다

journal.cli.reprocess.shape.written = 써넣은 원본 구조가 잘못되었습니다: { $path }

journal.cli.reprocess.source.json.object = { $path } 파일이 { $encoding } 객체가 아닙니다

journal.cli.reprocess.source.line.error = { $path } { $line }번째 줄: { $error }

journal.cli.reprocess.source.line.object = { $path } 파일의 { $line }번째 줄이 객체가 아닙니다

journal.cli.reprocess.source.symlink = 일일 원본이 심볼릭 링크입니다: { $path }

journal.cli.reprocess.source.utf8 = { $encoding } 형식이 아닌 일일 원본 경로

journal.cli.reprocess.submitted.from.scratch = 재처리(처음부터) 요청을 제출했습니다: { $day }

journal.cli.reprocess.submitted.mark.updated = 재처리(업데이트됨으로 지정) 요청을 제출했습니다: { $day }

journal.cli.reprocess.submitted.process.now = 재처리(지금 처리) 요청을 제출했습니다: { $day }

journal.cli.reprocess.talent.overrides = { $path } 파일에서 처리 모듈 재정의를 읽지 못했습니다

journal.cli.reprocess.template.utf8 = { $encoding } 형식이 아닌 템플릿 이름

journal.cli.reprocess.through.order = { $through_flag } 날짜는 시작 날짜와 같거나 그 이후여야 합니다

journal.cli.reprocess.through.required = { $through_flag } 플래그에는 { $from_scratch_flag } 플래그가 필요합니다

journal.cli.reprocess.unit.failed = 작업 재처리 실패: { $error }

journal.cli.reprocess.unit.saved = 재시도 요청을 저장했습니다: { $unit }, { $day }

journal.cli.reprocess.unreadable = { $day }  (읽을 수 없음: { $error })

journal.cli.reprocess.usage.conflict = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: 오류: 인수 { $option }: { $previous } 인수와 함께 사용할 수 없습니다

journal.cli.reprocess.usage.missing.day = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: 오류: 다음 인수가 필요합니다: { $positional }

journal.cli.reprocess.usage.missing.value = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: 오류: 인수 { $option }: 인수 1개가 필요합니다

journal.cli.reprocess.usage.requires = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: 오류: 인수 { $option }: { $required } 인수가 필요합니다

journal.cli.reprocess.usage.unknown = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $day_line }{ $line_break }{ $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.reprocess.waiting = 요청을 저장했습니다. 처리하려면 { $start_command } 명령으로 백그라운드 서비스를 시작하세요

journal.cli.schedule.cell.disabled = 비활성화됨

journal.cli.schedule.cell.invalid = 잘못됨

journal.cli.schedule.cell.midnight = 자정

journal.cli.schedule.cell.never = 실행한 적 없음

journal.cli.schedule.cell.now = 지금

journal.cli.schedule.config = 구성: { $path }

journal.cli.schedule.empty = 설정된 예약이 없습니다.{ $line_break }{ $line_break }예약을 추가할 위치: { $path }

journal.cli.schedule.error.cmd.invalid = '{ $name }' 예약의 cmd 값이 잘못되었습니다

journal.cli.schedule.error.config.malformed = { $path } 파일의 예약 구성 형식이 잘못되었습니다

journal.cli.schedule.error.config.not.object = { $path } 파일의 예약 구성은 JSON 객체여야 합니다

journal.cli.schedule.error.config.unreadable = { $path } 파일의 예약 구성을 읽을 수 없습니다

journal.cli.schedule.error.entry.invalid = '{ $name }' 예약은 유효한 항목이 아닙니다

journal.cli.schedule.error.state.malformed = { $path } 파일의 스케줄러 상태 형식이 잘못되었습니다

journal.cli.schedule.error.state.not.object = { $path } 파일의 스케줄러 상태는 JSON 객체여야 합니다

journal.cli.schedule.error.state.unreadable = { $path } 파일의 스케줄러 상태를 읽을 수 없습니다

journal.cli.schedule.header.cmd = 명령

journal.cli.schedule.header.every = 주기

journal.cli.schedule.header.last.run = 최근 실행

journal.cli.schedule.header.name = 이름

journal.cli.schedule.header.next.due = 다음 예정

journal.cli.schedule.tag.disabled = [비활성화됨]

journal.cli.schedule.weekly.friday = 금요일 { $time }

journal.cli.schedule.weekly.monday = 월요일 { $time }

journal.cli.schedule.weekly.saturday = 토요일 { $time }

journal.cli.schedule.weekly.sunday = 일요일 { $time }

journal.cli.schedule.weekly.thursday = 목요일 { $time }

journal.cli.schedule.weekly.tuesday = 화요일 { $time }

journal.cli.schedule.weekly.wednesday = 수요일 { $time }
