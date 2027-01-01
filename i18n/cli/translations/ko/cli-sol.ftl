journal.cli.backup.config.canonical.recovery.characters = 표준 형식 복구 키에 { $Crockford } 형식에 맞지 않는 문자가 있습니다

journal.cli.backup.config.canonical.recovery.length = 표준 형식 복구 키는 정확히 64자여야 합니다

journal.cli.backup.config.entropy = 백업 키를 생성하지 못했습니다.

journal.cli.backup.config.hosted.delete = 저장된 암호화 백업 설정 정보를 삭제하지 못했습니다.

journal.cli.backup.config.hosted.read = 저장된 암호화 백업 설정 정보를 읽지 못했습니다.

journal.cli.backup.config.hosted.write = 암호화 백업 설정 정보를 저장하지 못했습니다.

journal.cli.backup.config.invalid.destination.shape = 백업 위치는 { $JSON } 객체여야 합니다

journal.cli.backup.config.invalid.mode = 백업 모드는 { $byo } 또는 { $operated } 중 하나여야 합니다

journal.cli.backup.config.invalid.offload.bytes = 미디어 공간 비우기의 바이트 값은 양의 정수 또는 null이어야 합니다

journal.cli.backup.config.invalid.offload.enabled = 미디어 공간 비우기의 켜짐 값은 불린이어야 합니다

journal.cli.backup.config.invalid.offload.shape = 미디어 공간 비우기 구성에는 { $enabled }, { $budget_bytes }, { $floor_bytes } 필드가 모두 있어야 합니다

journal.cli.backup.config.invalid.offload.status = 미디어 공간 비우기 상태는 { $ok_value }, { $skipped_value }, { $stalled_value }, { $error_value } 중 하나여야 합니다

journal.cli.backup.config.invalid.restore.counters = 백업 복원 개수 값은 음이 아닌 정수여야 합니다

journal.cli.backup.config.invalid.restore.scope = 백업 복원 범위는 { $day_value }, { $all_value }, { $journal_value } 중 하나여야 합니다

journal.cli.backup.config.invalid.restore.status = 백업 복원 상태는 { $ok_value }, { $no_op_value }, { $refused_value }, { $degraded_value }, { $error_value } 중 하나여야 합니다

journal.cli.backup.config.invalid.retention.shape = 백업 보존 구성에는 { $hourly }, { $daily }, { $weekly }, { $monthly } 필드가 모두 있어야 합니다

journal.cli.backup.config.invalid.retention.value = 백업 보존 값은 음이 아닌 정수여야 합니다

journal.cli.backup.config.invalid.verification.status = 백업 검증 상태는 { $ok_value }, { $skipped_value }, { $error_value } 중 하나여야 합니다

journal.cli.backup.config.lock.timeout = { $seconds }초 안에 { $path } 잠금을 얻지 못했습니다

journal.cli.backup.config.missing.credential = 백업 자격 증명이 없습니다: { $key }

journal.cli.backup.config.recovery.parse = 정리한 뒤의 복구 키는 정확히 { $Crockford } 문자 64자여야 합니다

journal.cli.backup.config.stored.keys = 백업 키가 있을 때는 문자열이어야 합니다

journal.cli.backup.config.teardown.recovery.corrupt = 백업을 끄고 삭제한 기록이 손상되었거나 잘못되었습니다.

journal.cli.backup.config.teardown.recovery.delete = 백업을 끄고 삭제한 기록을 삭제하지 못했습니다.

journal.cli.backup.config.teardown.recovery.read = 백업을 끄고 삭제한 기록을 읽지 못했습니다.

journal.cli.backup.config.teardown.recovery.write = 백업을 끄고 삭제한 기록을 저장하지 못했습니다.

journal.cli.backup.config.unsupported.backend = 지원하지 않는 백업 저장소 유형

journal.cli.backup.destination.backend.prefix = 저장소 주소는 { $backend }: 접두어로 시작해야 합니다(예: { $example }).

journal.cli.backup.destination.hosted = { $company }가 백업 저장소를 운영하므로 여기에서 변경할 백업 위치가 없습니다. 서비스 포털에서 관리하세요.

journal.cli.backup.destination.refused.access = 저장소에서 접근을 거부했습니다. 버킷 이름을 확인하고, 이 자격 증명으로 그 버킷에서 읽기, 쓰기, 삭제를 할 수 있는지 확인하세요. 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.refused.auth.failed = 백업 위치에서 자격 증명을 거부했습니다. 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.refused.backup.key.refused = 저장소에서 이 자격 증명을 수락했지만, 내 저널의 자체 키로 그곳의 백업을 열지 못해 아무것도 저장하지 않았습니다. 이 문제는 도움을 받으세요.

journal.cli.backup.destination.refused.bucket.not.found = 이 자격 증명으로는 그 이름의 버킷을 열 수 없습니다. 저장소 주소의 버킷 이름을 확인하세요. 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.refused.locked = 그 위치의 백업이 사용 중입니다. 잠시 후에 다시 시도하세요. 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.refused.other = 백업 위치를 열지 못했습니다. 저장소 주소와 자격 증명을 확인한 다음 다시 시도하세요. 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.refused.repo.missing = 이 자격 증명으로는 그 위치에서 백업을 찾지 못했습니다. 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.refused.repository.key.refused = 그 위치에 복구 키로 열 수 없는 백업이 이미 있습니다. 다른 백업 위치를 선택하세요. 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.refused.setup.cut.short = 그 위치에서 이전 설정이 도중에 끊겨 마칠 수 없습니다. 버킷의 빈 폴더를 사용하세요. 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.refused.timeout = 백업 위치가 제시간에 응답하지 않았습니다. 저장소 주소와 자격 증명을 확인한 다음 다시 시도하세요. 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.setup.failed = 그 위치에 백업을 설정하지 못했습니다({ $reason }). 아무것도 저장하지 않았습니다.

journal.cli.backup.destination.switch.confirm = 전환하려면 { $confirm_new_repository_flag } 옵션을 붙여 다시 실행하세요.

journal.cli.backup.destination.switch.lead = 다른 저장소입니다. 기존 백업은 변경되지 않고 지금 위치에 그대로 남으며, 내 저널은 그곳에 백업하거나 그곳에서 복원하지 않습니다.

journal.cli.backup.enable.complete = 백업을 켰습니다.

journal.cli.backup.enable.complete.key = 백업을 켰습니다. 복구 키:{ $line_break }{ $key_grid }

journal.cli.backup.enable.confirm.key = 복구 키(적어 두세요. 복원할 수 있는 유일한 방법입니다):{ $line_break }{ $key_grid }{ $line_break }이 키를 파이프로 다시 입력해 확인하세요: { $command_enable }

journal.cli.backup.enable.destination.required = 먼저 백업 위치를 설정하세요: { $command_destination_set }

journal.cli.backup.enable.key.mismatch = 복구 키가 일치하지 않습니다.

journal.cli.backup.enable.refused.access = 저장소에서 접근을 거부했습니다. 버킷 이름을 확인하고, 이 자격 증명으로 그 버킷에서 읽기, 쓰기, 삭제를 할 수 있는지 확인하세요. 아무것도 켜지 않았습니다.

journal.cli.backup.enable.refused.auth.failed = 백업 위치에서 자격 증명을 거부했습니다. 아무것도 켜지 않았습니다.

journal.cli.backup.enable.refused.bucket.not.found = 이 자격 증명으로는 그 이름의 버킷을 열 수 없습니다. 저장소 주소의 버킷 이름을 확인하세요. 아무것도 켜지 않았습니다.

journal.cli.backup.enable.refused.locked = 그 위치의 백업이 사용 중입니다. 잠시 후에 다시 시도하세요. 아무것도 켜지 않았습니다.

journal.cli.backup.enable.refused.other = 백업 위치를 열지 못했습니다. 저장소 주소와 자격 증명을 확인한 다음 다시 시도하세요. 아무것도 켜지 않았습니다.

journal.cli.backup.enable.refused.repository.key.refused = 그 위치에 복구 키로 열 수 없는 백업이 이미 있습니다. 다른 백업 위치를 선택하세요. 아무것도 켜지 않았습니다.

journal.cli.backup.enable.refused.setup.cut.short = 그 위치에서 이전 설정이 도중에 끊겨 마칠 수 없습니다. 버킷의 빈 폴더를 사용하세요. 아무것도 켜지 않았습니다.

journal.cli.backup.enable.refused.timeout = 백업 위치가 제시간에 응답하지 않았습니다. 저장소 주소와 자격 증명을 확인한 다음 다시 시도하세요. 아무것도 켜지 않았습니다.

journal.cli.backup.enable.repository.missing = 저장소를 찾지 못했습니다. 미리 초기화하거나 구성에서 { $recovery_setting } 값을 설정하세요.

journal.cli.backup.error = 오류: { $message }

journal.cli.backup.existing.enable = 백업은 아직 꺼져 있습니다. 그 백업을 사용하려면 { $command_enable } { $use_existing_backup_flag } 명령을 실행하세요.

journal.cli.backup.existing.lead = 그 위치에 이미 내 저널의 백업이 있습니다. 그 백업을 사용하면 그 안의 기존 사본에 새 사본이 추가됩니다. 다른 컴퓨터에 있는 내 저널의 사본도 그곳에 백업한다면 두 컴퓨터가 백업 하나를 공유합니다. 어느 한쪽에서 백업을 끄고 삭제하면 양쪽 모두에서 삭제됩니다.

journal.cli.backup.existing.switch = 아무것도 저장하지 않았습니다. 그 백업을 사용하려면 { $confirm_new_repository_flag } { $use_existing_backup_flag } 옵션을 붙여 다시 실행하세요.

journal.cli.backup.help.destination = usage: { $syntax }

journal.cli.backup.help.offload = usage: { $syntax }

journal.cli.backup.help.recovery.key = usage: { $syntax }

journal.cli.backup.help.root = usage: { $syntax }

journal.cli.backup.hosted.field = { $name } 값이 없습니다.

journal.cli.backup.init.code = 저장소를 초기화하지 못했습니다({ $code_field }{ $returncode }).

journal.cli.backup.init.failed = 저장소를 초기화하지 못했습니다.

journal.cli.backup.init.retained = 저장소를 초기화하지 못했습니다. 남아 있는 작업 상태를 검토해야 합니다.

journal.cli.backup.input.io = { $stdin_stream } I/O 오류가 발생했습니다.

journal.cli.backup.input.json = { $stdin_stream }의 { $json_format } 형식이 잘못되었습니다: { $error }

journal.cli.backup.input.limit = { $stdin_stream } 요청이 { $json_format } 입력 제한을 초과합니다.

journal.cli.backup.input.object = { $stdin_stream }에는 { $json_format } 객체가 필요합니다.

journal.cli.backup.offload.media.byte.overflow = 미디어 총 바이트 수 넘침

journal.cli.backup.offload.media.file.overflow = 미디어 총 파일 수 넘침

journal.cli.backup.offload.preview.held = 공간 비우기의 읽기 전용 미리보기를 사용할 수 없습니다. 공간 비우기 작업을 시작하지 않았습니다.

journal.cli.backup.offload.restore.day.invalid = 잘못된 날짜입니다.

journal.cli.backup.offload.restore.day.or.all = 날짜와 { $all_flag } 중 하나만 사용하세요.

journal.cli.backup.offload.restore.day.required = 날짜 또는 { $all_flag } 옵션을 지정하세요.

journal.cli.backup.offload.restore.heading = 백업으로 옮긴 파일 복원:

journal.cli.backup.offload.restore.reason.archive.unbound = 일부 파일이 어느 백업에 있는지 내 저널이 알 수 없어 그 파일은 복원하지 않았습니다

journal.cli.backup.offload.restore.reason.auth.failed = 내 저널이 사용하는 키로 백업을 열지 못했습니다

journal.cli.backup.offload.restore.reason.backup.not.ready = 백업이 설정되어 있지 않아 백업으로 옮긴 파일을 다시 가져올 수 없습니다

journal.cli.backup.offload.restore.reason.destination.admission.failed = 내 저널이 백업을 열지 못했습니다

journal.cli.backup.offload.restore.reason.failed = 복원이 끝나기 전에 중지되었습니다

journal.cli.backup.offload.restore.reason.file.unreadable = { $quantity ->
   *[other] 백업에서 파일 { $count }개를 읽지 못했습니다
}

journal.cli.backup.offload.restore.reason.hosted.entitlement.inactive = 서비스 포털에서 암호화 백업이 켜져 있지 않아 복원이 중지되었습니다

journal.cli.backup.offload.restore.reason.insufficient.free.space = 이 컴퓨터에 파일을 다시 가져올 만큼 남은 공간이 없습니다

journal.cli.backup.offload.restore.reason.ledger.degraded = 백업에 무엇이 있는지 적은 기록의 일부를 읽지 못해, 내 저널이 무엇을 복원할지 알 수 없습니다

journal.cli.backup.offload.restore.reason.legacy.read.failed = 이전 버전의 내 저널이 백업으로 옮긴 미디어의 백업 사본을 읽지 못해 복원하지 않았습니다

journal.cli.backup.offload.restore.reason.legacy.review.held = 이전 버전의 내 저널이 백업으로 옮긴 미디어를 백업과 대조하지 못해 복원하지 않았습니다

journal.cli.backup.offload.restore.reason.legacy.verification.failed = 이전 버전의 내 저널이 백업으로 옮긴 미디어의 백업 사본이 기록과 일치하지 않아 복원하지 않았습니다

journal.cli.backup.offload.restore.reason.locked = 내 저널이나 백업이 사용 중이어서 복원이 중지되었습니다. 몇 분 뒤에 다시 시도하고, 또 발생하면 도움을 받으세요

journal.cli.backup.offload.restore.reason.missing.file.after.restore = 복원으로 돌아왔어야 할 파일이 없습니다

journal.cli.backup.offload.restore.reason.nothing.to.restore = 백업으로 옮긴 항목 중 복원할 것이 없었습니다

journal.cli.backup.offload.restore.reason.rclone.unavailable = { $rclone_program } 프로그램을 사용할 수 없습니다

journal.cli.backup.offload.restore.reason.repo.missing = 내 저널이 백업 위치에서 백업을 찾지 못했습니다

journal.cli.backup.offload.restore.reason.restic.unavailable = { $restic_program } 백업 프로그램을 사용할 수 없습니다

journal.cli.backup.offload.restore.reason.restore.conflict = 이 파일 중 하나 이상이 있어야 할 자리에 이미 다른 파일이 있어, 그 자리의 파일을 유지하고 백업 사본은 복원하지 않았습니다

journal.cli.backup.offload.restore.reason.restore.held = 내 저널이 복원을 진행하지 못했습니다

journal.cli.backup.offload.restore.reason.restore.not.published = 이번에는 파일 하나 이상을 내 저널에 되돌려 놓지 못했고 그 자리에 아무것도 넣지 않았습니다. 나중에 다시 시도하세요

journal.cli.backup.offload.restore.reason.segment.identity = 일부 파일이 저널의 어느 녹음·녹화에 속하는지 내 저널이 찾지 못해 그 파일은 복원하지 않았습니다

journal.cli.backup.offload.restore.reason.segment.missing = 일부 파일이 속한 녹음·녹화가 더 이상 내 저널에 없어 그 파일은 복원하지 않았습니다

journal.cli.backup.offload.restore.reason.stream.marker.failed = 파일은 복원했지만 이후 저널의 기록을 업데이트하지 못했습니다

journal.cli.backup.offload.restore.reason.timeout = 백업의 응답이 너무 오래 걸려 복원이 중지되었습니다

journal.cli.backup.offload.restore.reason.unknown.code = 이유를 남기지 않고 중지되었습니다({ $code })

journal.cli.backup.offload.restore.reason.verification.failed = 복원한 파일이 원래와 일치하지 않아 손상되었을 수 있습니다

journal.cli.backup.offload.restore.step.unreadable = 같은 복원을 다시 실행하세요. 그래도 모두 돌아오지 않으면 도움을 받으세요. 모두 돌아올 때까지 백업을 지금 그대로 두세요. 백업을 끄거나 백업 위치를 변경하지 마세요. 돌아오지 않은 항목의 유일한 사본이 백업에 있을 수 있습니다.

journal.cli.backup.offload.restore.unfinished = 복원이 깔끔하게 끝나지 않았습니다. 나중에 다시 시도하세요.

journal.cli.backup.offload.status.heading = 미디어 공간 비우기:

journal.cli.backup.offload.status.invalid = 공간 비우기 상태가 잘못되었습니다.

journal.cli.backup.offload.status.overflow = 미디어 상태 합계 넘침

journal.cli.backup.offload.use.installed = 설치된 { $program } 명령으로 `{ $command_offload_run }` 명령을 실행하세요.

journal.cli.backup.output.json = { $json_format } 출력을 만들지 못했습니다.

journal.cli.backup.pause.already = 백업이 이미 일시 중지되어 있습니다.

journal.cli.backup.pause.complete = 백업을 일시 중지했습니다. 재개하려면 `{ $command_resume }` 명령을 실행하세요.

journal.cli.backup.pause.off = 백업이 꺼져 있어 일시 중지할 것이 없습니다.

journal.cli.backup.paused = 백업이 일시 중지되어 있어 아무것도 실행하지 않았습니다. 재개하려면 `{ $resume }` 명령을 실행하세요.

journal.cli.backup.payload.backend = 저장소 유형이 없습니다.

journal.cli.backup.payload.credential = 자격 증명이 없습니다: { $key }.

journal.cli.backup.payload.credentials = 자격 증명이 없습니다.

journal.cli.backup.payload.recovery.key = { $key_field } 값이 없습니다.

journal.cli.backup.payload.repository = 저장소 주소가 없습니다.

journal.cli.backup.payload.unsupported = 지원하지 않는 저장소 유형입니다.

journal.cli.backup.prune.busy = 백업 검사나 다른 정리가 실행 중이어서 이 작업은 실행하지 않았습니다. 나중에 다시 시도하세요.

journal.cli.backup.prune.complete = 보존 규칙에 따른 정리를 완료했습니다.

journal.cli.backup.prune.damaged = 검사에서 백업의 손상을 발견해 정리를 보류했습니다. 이 문제는 도움을 받고, 그때까지 백업을 지금 그대로 두세요. 백업을 끄거나 백업 위치를 변경하지 마세요.

journal.cli.backup.prune.detail.failure.rclone.unavailable = 정리 실패: { $rclone_program } 프로그램을 사용할 수 없습니다. { $detail_field }{ $detail }

journal.cli.backup.prune.detail.failure.restic.unavailable = 정리 실패: { $restic_program } 백업 프로그램을 사용할 수 없습니다. { $detail_field }{ $detail }

journal.cli.backup.prune.failure.access = 정리 실패: 백업 위치에서 이 쓰기 작업의 권한을 거부했습니다.

journal.cli.backup.prune.failure.auth.failed = 정리 실패: 백업 키로 백업 위치를 열지 못했습니다.

journal.cli.backup.prune.failure.binding.invalid = 정리 실패: 내 저널과 암호화 백업의 연결이 거부되었습니다.

journal.cli.backup.prune.failure.binding.superseded = 정리 실패: 내 저널의 다른 사본이 암호화 백업을 넘겨받았습니다.

journal.cli.backup.prune.failure.broker.error = 정리 실패: { $company }가 운영하는 백업 서비스에서 요청을 완료하지 못했습니다.

journal.cli.backup.prune.failure.broker.unreachable = 정리 실패: { $company }가 운영하는 백업 서비스에 연결하지 못했습니다.

journal.cli.backup.prune.failure.bucket.not.found = 정리 실패: 이 자격 증명으로는 저장소 주소에 있는 버킷을 열 수 없습니다.

journal.cli.backup.prune.failure.failed = 정리 실패: 오류가 발생해 중지되었습니다.

journal.cli.backup.prune.failure.journal.path.unresolved = 정리 실패: 내 저널을 찾지 못했습니다.

journal.cli.backup.prune.failure.locked = 정리 실패: 백업 위치의 백업이 잠겨 있습니다. 보통 아직 진행 중이거나 중단된 실행 때문입니다.

journal.cli.backup.prune.failure.not.turned.on.in.portal = 정리 실패: 서비스 포털에서 암호화 백업이 켜져 있지 않습니다.

journal.cli.backup.prune.failure.rclone.unavailable = 정리 실패: { $rclone_program } 프로그램을 사용할 수 없습니다.

journal.cli.backup.prune.failure.repo.exists = 정리 실패: 그 위치에 이미 백업이 있습니다.

journal.cli.backup.prune.failure.repo.missing = 정리 실패: 백업 위치를 찾지 못했습니다.

journal.cli.backup.prune.failure.repository.unsupported = 정리 실패: 백업 설정의 저장소 주소가 저장소 유형에 맞는 { $s3_backend } 또는 { $b2_backend } 접두어로 시작하지 않습니다.

journal.cli.backup.prune.failure.restic.unavailable = 정리 실패: { $restic_program } 백업 프로그램을 사용할 수 없습니다.

journal.cli.backup.prune.failure.timeout = 정리 실패: 실행 시간이 너무 길어 중지되었습니다.

journal.cli.backup.prune.failure.unknown.code = 정리 실패: 이유를 남기지 않고 중지되었습니다({ $code }).

journal.cli.backup.prune.failure.unreachable = 정리 실패: 백업 위치에 연결하지 못했습니다.

journal.cli.backup.prune.skipped = 정리를 건너뛰었습니다(켜져 있지 않거나 구성되지 않음).

journal.cli.backup.recovery.key.missing = 설정된 복구 키가 없습니다.

journal.cli.backup.restore.already.set.up = 복원을 시작하지 못했습니다: 내 저널이 이미 설정되어 있어 그 위에 복원할 수 없습니다. 백업을 사용하려면 새 저널을 시작하고 초기 설정 중에 복원을 선택하세요.

journal.cli.backup.restore.begun.backup.not.found = 복원 실패: 이전 복원이 도중에 중지되었고, 그때 복사하던 백업이 입력한 저장소에 없습니다. 처음에 저장소 정보를 입력했다면 같은 정보를 입력하세요. 입력하지 않았다면 `solstone journal recovery retry` 명령을 실행하세요. 또는 새 저널을 시작하고 초기 설정 중에 복원을 선택하세요.

journal.cli.backup.restore.complete = 복원 완료: { $counters }, { $integrity_field }{ $integrity }, { $resume_field }{ $resumable }.

journal.cli.backup.restore.degraded.integrity.failed = 복원이 끝났지만 문제가 있습니다: { $counters }. 백업이 무결성 검사를 통과하지 못했고 손상되었을 수 있어, 내 저널이 이 백업을 사용하도록 설정되지 않았습니다({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.integrity.unverified = 복원이 끝났지만 문제가 있습니다: { $counters }. 이후 검사에서 백업이 온전한지 확인하지 못해, 내 저널이 이 백업을 사용하도록 설정되지 않았습니다({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.other = 복원이 끝났지만 문제가 있습니다: { $counters }. 복원은 완료되었지만 근거가 불완전합니다({ $reason_field }{ $code }).

journal.cli.backup.restore.degraded.restore.summary.missing = 복원이 끝났지만 문제가 있습니다: { $counters }. 복원 요약이 없거나 형식이 잘못되었습니다({ $reason_field }{ $code }).

journal.cli.backup.restore.failed.counters = 복원 실패: { $counters }.

journal.cli.backup.restore.failure.access = 복원 실패: 백업 위치에서 이 자격 증명의 접근을 거부했습니다. { $counters }.

journal.cli.backup.restore.failure.auth.failed = 복원 실패: 입력한 복구 키로 이 백업을 열 수 없습니다. { $counters }.

journal.cli.backup.restore.failure.body.rebuild.failed = 복원 실패: 복원한 파일로 내 저널을 다시 만들지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.bucket.not.found = 복원 실패: 이 자격 증명으로는 저장소 주소에 있는 버킷을 열 수 없습니다. { $counters }.

journal.cli.backup.restore.failure.credentials.refused = 복원 실패: 백업 위치에서 자격 증명을 거부했습니다. { $counters }.

journal.cli.backup.restore.failure.destination.admission.failed = 복원 실패: 백업 위치에 연결하지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.destination.invalid = 복원 실패: 백업 위치가 올바르지 않습니다. { $counters }.

journal.cli.backup.restore.failure.destination.publish.failed = 복원 실패: 복원한 저널을 저장할 위치에 저장하지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.full.scan.failed = 복원 실패: 복원한 저널의 전체 스캔에 실패했습니다. { $counters }.

journal.cli.backup.restore.failure.insufficient.free.space = 복원 실패: 이 복원에 필요한 남은 공간이 부족해 아무것도 변경하지 않았습니다. { $counters }.

journal.cli.backup.restore.failure.integrity.check.io.failed = 복원 실패: 복원한 파일을 검사하지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.integrity.failed = 복원 실패: 백업이 무결성 검사를 통과하지 못했고 손상되었을 수 있어, 내 저널이 이 백업을 사용하도록 설정되지 않았습니다. { $counters }.

journal.cli.backup.restore.failure.integrity.unverified = 복원 실패: 이후 검사에서 백업이 온전한지 확인하지 못해, 내 저널을 아직 사용할 수 없습니다. { $counters }. 같은 복원을 다시 실행하거나, 그 대신 새 저널을 시작하세요.

journal.cli.backup.restore.failure.invalid.key = 복원 실패: 입력한 복구 키가 이 백업과 일치하지 않습니다. { $counters }.

journal.cli.backup.restore.failure.journal.already.set.up = 복원 실패: 내 저널이 이미 설정되어 있어 그 위에 복원할 수 없습니다. 백업을 사용하려면 새 저널을 시작하고 초기 설정 중에 복원을 선택하세요. { $counters }.

journal.cli.backup.restore.failure.journal.snapshot.not.found = 복원 실패: 내 저널의 백업을 찾지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.locked = 복원 실패: 백업 위치의 백업이 사용 중입니다. { $counters }.

journal.cli.backup.restore.failure.recovery.confirmation.publish.failed = 복원 실패: 복구 확인 정보를 저장하지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.recovery.key.publish.failed = 복원 실패: 복구 키를 저장하지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.repo.missing = 복원 실패: 백업 위치에 백업이 없습니다. { $counters }.

journal.cli.backup.restore.failure.restic.unavailable = 복원 실패: { $restic_program } 백업 프로그램을 사용할 수 없습니다. { $counters }.

journal.cli.backup.restore.failure.restore.failed = 복원 실패: 복원이 완료되지 않았습니다. { $counters }.

journal.cli.backup.restore.failure.restore.io.failed = 복원 실패: 복원 중에 파일을 쓰지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.restore.record.failed = 복원 실패: 복원 결과를 저장하지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.restore.summary.missing = 복원 실패: 복원은 끝났지만 요약이 없습니다. { $counters }.

journal.cli.backup.restore.failure.snapshot.catalog.invalid = 복원 실패: 백업 목록이 잘못되었습니다. { $counters }.

journal.cli.backup.restore.failure.snapshot.list.failed = 복원 실패: 백업 목록을 가져오지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.snapshot.list.io.failed = 복원 실패: 백업 목록을 읽지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.snapshot.selection.ambiguous = 복원 실패: 일치하는 백업이 둘 이상이어서 자동으로 선택하지 못했습니다. { $counters }.

journal.cli.backup.restore.failure.timeout = 복원 실패: 실행 시간이 너무 길어 중지되었습니다. { $counters }.

journal.cli.backup.restore.failure.unknown.code = 복원 실패: 이유를 남기지 않고 중지되었습니다({ $code }). { $counters }.

journal.cli.backup.restore.hosted.choose.ambiguous = '{ $snapshot }' 스냅샷과 일치하는 백업이 둘 이상이어서 복원 대상으로 선택할 수 없습니다.

journal.cli.backup.restore.hosted.choose.cancelled = 백업을 선택하기 전에 복원이 취소되었습니다.

journal.cli.backup.restore.hosted.choose.empty = 이 복원에 쓸 백업을 찾지 못했습니다.

journal.cli.backup.restore.hosted.choose.heading = 사용 가능한 백업:

journal.cli.backup.restore.hosted.choose.invalid = 목록의 번호나 스냅샷 ID를 입력하세요. 취소하려면 { $quit } 키를 입력하세요.

journal.cli.backup.restore.hosted.choose.missing = '{ $snapshot }' 스냅샷과 일치하는 백업을 찾지 못했습니다.

journal.cli.backup.restore.hosted.choose.noninteractive = 사용 가능한 백업이 여러 개 있습니다. { $flag } 옵션을 붙여 다시 실행해 하나를 선택하세요.

journal.cli.backup.restore.hosted.choose.prompt = 백업 번호 또는 스냅샷 ID를 입력하세요(취소하려면 { $quit }):

journal.cli.backup.restore.hosted.done = 복원을 완료했습니다.

journal.cli.backup.restore.hosted.done.snapshot = 백업 { $snapshot } 복원을 마쳤습니다.

journal.cli.backup.restore.hosted.error.capability = 내 저널이 복원 세션을 시작하지 못했습니다.

journal.cli.backup.restore.hosted.error.degraded = 복원이 끝났지만 문제가 있어 확인이 필요합니다.

journal.cli.backup.restore.hosted.error.failed = 복원하지 못했습니다.

journal.cli.backup.restore.hosted.error.operation.missing = 복원이 완료되기 전에 상태 보고가 끊겼습니다.

journal.cli.backup.restore.hosted.error.portal.url = 내 저널이 반환한 승인 URL이 없거나 안전하지 않습니다.

journal.cli.backup.restore.hosted.error.recovery.mismatch = 요청한 스냅샷 또는 하위 트리가 대기 중인 복구({ $snapshot }, { $subtree })와 일치하지 않습니다.

journal.cli.backup.restore.hosted.error.recovery.not.hosted = 내 저널은 { $company }가 운영하는 암호화 백업이 아니라 직접 운영하는 저장소에서 복구하다가 일시 중지된 상태입니다. 대신 { $cmd } 명령을 실행하세요.

journal.cli.backup.restore.hosted.error.recovery.state = 내 저널이 복구 중에 일시 중지되어({ $state }) 지금은 { $company }가 운영하는 암호화 백업의 복원을 시작할 수 없습니다. 확인하려면 { $cmd } 명령을 실행하세요.

journal.cli.backup.restore.hosted.error.refused = 복원이 거부되었습니다.

journal.cli.backup.restore.hosted.error.subscription = 암호화 백업이 아직 켜져 있지 않습니다. 서비스 포털에서 켜기를 마친 다음 복원을 다시 시도하세요.

journal.cli.backup.restore.hosted.error.timeout = 복원 승인을 기다리다가 시간이 초과되었습니다.

journal.cli.backup.restore.hosted.help = usage: { $cmd }{ $line_break }{ $line_break }{ $company }가 운영하는 암호화 백업을 초기 설정 중에 또는 그 백업의 복구가 일시 중지된 동안 복원합니다. 실행 중인 저널의 로컬 연결을 사용합니다.{ $line_break }{ $line_break }옵션:{ $line_break }  { $flag_file }  파일에서 복구 키 읽기{ $line_break }  { $flag_stdin }        표준 입력에서 복구 키 읽기{ $line_break }  { $flag_snap }           복원할(복구에서는 확인할) 스냅샷 ID{ $line_break }  { $flag_sub }       예상 하위 트리 확인{ $line_break }  { $flag_wait }       서비스 포털 승인 대기 시간(초, 기본값 900){ $line_break }  { $flag_poll }      상태 확인 간격(초, 기본값 2){ $line_break }  { $flag_no_qr }                     터미널 QR 코드 출력 건너뛰기{ $line_break }  { $flag_ascii }                  터미널 QR 코드를 일반 ASCII로 그리기{ $line_break }  { $flag_json }                      JSON 결과 하나 출력(승인 링크는 stderr로 출력)

journal.cli.backup.restore.hosted.portal = 서비스 포털에서 복원을 승인하세요(어떤 브라우저든 가능): { $url }

journal.cli.backup.restore.hosted.prompt.key = 복구 키:

journal.cli.backup.restore.hosted.usage.missing.value = { $flag } 플래그의 값이 없습니다.

journal.cli.backup.restore.hosted.usage.positive.int = { $flag } 값은 양의 정수(초)여야 합니다.

journal.cli.backup.restore.hosted.usage.unknown = { $cmd } 명령의 알 수 없는 옵션 또는 인수: { $arg }

journal.cli.backup.restore.hosted.waiting = 서비스 포털에서 승인을 기다리는 중…

journal.cli.backup.restore.recording.failure.body.rebuild.failed = 결과 저장도 실패했습니다: 복원한 파일로 내 저널을 다시 만들지 못했습니다.

journal.cli.backup.restore.recording.failure.destination.admission.failed = 결과 저장도 실패했습니다: 백업 위치에 연결하지 못했습니다.

journal.cli.backup.restore.recording.failure.destination.invalid = 결과 저장도 실패했습니다: 백업 위치가 올바르지 않습니다.

journal.cli.backup.restore.recording.failure.destination.publish.failed = 결과 저장도 실패했습니다: 복원한 저널을 저장할 위치에 저장하지 못했습니다.

journal.cli.backup.restore.recording.failure.full.scan.failed = 결과 저장도 실패했습니다: 복원한 저널의 전체 스캔에 실패했습니다.

journal.cli.backup.restore.recording.failure.insufficient.free.space = 결과 저장도 실패했습니다: 이 복원에 필요한 남은 공간이 부족해 아무것도 변경하지 않았습니다.

journal.cli.backup.restore.recording.failure.integrity.check.io.failed = 결과 저장도 실패했습니다: 복원한 파일을 검사하지 못했습니다.

journal.cli.backup.restore.recording.failure.integrity.failed = 결과 저장도 실패했습니다: 백업이 무결성 검사를 통과하지 못했고 손상되었을 수 있어, 내 저널이 이 백업을 사용하도록 설정되지 않았습니다.

journal.cli.backup.restore.recording.failure.integrity.unverified = 결과 저장도 실패했습니다: 이후 검사에서 백업이 온전한지 확인하지 못해, 내 저널을 아직 사용할 수 없습니다.

journal.cli.backup.restore.recording.failure.invalid.key = 결과 저장도 실패했습니다: 입력한 복구 키가 이 백업과 일치하지 않습니다.

journal.cli.backup.restore.recording.failure.journal.already.set.up = 결과 저장도 실패했습니다: 내 저널이 이미 설정되어 있어 그 위에 복원할 수 없습니다. 백업을 사용하려면 새 저널을 시작하고 초기 설정 중에 복원을 선택하세요.

journal.cli.backup.restore.recording.failure.journal.snapshot.not.found = 결과 저장도 실패했습니다: 내 저널의 백업을 찾지 못했습니다.

journal.cli.backup.restore.recording.failure.recovery.confirmation.publish.failed = 결과 저장도 실패했습니다: 복구 확인 정보를 저장하지 못했습니다.

journal.cli.backup.restore.recording.failure.recovery.key.publish.failed = 결과 저장도 실패했습니다: 복구 키를 저장하지 못했습니다.

journal.cli.backup.restore.recording.failure.restic.unavailable = 결과 저장도 실패했습니다: { $restic_program } 백업 프로그램을 사용할 수 없습니다.

journal.cli.backup.restore.recording.failure.restore.failed = 결과 저장도 실패했습니다: 복원이 완료되지 않았습니다.

journal.cli.backup.restore.recording.failure.restore.io.failed = 결과 저장도 실패했습니다: 복원 중에 파일을 쓰지 못했습니다.

journal.cli.backup.restore.recording.failure.restore.record.failed = 결과 저장도 실패했습니다: 복원 결과를 저장하지 못했습니다.

journal.cli.backup.restore.recording.failure.restore.summary.missing = 결과 저장도 실패했습니다: 복원은 끝났지만 요약이 없습니다.

journal.cli.backup.restore.recording.failure.snapshot.catalog.invalid = 결과 저장도 실패했습니다: 백업 목록이 잘못되었습니다.

journal.cli.backup.restore.recording.failure.snapshot.list.failed = 결과 저장도 실패했습니다: 백업 목록을 가져오지 못했습니다.

journal.cli.backup.restore.recording.failure.snapshot.list.io.failed = 결과 저장도 실패했습니다: 백업 목록을 읽지 못했습니다.

journal.cli.backup.restore.recording.failure.snapshot.selection.ambiguous = 결과 저장도 실패했습니다: 일치하는 백업이 둘 이상이어서 자동으로 선택하지 못했습니다.

journal.cli.backup.restore.recording.failure.unknown.code = 결과 저장도 실패했습니다: 이유를 남기지 않고 중지되었습니다({ $code }).

journal.cli.backup.restore.unrecorded = 복원은 완료되었지만 결과를 저장하지 못했습니다: { $counters }({ $reason_field }{ $restore_record }).

journal.cli.backup.resume.complete = 백업을 재개했습니다. 다음 백업은 평소 예약대로 실행됩니다.

journal.cli.backup.resume.not.paused = 백업이 일시 중지되어 있지 않습니다.

journal.cli.backup.rotation.failed = 키 교체 실패: 실패했습니다.

journal.cli.backup.rotation.failure.access = 키 교체 실패: 백업 위치에서 이 쓰기 작업의 권한을 거부했습니다.

journal.cli.backup.rotation.failure.auth.failed = 키 교체 실패: 백업 키로 백업 위치를 열지 못했습니다.

journal.cli.backup.rotation.failure.backup.setup.changed = 새 복구 키로 변경이 끝나기 전에 백업 설정이 바뀌어, 키를 다시 교체해도 변경을 마칠 수 없습니다. `{ $command_show }` 명령을 실행해 새 키를 저장하고, 이전 키도 보관하세요. 그런 다음 도움을 받으세요.

journal.cli.backup.rotation.failure.binding.invalid = 키 교체 실패: 내 저널과 암호화 백업의 연결이 거부되었습니다.

journal.cli.backup.rotation.failure.binding.superseded = 키 교체 실패: 내 저널의 다른 사본이 암호화 백업을 넘겨받았습니다.

journal.cli.backup.rotation.failure.broker.error = 키 교체 실패: { $company }가 운영하는 백업 서비스에서 요청을 완료하지 못했습니다.

journal.cli.backup.rotation.failure.broker.unreachable = 키 교체 실패: { $company }가 운영하는 백업 서비스에 연결하지 못했습니다.

journal.cli.backup.rotation.failure.bucket.not.found = 키 교체 실패: 이 자격 증명으로는 저장소 주소에 있는 버킷을 열 수 없습니다.

journal.cli.backup.rotation.failure.credentials.refused = 키 교체 실패: 백업 위치에서 자격 증명을 거부했습니다.

journal.cli.backup.rotation.failure.failed = 키 교체 실패: 오류가 발생해 중지되었습니다.

journal.cli.backup.rotation.failure.journal.busy = 내 저널의 다른 변경이 아직 실행 중입니다. 잠시 후에 다시 시도하세요.

journal.cli.backup.rotation.failure.journal.path.unresolved = 키 교체 실패: 내 저널을 찾지 못했습니다.

journal.cli.backup.rotation.failure.locked = 키 교체 실패: 백업 위치의 백업이 잠겨 있습니다. 보통 아직 진행 중이거나 중단된 실행 때문입니다.

journal.cli.backup.rotation.failure.not.turned.on.in.portal = 키 교체 실패: 서비스 포털에서 암호화 백업이 켜져 있지 않습니다.

journal.cli.backup.rotation.failure.pds.recovery.bound = 내 저널의 개인 데이터 서버가 복구 키에 의존하므로 복구 키를 교체할 수 없습니다.

journal.cli.backup.rotation.failure.rclone.unavailable = 키 교체 실패: { $rclone_program } 프로그램을 사용할 수 없습니다.

journal.cli.backup.rotation.failure.recovery.key.refused = 내 저널에 있는 복구 키로 이 백업을 열 수 없어 여기에서는 키를 교체할 수 없습니다. 이 문제는 도움을 받으세요.

journal.cli.backup.rotation.failure.repo.exists = 키 교체 실패: 그 위치에 이미 백업이 있습니다.

journal.cli.backup.rotation.failure.repo.missing = 키 교체 실패: 백업 위치를 찾지 못했습니다.

journal.cli.backup.rotation.failure.repository.unsupported = 키 교체 실패: 백업 설정의 저장소 주소가 저장소 유형에 맞는 { $s3_backend } 또는 { $b2_backend } 접두어로 시작하지 않습니다.

journal.cli.backup.rotation.failure.restic.unavailable = 키 교체 실패: { $restic_program } 백업 프로그램을 사용할 수 없습니다.

journal.cli.backup.rotation.failure.timeout = 키 교체 실패: 실행 시간이 너무 길어 중지되었습니다.

journal.cli.backup.rotation.failure.unknown.code = 키 교체 실패: 이유를 남기지 않고 중지되었습니다({ $code }).

journal.cli.backup.rotation.failure.unreachable = 키 교체 실패: 백업 위치에 연결하지 못했습니다.

journal.cli.backup.rotation.key = 새 복구 키(적어 두세요):{ $line_break }{ $key_grid }

journal.cli.backup.rotation.keys.changing = 새 복구 키로 변경이 끝나지 않았습니다. `{ $command_show }` 명령을 실행해 새 키를 저장하고, 이전 키도 보관하세요. 같은 새 키로 마치려면 키를 다시 교체하세요. 그래도 안 되면 도움을 받으세요.

journal.cli.backup.rotation.keys.replaced = `{ $command_show }` 명령을 실행해 표시되는 키를 저장하세요. 지금 백업을 여는 키는 이 키입니다.

journal.cli.backup.rotation.keys.unchanged = 복구 키가 교체되지 않았습니다. 저장해 둔 키를 계속 보관하세요.

journal.cli.backup.rotation.skipped = 복구 키 교체를 건너뛰었습니다(백업이 구성되지 않음).

journal.cli.backup.run.complete = 백업을 완료했습니다(스냅샷 { $snapshot }).

journal.cli.backup.run.failure.access = 백업 실패: 백업 위치에서 이 쓰기 작업의 권한을 거부했습니다.

journal.cli.backup.run.failure.auth.failed = 백업 실패: 백업 키로 백업 위치를 열지 못했습니다.

journal.cli.backup.run.failure.binding.invalid = 백업 실패: 내 저널과 암호화 백업의 연결이 거부되었습니다.

journal.cli.backup.run.failure.binding.superseded = 백업 실패: 내 저널의 다른 사본이 암호화 백업을 넘겨받았습니다.

journal.cli.backup.run.failure.broker.error = 백업 실패: { $company }가 운영하는 백업 서비스에서 요청을 완료하지 못했습니다.

journal.cli.backup.run.failure.broker.unreachable = 백업 실패: { $company }가 운영하는 백업 서비스에 연결하지 못했습니다.

journal.cli.backup.run.failure.bucket.not.found = 백업 실패: 이 자격 증명으로는 저장소 주소에 있는 버킷을 열 수 없습니다.

journal.cli.backup.run.failure.failed = 백업 실패: 오류가 발생해 중지되었습니다.

journal.cli.backup.run.failure.journal.path.unresolved = 백업 실패: 내 저널을 찾지 못했습니다.

journal.cli.backup.run.failure.locked = 백업 실패: 백업 위치의 백업이 잠겨 있습니다. 보통 아직 진행 중이거나 중단된 실행 때문입니다.

journal.cli.backup.run.failure.not.turned.on.in.portal = 백업 실패: 서비스 포털에서 암호화 백업이 켜져 있지 않습니다.

journal.cli.backup.run.failure.rclone.unavailable = 백업 실패: { $rclone_program } 프로그램을 사용할 수 없습니다.

journal.cli.backup.run.failure.repo.exists = 백업 실패: 그 위치에 이미 백업이 있습니다.

journal.cli.backup.run.failure.repo.missing = 백업 실패: 백업 위치를 찾지 못했습니다.

journal.cli.backup.run.failure.repository.unsupported = 백업 실패: 백업 설정의 저장소 주소가 저장소 유형에 맞는 { $s3_backend } 또는 { $b2_backend } 접두어로 시작하지 않습니다.

journal.cli.backup.run.failure.restic.unavailable = 백업 실패: { $restic_program } 백업 프로그램을 사용할 수 없습니다.

journal.cli.backup.run.failure.timeout = 백업 실패: 실행 시간이 너무 길어 중지되었습니다.

journal.cli.backup.run.failure.unknown.code = 백업 실패: 이유를 남기지 않고 중지되었습니다({ $code }).

journal.cli.backup.run.failure.unreachable = 백업 실패: 백업 위치에 연결하지 못했습니다.

journal.cli.backup.run.partial.snapshot.count = { $quantity ->
   *[other] 백업이 일부만 완료되었습니다(스냅샷 { $snapshot }). 파일 { $count }개를 읽지 못해 백업에 들어 있지 않습니다. 문제를 해결한 뒤 `{ $command }` 명령을 다시 실행하세요.
}

journal.cli.backup.run.partial.snapshot.count.reason = { $quantity ->
   *[other] 백업이 일부만 완료되었습니다(스냅샷 { $snapshot }). 파일 { $count }개를 읽지 못해 백업에 들어 있지 않습니다. 첫 번째 원인: { $reason }. 문제를 해결한 뒤 `{ $command }` 명령을 다시 실행하세요.
}

journal.cli.backup.run.partial.snapshot.unmeasured = 백업이 일부만 완료되었습니다(스냅샷 { $snapshot }). 일부 파일을 읽지 못해 백업에 들어 있지 않습니다. 문제를 해결한 뒤 `{ $command_run }` 명령을 다시 실행하세요.

journal.cli.backup.run.partial.unconfirmed.count = { $quantity ->
   *[other] 백업이 일부만 완료되었습니다. 파일 { $count }개를 읽지 못해 백업에 들어 있지 않으며, 스냅샷을 확인하지 못했습니다. 문제를 해결한 뒤 `{ $command }` 명령을 다시 실행하세요.
}

journal.cli.backup.run.partial.unconfirmed.count.reason = { $quantity ->
   *[other] 백업이 일부만 완료되었습니다. 파일 { $count }개를 읽지 못해 백업에 들어 있지 않으며, 스냅샷을 확인하지 못했습니다. 첫 번째 원인: { $reason }. 문제를 해결한 뒤 `{ $command }` 명령을 다시 실행하세요.
}

journal.cli.backup.run.partial.unconfirmed.unmeasured = 백업이 일부만 완료되었습니다. 일부 파일을 읽지 못해 백업에 들어 있지 않으며, 스냅샷을 확인하지 못했습니다. 문제를 해결한 뒤 `{ $command_run }` 명령을 다시 실행하세요.

journal.cli.backup.run.skipped = 백업을 건너뛰었습니다(켜져 있지 않거나 구성되지 않음).

journal.cli.backup.run.taken.over = 백업 실패: 내 저널의 다른 사본이 암호화 백업을 넘겨받아 여기에서는 꺼져 있습니다.

journal.cli.backup.skipped.turning.off = 백업을 끄고 삭제하는 중이어서 이 작업은 실행하지 않았습니다.

journal.cli.backup.step.check.storage = 저장소나 자격 증명이 바뀌었다면 내 저널에서 "백업 위치 변경"을 선택하세요. 그 밖의 문제는 도움을 받으세요.

journal.cli.backup.step.find.storage = 버킷과 폴더가 아직 그곳에 있는지 확인하세요. 옮겨졌다면 내 저널에서 "백업 위치 변경"을 선택하세요. 없어졌다면 새로 설정하기 전에 도움을 받으세요.

journal.cli.backup.step.guide = 백업이 작동하지 않을 때: { $guide_link }

journal.cli.backup.step.if.this.stays = 이 문제가 계속되면 도움을 받으세요.

journal.cli.backup.step.link.again = 내 저널에서 "백업 설정"을 선택해 다시 연결하세요. sol pbc가 이전 사본을 더 이상 보유하고 있지 않으면 새 사본을 시작합니다. 연결이 다시 거부되면 도움을 받으세요.

journal.cli.backup.step.support = 도움 받기: { $support_link }

journal.cli.backup.step.try.by.hand = 다시 시도하려면 `{ $command_run }` 명령을 실행하세요. 또 발생하면 도움을 받으세요.

journal.cli.backup.step.turn.on.in.portal.then.try = 서비스 포털에서 켠 다음 내 저널에서 "지금 백업"을 선택하세요. 암호화 백업이 중지되고 30일이 지나면 sol pbc는 보유한 백업을 삭제합니다.

journal.cli.backup.teardown.already.off = 백업이 이미 꺼져 있어 끌 것이 없습니다.

journal.cli.backup.teardown.backup.only.held = 백업에 일부 미디어의 유일한 사본이 있어 백업을 변경하지 않았습니다. 먼저 백업 페이지에서 모두 복원한 다음 다시 시도하세요.

journal.cli.backup.teardown.confirm = { $yes_flag } 옵션 없이는 백업을 완전히 삭제하지 않습니다. 이 작업은 모든 스냅샷을 제거합니다.

journal.cli.backup.teardown.prelaunch.held = 여기에서는 백업을 끄고 삭제할 수 없습니다. 백업을 변경하지 않았습니다.

journal.cli.backup.teardown.question.command = 백업을 끄고 이 항목도 모두 삭제하려면 다음 명령을 실행하세요: { $command }

journal.cli.backup.usage.destination = { $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.backup.usage.missing.destination = { $command }: 오류: 다음 인수가 필요합니다: { $required }

journal.cli.backup.usage.missing.offload = { $command }: 오류: 다음 인수가 필요합니다: { $required }

journal.cli.backup.usage.missing.recovery.key = { $command }: 오류: 다음 인수가 필요합니다: { $required }

journal.cli.backup.usage.missing.root = { $command }: 오류: 다음 인수가 필요합니다: { $required }

journal.cli.backup.usage.offload = { $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.backup.usage.recovery.key = { $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.backup.usage.root = { $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.brain.arguments.invalid = { $command }: 오류: 잘못된 인수

journal.cli.brain.busy = 생각 사용 중: 이미 확인이 실행 중입니다

journal.cli.brain.check.config = 생각 확인 실패: 저널 구성을 읽지 못했습니다: { $detail }

journal.cli.brain.check.failure = 생각 확인 실패: { $detail }

journal.cli.brain.check.fingerprint.options = 예상 활성 지문과 예상 부재는 함께 지정할 수 없습니다

journal.cli.brain.check.key.missing = 제공업체에 키가 필요하며, 내 저널이 결과가 저장되었는지 확인하지 못했습니다.

journal.cli.brain.check.key.rejected = 제공업체에서 이 키를 거부했으며, 내 저널이 결과가 저장되었는지 확인하지 못했습니다.

journal.cli.brain.check.open.directory = { $path }의 플랫 디렉터리 하위 항목을 열지 못했습니다: { $reason }

journal.cli.brain.check.random = 안전한 임의 바이트를 생성하지 못했습니다

journal.cli.brain.heading.blocked = 생각 차단됨: { $reason }

journal.cli.brain.heading.blocked.component = 생각 차단됨: { $reason } ({ $component })

journal.cli.brain.heading.checking = 생각 확인 중: { $reason }

journal.cli.brain.heading.checking.component = 생각 확인 중: { $reason } ({ $component })

journal.cli.brain.heading.other = 생각 { $state }: { $reason }

journal.cli.brain.heading.other.component = 생각 { $state }: { $reason } ({ $component })

journal.cli.brain.heading.unhealthy = 생각 작동하지 않음: { $reason }

journal.cli.brain.heading.unhealthy.component = 생각 작동하지 않음: { $reason } ({ $component })

journal.cli.brain.heading.unknown = 생각 상태 알 수 없음: { $reason }

journal.cli.brain.heading.unknown.component = 생각 상태 알 수 없음: { $reason } ({ $component })

journal.cli.brain.help.refresh = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }일반 출력 대신 { $json_format } 형식으로 출력{ $line_break }{ $syntax_continuation_7 }{ $line_break }{ $syntax_continuation_8 }{ $line_break }{ $syntax_continuation_9 }

journal.cli.brain.help.renew = usage: { $syntax }{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }이 도움말 메시지를 표시하고 종료

journal.cli.brain.help.root = usage: { $syntax }{ $line_break }{ $line_break }활성 두뇌의 상태를 표시하고 제한된 새로 고침을 실행하는 CLI입니다.{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $status }활성 두뇌 상태 표시{ $line_break }    { $refresh }제한된 활성 두뇌 확인 한 번 실행{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_10 }이 도움말 메시지를 표시하고 종료

journal.cli.brain.help.status = usage: { $syntax }{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }일반 출력 대신 { $json_format } 형식으로 출력

journal.cli.brain.hold.capacity = 자격 증명 보류 용량을 사용할 수 없습니다

journal.cli.brain.hold.invalid.provider = 지원하지 않는 자격 증명 보류 제공업체

journal.cli.brain.hold.root.changed = 진입 심사를 통과한 저널 루트가 변경되었습니다

journal.cli.brain.hold.superseded = 자격 증명 유효성 검사가 더 새로운 검사로 대체되었습니다

journal.cli.brain.hold.unavailable = 자격 증명 보류 상태를 사용할 수 없습니다

journal.cli.brain.ready.byo = 생각 준비됨: 내 모델

journal.cli.brain.ready.byo.checked = 생각 준비됨: 내 모델, { $age } 전에 확인함

journal.cli.brain.ready.byo.model = 생각 준비됨: 내 모델 { $model }

journal.cli.brain.ready.byo.model.checked = 생각 준비됨: 내 모델 { $model }, { $age } 전에 확인함

journal.cli.brain.ready.local = 생각 준비됨: 로컬 생각

journal.cli.brain.ready.local.checked = 생각 준비됨: 로컬 생각, { $age } 전에 확인함

journal.cli.brain.ready.local.model = 생각 준비됨: 로컬 생각 { $model }

journal.cli.brain.ready.local.model.checked = 생각 준비됨: 로컬 생각 { $model }, { $age } 전에 확인함

journal.cli.brain.ready.other = 생각 준비됨: { $lane }

journal.cli.brain.ready.other.checked = 생각 준비됨: { $lane }, { $age } 전에 확인함

journal.cli.brain.ready.other.model = 생각 준비됨: { $lane } { $model }

journal.cli.brain.ready.other.model.checked = 생각 준비됨: { $lane } { $model }, { $age } 전에 확인함

journal.cli.brain.ready.spp = 생각 준비됨: 기밀 컴퓨팅

journal.cli.brain.ready.spp.checked = 생각 준비됨: 기밀 컴퓨팅, { $age } 전에 준비 상태를 확인함

journal.cli.brain.ready.spp.model = 생각 준비됨: 기밀 컴퓨팅 { $model }

journal.cli.brain.ready.spp.model.checked = 생각 준비됨: 기밀 컴퓨팅 { $model }, { $age } 전에 준비 상태를 확인함

journal.cli.brain.ready.unknown = 생각 준비됨: 알 수 없음

journal.cli.brain.ready.unknown.checked = 생각 준비됨: 알 수 없음, { $age } 전에 확인함

journal.cli.brain.ready.unknown.model = 생각 준비됨: 알 수 없음 { $model }

journal.cli.brain.ready.unknown.model.checked = 생각 준비됨: 알 수 없음 { $model }, { $age } 전에 확인함

journal.cli.brain.settlement.fingerprint.changed = 유효성 검사 후 보호된 지문 키가 변경되었습니다

journal.cli.brain.settlement.publication.changed = 반영 후 자격 증명 유효성 검사 결과가 변경되었습니다

journal.cli.brain.settlement.root.changed = 진입 심사를 통과한 저널 경로가 변경되었습니다

journal.cli.brain.settlement.selection.changed = 새로 고침 중 자격 증명 선택이 변경되었습니다

journal.cli.brain.settlement.unconfirmed = 자격 증명 유효성 검사 결과의 반영이 확인되지 않았습니다

journal.cli.brain.settlement.validation.changed = 새로 고침 후 자격 증명 유효성 검사 결과가 변경되었습니다

journal.cli.brain.usage = usage: { $syntax }

journal.cli.brain.validation.checking.aggregate.requires.matching.checking.marker = '확인 중' 집계에는 그에 맞는 '확인 중' 표시가 필요합니다

journal.cli.brain.validation.checking.reason.is.not.valid.component.evidence = '확인 중' 이유가 올바른 구성 요소 근거가 아닙니다

journal.cli.brain.validation.component.status.does.not.match.reason.aggregate = 구성 요소 상태가 이유 집계와 일치하지 않습니다

journal.cli.brain.validation.detail = { $field }: { $reason }

journal.cli.brain.validation.diagnostic.enum.value.not.allowed = 허용되지 않는 진단 열거형 값

journal.cli.brain.validation.diagnostic.key.not.allowed = 허용되지 않는 진단 키

journal.cli.brain.validation.diagnostic.value.must.be.an.enum.string = 진단 값은 열거형 문자열이어야 합니다

journal.cli.brain.validation.does.not.match.aggregate.state = { $token_aggregate_state } 값과 일치하지 않습니다

journal.cli.brain.validation.expected.sha256.hex.string = { $token_sha_256 } 16진수 문자열이 필요합니다

journal.cli.brain.validation.is.required.when.status.is.ok = 상태가 ok일 때 필수입니다

journal.cli.brain.validation.missing.lane.applicable.evidence.without.higher.priority.cause = 우선순위가 더 높은 원인 없이, 이 방식에 해당하는 근거가 없습니다

journal.cli.brain.validation.must.be.a.non.negative.integer = 음이 아닌 정수여야 합니다

journal.cli.brain.validation.must.be.a.sha256.hex.digest = { $token_sha_256 } 16진수 다이제스트여야 합니다

journal.cli.brain.validation.must.be.a.string = 문자열이어야 합니다

journal.cli.brain.validation.must.be.a.string.or.null = 문자열 또는 null이어야 합니다

journal.cli.brain.validation.must.be.an.integer = 정수여야 합니다

journal.cli.brain.validation.must.be.an.iso8601.timestamp = { $token_iso_8601 } 타임스탬프여야 합니다

journal.cli.brain.validation.must.be.an.object = 객체여야 합니다

journal.cli.brain.validation.must.be.evidence.recordable = 근거로 저장할 수 있는 값이어야 합니다

journal.cli.brain.validation.must.be.non.empty = 비워 둘 수 없습니다

journal.cli.brain.validation.must.be.null.when.aggregate.state.is.ready = { $token_aggregate_state } 값이 ready일 때는 null이어야 합니다

journal.cli.brain.validation.must.be.provider.key.invalid = { $token_provider_key_invalid } 값이어야 합니다

journal.cli.brain.validation.must.be.set.when.aggregate.state.is.not.ready = { $token_aggregate_state } 값이 ready가 아닐 때는 설정해야 합니다

journal.cli.brain.validation.non.ok.evidence.requires.reason = ok가 아닌 근거에는 이유가 필요합니다

journal.cli.brain.validation.not.attempted.is.only.valid.for.generate = { $token_not_attempted } 값은 generate에만 유효합니다

journal.cli.brain.validation.not.attempted.reason.must.repeat.causal.prerequisite.reason = { $token_not_attempted } 이유는 원인이 된 전제 조건의 이유를 그대로 반복해야 합니다

journal.cli.brain.validation.not.attempted.requires.a.non.ok.prerequisite = { $token_not_attempted } 값에는 ok가 아닌 전제 조건이 필요합니다

journal.cli.brain.validation.ok.evidence.requires.null.reason = ok 근거의 이유는 null이어야 합니다

journal.cli.brain.validation.prerequisite.renewal.requires.ok.or.declared.failure = 전제 조건 갱신에는 ok 또는 선언된 실패가 필요합니다

journal.cli.brain.validation.reason.not.allowed.for.evidence.component = 근거 구성 요소에 허용되지 않는 이유

journal.cli.brain.validation.record.aggregate.reason.does.not.match.evidence = 항목의 집계 또는 이유가 근거와 일치하지 않습니다

journal.cli.brain.validation.unknown.field = 알 수 없는 필드

journal.cli.brain.validation.unknown.top.level.field = 알 수 없는 최상위 필드

journal.cli.brain.validation.unknown.value = 알 수 없는 값

journal.cli.brain.validation.unsupported.binding.version = 지원하지 않는 바인딩 버전

journal.cli.brain.validation.unsupported.schema.version = 지원하지 않는 스키마 버전

journal.cli.brain.writer.active.brain.fingerprint.is.unavailable = 활성 두뇌 지문을 사용할 수 없습니다

journal.cli.brain.writer.brain.abandon.reason.is.not.recordable.evidence = 두뇌 확인을 포기한 이유가 저장할 수 있는 근거가 아닙니다

journal.cli.brain.writer.brain.fingerprint.changed = 두뇌 지문이 변경되었습니다

journal.cli.brain.writer.brain.fingerprint.key.is.unavailable = 두뇌 지문 키를 사용할 수 없습니다

journal.cli.brain.writer.brain.lane.changed = 두뇌 방식이 변경되었습니다

journal.cli.brain.writer.brain.prerequisite.evidence.is.unsafe = 두뇌 전제 조건의 근거가 안전하지 않습니다

journal.cli.brain.writer.brain.record.changed.during.inspection = 검사 중 두뇌 항목이 변경되었습니다

journal.cli.brain.writer.brain.refresh.checking.marker.is.absent = 두뇌 새로 고침의 확인 중 표시가 없습니다

journal.cli.brain.writer.brain.refresh.permit.expired = 두뇌 새로 고침 허가가 만료되었습니다

journal.cli.brain.writer.brain.refresh.record.revision.changed = 두뇌 새로 고침 항목의 리비전이 변경되었습니다

journal.cli.brain.writer.brain.refresh.revision.changed = 두뇌 새로 고침 리비전이 변경되었습니다

journal.cli.brain.writer.brain.refresh.run.id.changed = 두뇌 새로 고침 실행 ID가 변경되었습니다

journal.cli.brain.writer.brain.runtime.failure.marker.changed = 두뇌 런타임 실패 표시가 변경되었습니다

journal.cli.brain.writer.configuration.rejection.changed.after.publication = 반영 후 구성 거부가 변경되었습니다

journal.cli.brain.writer.credential.authority.changed.during.inspection = 검사 중 자격 증명 기준 파일이 변경되었습니다

journal.cli.brain.writer.credential.authority.changed.during.observation = 확인 중 자격 증명 기준 파일이 변경되었습니다

journal.cli.brain.writer.credential.authority.is.not.an.object = 자격 증명 기준 파일이 객체가 아닙니다

journal.cli.brain.writer.credential.authority.is.unreadable = 자격 증명 기준 파일을 읽을 수 없습니다

journal.cli.brain.writer.credential.binding.authority.could.not.be.read.error = 자격 증명 바인딩 기관을 읽지 못했습니다: { $error }

journal.cli.brain.writer.credential.hold.authority.changed = 자격 증명 보류 기관이 변경되었습니다

journal.cli.brain.writer.credential.hold.authority.is.not.an.object = 자격 증명 보류 기관이 객체가 아닙니다

journal.cli.brain.writer.credential.hold.authority.is.unreadable.error = 자격 증명 보류 기관을 읽을 수 없습니다: { $error }

journal.cli.brain.writer.credential.observation.authority.is.not.an.object = 자격 증명 관찰값 기관이 객체가 아닙니다

journal.cli.brain.writer.credential.observation.authority.is.unreadable = 자격 증명 관찰값 기관을 읽을 수 없습니다

journal.cli.brain.writer.credential.observation.changed.during.refresh = 새로 고침 중 자격 증명 관찰값이 변경되었습니다

journal.cli.brain.writer.credential.observation.changed.during.work = 작업 중 자격 증명 관찰값이 변경되었습니다

journal.cli.brain.writer.credential.observation.identity.is.invalid = 자격 증명 관찰값의 식별 정보가 잘못되었습니다

journal.cli.brain.writer.credential.observation.lacks.original.binding = 자격 증명 관찰값에 원래 바인딩이 없습니다

journal.cli.brain.writer.credential.observations.are.not.an.object = 자격 증명 관찰값이 객체가 아닙니다

journal.cli.brain.writer.credential.process.state.changed.during.inspection = 검사 중 자격 증명 프로세스 상태가 변경되었습니다

journal.cli.brain.writer.credential.publication.reservation.is.absent = 자격 증명 반영 예약이 없습니다

journal.cli.brain.writer.credential.rejection.changed.after.publication = 반영 후 자격 증명 거부가 변경되었습니다

journal.cli.brain.writer.credential.rejection.changed.during.refresh = 새로 고침 중 자격 증명 거부가 변경되었습니다

journal.cli.brain.writer.credential.rejection.changed.during.validation = 유효성 검사 중 자격 증명 거부가 변경되었습니다

journal.cli.brain.writer.field.must.be.an.object = { $field } 필드는 객체여야 합니다

journal.cli.brain.writer.protected.fingerprint.key.changed.after.rejection = 거부 후 보호된 지문 키가 변경되었습니다

journal.cli.brain.writer.protected.fingerprint.key.changed.during.admission = 진입 심사 중 보호된 지문 키가 변경되었습니다

journal.cli.brain.writer.protected.fingerprint.key.changed.during.inspection = 검사 중 보호된 지문 키가 변경되었습니다

journal.cli.brain.writer.protected.fingerprint.key.changed.during.validation = 유효성 검사 중 보호된 지문 키가 변경되었습니다

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.a.credential.binding.exists = 자격 증명 바인딩이 있는데 보호된 지문 키가 없습니다

journal.cli.brain.writer.protected.fingerprint.key.is.absent.while.credential.authority.exists = 자격 증명 기준 파일이 있는데 보호된 지문 키가 없습니다

journal.cli.brain.writer.protected.fingerprint.key.is.unavailable = 보호된 지문 키를 사용할 수 없습니다

journal.cli.brain.writer.reason.is.not.recordable.evidence = 이유가 저장할 수 있는 근거가 아닙니다

journal.cli.brain.writer.rejected.refresh.receipt.does.not.match.its.probe = 거부된 새로 고침의 처리 확인 기록이 해당 점검과 일치하지 않습니다

journal.cli.brain.writer.rejection.receipt.root.provider.changed = 거부 처리 확인 기록의 루트 또는 제공업체가 변경되었습니다

journal.cli.brain.writer.settled.credential.observation.changed.during.work = 작업 중 확정된 자격 증명 관찰값이 변경되었습니다

journal.cli.brain.writer.validation.result.does.not.match.its.credential = 유효성 검사 결과가 해당 자격 증명과 일치하지 않습니다

journal.cli.brain.writer.validation.result.is.not.an.object = 유효성 검사 결과가 객체가 아닙니다

journal.cli.offload.guidance.changed.retry = 실행하는 동안 내 저널이 변경되어 공간 비우기를 중지했습니다. 이 컴퓨터에서 아무것도 제거하지 않았습니다. 다시 실행하세요.

journal.cli.offload.guidance.changed.review = 실행하는 동안 내 저널이 변경되어 공간 비우기를 중지했습니다. 이 컴퓨터에서 아무것도 제거하지 않았습니다. 이 문제는 도움을 받으세요.

journal.cli.offload.guidance.clock = 작업 시계를 확인하지 못했습니다.

journal.cli.offload.guidance.journal = 내 저널의 폴더를 확인하지 못해 공간 비우기를 중지했습니다. 다시 실행하고, 또 중지되면 도움을 받으세요.

journal.cli.offload.guidance.platform = 이 플랫폼에서는 공간 비우기를 실행할 수 없습니다.

journal.cli.offload.guidance.start = 공간 비우기가 시작되지 않았습니다.

journal.cli.offload.guidance.tool = 함께 제공되는 백업 도구가 있는 설치된 { $solstone } 명령을 사용하세요.

journal.cli.offload.guidance.unfinished = 공간 비우기가 끝나기 전에 중지되었습니다. 백업에 있는 사본을 확인하기 전에는 원본을 제거하지 않습니다. 다시 실행하고, 또 중지되면 도움을 받으세요.

journal.cli.offload.stopped.archive.activity.busy = 공간 비우기 중지됨: 다른 백업 또는 복원 작업이 이미 실행 중입니다.

journal.cli.offload.stopped.archive.activity.unavailable = 공간 비우기 중지됨: 백업 또는 복원 작업을 준비하지 못했습니다.

journal.cli.offload.stopped.archive.cancelled = 공간 비우기 중지됨: 보관 작업이 취소되었습니다.

journal.cli.offload.stopped.archive.clock.changed = 공간 비우기 중지됨: 보관 시계가 뒤로 이동했습니다.

journal.cli.offload.stopped.archive.configuration.changed = 공간 비우기 중지됨: 보관 구성이 변경되었습니다.

journal.cli.offload.stopped.archive.configuration.unavailable = 공간 비우기 중지됨: 보관 구성을 읽지 못했습니다.

journal.cli.offload.stopped.archive.credentials.expired = 공간 비우기 중지됨: 보관용 자격 증명이 만료되었습니다.

journal.cli.offload.stopped.archive.deadline.exceeded = 공간 비우기 중지됨: 보관 작업의 제한 시간에 도달했습니다.

journal.cli.offload.stopped.archive.invalid.credential.expiry = 공간 비우기 중지됨: 보관용 자격 증명의 만료 시각이 잘못되었습니다.

journal.cli.offload.stopped.archive.invalid.selection = 공간 비우기 중지됨: 보관할 원본으로 절대 경로를 하나 이상 선택해야 합니다.

journal.cli.offload.stopped.archive.journal.identity.changed = 공간 비우기 중지됨: 내 저널을 확인하지 못했습니다.

journal.cli.offload.stopped.archive.not.configured = 공간 비우기 중지됨: 보관용 백업이 구성되지 않았습니다.

journal.cli.offload.stopped.archive.repository.identity.changed = 공간 비우기 중지됨: 백업이 더 이상 일치하지 않습니다.

journal.cli.offload.stopped.archive.repository.identity.invalid = 공간 비우기 중지됨: 백업을 식별하지 못했습니다.

journal.cli.offload.stopped.archive.snapshot.identity.invalid = 공간 비우기 중지됨: 보관 작업이 완전한 스냅샷 식별 정보를 반환하지 않았습니다.

journal.cli.offload.stopped.archive.source.unavailable = 공간 비우기 중지됨: 준비한 보관 파일을 확인하지 못했습니다.

journal.cli.offload.stopped.archive.tool.unavailable = 공간 비우기 중지됨: 보관 도구를 사용할 수 없습니다.

journal.cli.offload.stopped.archive.unresolved.activity = 공간 비우기 중지됨: 내 저널에 끝나지 않은 백업 또는 복원 작업이 아직 있습니다.

journal.cli.offload.stopped.binding.invalid = 공간 비우기 중지됨: 내 저널과 암호화 백업의 연결이 거부되었습니다.

journal.cli.offload.stopped.binding.superseded = 공간 비우기 중지됨: 내 저널의 다른 사본이 암호화 백업을 넘겨받았습니다.

journal.cli.offload.stopped.broker.error = 공간 비우기 중지됨: { $company }가 운영하는 백업 서비스에서 요청을 완료하지 못했습니다.

journal.cli.offload.stopped.broker.unreachable = 공간 비우기 중지됨: { $company }가 운영하는 백업 서비스에 연결하지 못했습니다.

journal.cli.offload.stopped.creation = 공간 비우기 중지됨: 제안을 만드는 작업이 끝나지 않았습니다.

journal.cli.offload.stopped.hosted.entitlement.inactive.v2 = 공간 비우기 중지됨: 서비스 포털에서 암호화 백업이 켜져 있지 않습니다.

journal.cli.offload.stopped.inputs.io = 공간 비우기 중지됨: 내 저널의 파일을 열거나 읽지 못했습니다.

journal.cli.offload.stopped.inputs.space = 공간 비우기 중지됨: 이 컴퓨터의 남은 공간이 부족합니다(남은 공간 { $available }, 필요한 공간 { $required }).

journal.cli.offload.stopped.native.start = 공간 비우기 중지됨: 보관 시작이 거부되었습니다(상태 { $status }).

journal.cli.offload.stopped.plan.incomplete = 공간 비우기 중지됨: 제안을 준비하는 작업이 끝나지 않았습니다.

journal.cli.offload.stopped.planning = 공간 비우기 중지됨: 공간 비우기에서 제안을 준비하지 못했습니다.

journal.cli.offload.stopped.readback = 공간 비우기 중지됨: 백업에서 사본을 다시 읽지 못했습니다.

journal.cli.offload.stopped.readback.credentials.unavailable = 공간 비우기 중지됨: 보관 읽기용 자격 증명을 사용할 수 없습니다.

journal.cli.offload.stopped.readback.incomplete.discovery = 공간 비우기 중지됨: 보관 내용 순회에서 모든 노드를 확인하지 못했습니다.

journal.cli.offload.stopped.readback.invalid.selection = 공간 비우기 중지됨: 선택한 보관 파일이 잘못되었습니다.

journal.cli.offload.stopped.readback.native.failure = 공간 비우기 중지됨: 보관된 파일을 준비하지 못했습니다.

journal.cli.offload.stopped.readback.not.configured = 공간 비우기 중지됨: 보관된 파일 읽기가 구성되지 않았습니다.

journal.cli.offload.stopped.readback.snapshot.node.unavailable = 공간 비우기 중지됨: 보관된 파일을 확인하지 못했습니다.

journal.cli.offload.stopped.readback.target.root.changed = 공간 비우기 중지됨: 내 저널에 파일을 준비하지 못했습니다.

journal.cli.offload.stopped.readback.tool.changed = 공간 비우기 중지됨: 설치된 보관 도구가 변경되었습니다. 다시 시도하세요.

journal.cli.offload.stopped.readback.tool.failed = 공간 비우기 중지됨: 보관 읽기 명령이 실패했습니다.

journal.cli.offload.stopped.readback.tool.unavailable = 공간 비우기 중지됨: 설치된 보관 도구를 사용할 수 없습니다.

journal.cli.offload.stopped.readback.unsupported = 공간 비우기 중지됨: 이 플랫폼에서는 보관된 파일을 읽을 수 없습니다.

journal.cli.offload.stopped.readback.unsupported.backend = 공간 비우기 중지됨: 이 백업 위치는 보관된 파일 읽기를 지원하지 않습니다.

journal.cli.offload.stopped.readback.unsupported.tool.version = 공간 비우기 중지됨: 설치된 보관 도구의 버전을 지원하지 않습니다.

journal.cli.offload.stopped.record = 공간 비우기 중지됨: 공간 비우기 기록을 저장하지 못했습니다.

journal.cli.offload.stopped.selection = 공간 비우기 중지됨: 선택한 녹음·녹화 파일을 확인하지 못했습니다.

journal.cli.offload.stopped.temporary.copy = 공간 비우기 중지됨: 임시 사본을 만들지 못했습니다.

journal.cli.offload.stopped.unfinished.work = 공간 비우기 중지됨: 내 저널에 끝나지 않은 작업이 아직 있습니다.

journal.cli.retention.proposal.eligible = 정책 적용 여부: Eligible { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.proposal.forever = 정책 적용 여부: KeptForever

journal.cli.retention.proposal.no.anchor = 정책 적용 여부: AnchorMissing { $open_brace } anchor: { $anchor } { $close_brace }

journal.cli.retention.proposal.unrecorded = 제안이 저장되기 전에 제거에 실패했습니다

journal.cli.retention.proposal.young = 정책 적용 여부: TooYoung { $open_brace } anchor: { $anchor }, age_days: { $age_days }, period: Days({ $period_days }) { $close_brace }

journal.cli.retention.recovery.activity.binding = 내 저널을 확인하지 못해 이 삭제를 중지했습니다

journal.cli.retention.recovery.activity.busy = 내 저널이 다른 작업을 하고 있습니다

journal.cli.retention.recovery.activity.hold = 이 제거를 계속하려면 먼저 다른 저널 작업을 확인해야 합니다

journal.cli.retention.recovery.activity.reserved = 이 위치는 저널 작업용으로 예약되어 있어 제거할 수 없습니다

journal.cli.retention.recovery.path.directory = 녹음·녹화 파일이 있어야 할 자리에 폴더가 있습니다

journal.cli.retention.recovery.path.invalid = 이 위치는 내 저널 안의 파일을 가리키지 않습니다

journal.cli.retention.recovery.path.outside = 내 저널 안에 있지 않아 변경하지 않았습니다

journal.cli.retention.recovery.path.permission = 파일을 읽거나 제거하지 못했습니다. 보통 권한 문제입니다

journal.cli.retention.recovery.path.unavailable = 파일을 제거하지 못했습니다. 저널은 변경되지 않았습니다

journal.cli.retention.recovery.record.prepare = 이 제거의 기록을 준비하지 못했습니다

journal.cli.retention.recovery.record.write = 이 제거의 기록을 쓰지 못했습니다

journal.cli.retention.recovery.segment.busy = 다른 프로세스가 이 구간에서 작업 중입니다

journal.cli.retention.recovery.segment.gone = 이 구간은 이미 제거되었습니다

journal.cli.retention.recovery.segment.live.occupied = 이 구간이 있던 자리에 새 항목이 쓰여, 덮어쓰지 않고 따로 둔 채로 남겼습니다

journal.cli.retention.recovery.segment.missing = 내 저널에 그런 구간이 없습니다

journal.cli.retention.recovery.segment.staged = 이 구간은 제거가 진행되는 도중이라 따로 두었습니다. 끝날 때까지 다른 구간과 함께 목록에 표시되지 않습니다

journal.cli.retention.recovery.segment.unconfirmed = 없어졌는지 확인하지 못해 제거된 것으로 보고하지 않습니다

journal.cli.retention.recovery.segment.unfinished = 이 구간의 이전 제거가 끝나지 않았습니다. 다시 시도하기 전에 살펴봐야 합니다

journal.cli.retention.removal.uncertain = 삭제를 완료하거나 확인하지 못했습니다. 복구가 필요합니다.

journal.cli.segment.argument.missing = usage: { $syntax }{ $line_break }{ $command }: 오류: 다음 인수가 필요합니다: { $input }

journal.cli.segment.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.segment.check.backward = 이전 구간 연결

journal.cli.segment.check.chain.no.day = { $prev_segment_key } 값은 있지만 { $prev_day_key } 값이 없음

journal.cli.segment.check.chain.no.successor = 다음 구간을 찾지 못했으며, 스트림의 끝이 아님

journal.cli.segment.check.chain.previous = 이전 구간을 찾음

journal.cli.segment.check.chain.start = 이전 구간 없음

journal.cli.segment.check.chain.tail = 스트림의 끝

journal.cli.segment.check.content.empty = { $audio_file }, { $screen_file }, { $browser_files } 파일이 모두 없음

journal.cli.segment.check.content.present = 내용 파일 있음

journal.cli.segment.check.directory.absent = 구간 디렉터리 없음

journal.cli.segment.check.directory.exists = 디렉터리 있음

journal.cli.segment.check.directory.missing = 디렉터리 없음

journal.cli.segment.check.forward = 다음 구간 연결

journal.cli.segment.check.index = 색인 포함 여부

journal.cli.segment.check.index.absent = 저널 색인을 사용할 수 없음

journal.cli.segment.check.index.error = 저널 색인 오류: { $error } (실행할 명령: { $index_command })

journal.cli.segment.check.index.missing = 구간이 색인되지 않음

journal.cli.segment.check.index.present = 구간이 색인됨

journal.cli.segment.check.marker.exists = { $stream_file } 파일 있음

journal.cli.segment.check.marker.invalid = { $stream_file } 파일의 { $json_format } 형식이 잘못됨

journal.cli.segment.check.marker.missing = { $stream_file } 파일 없음

journal.cli.segment.check.marker.no.stream = { $stream_file } 파일에 stream 필드 없음

journal.cli.segment.check.marker.valid = { $stream_file } 파일 유효함

journal.cli.segment.check.next = 다음 구간 { $path }

journal.cli.segment.check.previous.missing = 이전 구간 { $path } 없음

journal.cli.segment.day.empty = { $day } 날짜의 구간을 찾지 못했습니다

journal.cli.segment.guard.activity = 이 변경을 계속하려면 먼저 다른 저널 작업을 확인해야 합니다

journal.cli.segment.guard.binding = 저널을 확인하지 못해 이 변경을 보류했습니다

journal.cli.segment.guard.reserved = 이 위치는 저널 작업용으로 예약되어 있어 변경할 수 없습니다

journal.cli.segment.help.inspect = usage: { $syntax }{ $break }{ $break }위치 인수:{ $break }{ $option_3 }구간 경로: { $example_path } (예:{ $break }{ $syntax_line_4 }{ $break }{ $break }옵션:{ $break }{ $option_7 }이 도움말 메시지를 표시하고 종료{ $break }{ $option_8 }{ $json_format } 형식으로 출력

journal.cli.segment.help.list = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $break }위치 인수:{ $break }{ $option_5 }{ $day_format } 형식의 날짜{ $break }{ $break }옵션:{ $break }{ $option_8 }이 도움말 메시지를 표시하고 종료{ $break }{ $option_9 }특정 스트림만 표시{ $break }{ $option_10 }{ $json_format } 형식으로 출력

journal.cli.segment.help.move = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $syntax_line_2 }{ $break }{ $syntax_line_3 }{ $break }{ $break }위치 인수:{ $break }{ $option_6 }구간 경로: { $example_path } (예:{ $break }{ $syntax_line_7 }{ $break }{ $break }옵션:{ $break }{ $option_10 }이 도움말 메시지를 표시하고 종료{ $break }{ $option_11 }옮겨 갈 날짜({ $day_format }){ $break }{ $option_12 }새 시각({ $time_format }), 원래 길이는 유지{ $break }{ $option_13 }변경하지 않고 계획만 표시{ $break }{ $option_14 }자세한 진행 상황 표시

journal.cli.segment.help.move.limits = 원본을 백업으로 옮긴 녹음·녹화는 원본이 돌아올 때까지 옮길 수 없습니다. 먼저 `{ $command }` 명령을 해당 날짜와 함께 실행하세요. glow는 새 위치로 옮길 수 없고 처음 있던 곳으로만 되돌릴 수 있습니다.

journal.cli.segment.help.top = usage: { $syntax }{ $break }{ $break }저널 구간 살펴보기 및 관리{ $break }{ $break }위치 인수:{ $break }{ $syntax_line_5 }{ $break }{ $option_6 }하루의 구간 목록 표시{ $break }{ $option_7 }구간 메타데이터 표시{ $break }{ $option_8 }구간 무결성 확인{ $break }{ $option_9 }구간을 다른 날짜나 시각으로 옮기기{ $break }{ $break }옵션:{ $break }{ $option_12 }이 도움말 메시지를 표시하고 종료{ $break }{ $option_13 }자세한 출력 켜기{ $break }{ $option_14 }디버그 로그 켜기

journal.cli.segment.help.verify = usage: { $syntax }{ $break }{ $syntax_line_1 }{ $break }{ $break }위치 인수:{ $break }{ $option_4 }구간 경로: { $example_path }{ $break }{ $break }옵션:{ $break }{ $option_7 }이 도움말 메시지를 표시하고 종료{ $break }{ $option_8 }하루의 모든 구간 확인{ $break }{ $option_9 }{ $json_format } 형식으로 출력

journal.cli.segment.identity.default = 구간 목록 거부됨: 이름이 있는 스트림 디렉터리 "{ $default_stream }"의 이름은 항목 식별 정보로 표기할 수 없습니다: { $path }

journal.cli.segment.identity.duplicate = 구간 목록 거부됨: 여러 구간의 스트림 { $stream } 및 키 { $key } 값이 같습니다

journal.cli.segment.identity.encoding = 구간 목록 거부됨: 구간 경로를 { $encoding } 형식으로 나타낼 수 없습니다: { $path }

journal.cli.segment.identity.refused = 구간 목록 거부됨: { $detail }

journal.cli.segment.inspect.chain = 구간 연결:

journal.cli.segment.inspect.events = { $quantity ->
   *[other] 이벤트: 항목 { $entries }개
}

journal.cli.segment.inspect.events.tracts = { $quantity ->
   *[other] 이벤트: 항목 { $entries }개({ $tracts })
}

journal.cli.segment.inspect.files = 파일({ $count }):

journal.cli.segment.inspect.index.error = 색인: 오류({ $error }) - 실행할 명령: { $index_command }

journal.cli.segment.inspect.index.missing = 색인: 색인되지 않음

journal.cli.segment.inspect.index.unavailable = 색인: 사용할 수 없음

journal.cli.segment.inspect.indexed = { $quantity ->
   *[other] 색인: 색인됨(조각 { $chunks }개)
}

journal.cli.segment.inspect.next = 다음: { $next }

journal.cli.segment.inspect.next.none = 다음: (없음)

journal.cli.segment.inspect.next.tail = 다음: (끝)

journal.cli.segment.inspect.path = 구간: { $path }

journal.cli.segment.inspect.prev = 이전: { $previous }

journal.cli.segment.inspect.prev.missing = 이전: { $path } [찾을 수 없음]

journal.cli.segment.inspect.prev.none = 이전: (없음)

journal.cli.segment.inspect.size = 크기: { $size }

journal.cli.segment.inspect.stream = 스트림:  { $stream }

journal.cli.segment.inspect.stream.seq = 스트림:  { $stream } (순번 { $sequence })

journal.cli.segment.inspect.talents = 처리 모듈({ $count }):

journal.cli.segment.inspect.time = 시간:    { $range } ({ $seconds }초)

journal.cli.segment.list.heading.dur = 길이

journal.cli.segment.list.heading.files = 파일

journal.cli.segment.list.heading.segment = 구간

journal.cli.segment.list.heading.size = 크기

journal.cli.segment.list.heading.stream = 스트림

journal.cli.segment.list.heading.talents = 처리 모듈

journal.cli.segment.list.heading.time = 시간

journal.cli.segment.missing = 구간을 찾지 못했습니다: { $path }

journal.cli.segment.move.day.format = 잘못된 { $to_day_flag } 형식: { $to_day } (필요한 형식: { $date_format })

journal.cli.segment.move.directory.created = 디렉터리를 만듦: { $path }

journal.cli.segment.move.directory.exists = 옮겨 갈 위치 { $destination } 항목이 이미 있습니다. 변경하지 않았습니다

journal.cli.segment.move.directory.failed = 1단계 디렉터리 옮기기 실패: { $error }. 원래 구간과 색인이 계속 기준입니다

journal.cli.segment.move.directory.moved = 디렉터리를 옮김: { $source } -> { $destination }

journal.cli.segment.move.dry = [시험 실행] 변경하지 않았습니다

journal.cli.segment.move.events.none = 다시 쓸 { $event_file } 파일이 없음

journal.cli.segment.move.events.rewritten = { $quantity ->
   *[other] { $event_file } 파일에서 { $count }줄을 다시 씀(날짜: { $source_day }->{ $destination_day }, 구간: { $source }->{ $destination })
}

journal.cli.segment.move.exists = { $day }/{ $stream } 위치에 구간 { $segment } 항목이 이미 있습니다. { $to_time_flag } 옵션으로 다른 시각을 지정하세요.

journal.cli.segment.move.fail.ambiguous = { $quantity ->
   *[other] 옮긴 후 3단계 다음 구간 수정이 일치하지 않음: 모호한 연결: 다음 구간 { $count }개를 수정하지 않고 남김
}

journal.cli.segment.move.fail.events = 옮긴 후 2단계 이벤트 다시 쓰기가 일치하지 않음: { $detail }

journal.cli.segment.move.fail.health.marker = 옮긴 후 6단계 시스템 상태 표시 갱신이 일치하지 않음: { $detail }

journal.cli.segment.move.fail.search = 옮긴 후 5단계 검색 업데이트가 일치하지 않음: 검색 업데이트를 대기열에 넣지 못했습니다: { $error }

journal.cli.segment.move.fail.successor = 옮긴 후 3단계 다음 구간 수정이 일치하지 않음: { $detail }

journal.cli.segment.move.fail.tail.locked = 옮긴 후 4단계 스트림 끝 복구가 일치하지 않음: 스트림 항목을 잠그지 못했습니다

journal.cli.segment.move.fail.tail.malformed = 옮긴 후 4단계 스트림 끝 복구가 일치하지 않음: 스트림 항목의 형식이 잘못되었습니다

journal.cli.segment.move.fail.tail.no.record = 옮긴 후 4단계 스트림 끝 복구가 일치하지 않음: 스트림 항목이 없습니다. 식별 정보를 다시 작성하지 않았습니다

journal.cli.segment.move.fail.tail.write = 옮긴 후 4단계 스트림 끝 복구가 일치하지 않음: 원자적 반영에 실패했습니다

journal.cli.segment.move.held.changed = 옮기기를 시작하는 동안 이 구간 뒤에 다른 구간이 들어왔거나, 바로 다음 구간이 옮겨졌습니다. 아무것도 변경하지 않았습니다. 같은 명령을 다시 실행하세요.

journal.cli.segment.move.held.destination = { $path }에 있는 구간에서 옮긴 원본이 아직 백업에 있어 그 위치로는 아무것도 옮길 수 없습니다. 아무것도 변경하지 않았습니다. 다른 날짜나 시각을 선택하세요. 구간을 이곳으로 되돌리는 중이라면 먼저 도움을 받고, 그때까지 백업을 지금 그대로 두세요. 백업을 끄거나 백업 위치를 변경하지 마세요.

journal.cli.segment.move.held.source = { $path }의 원본 일부를 백업으로 옮겼기 때문에, 이 구간을 옮기면 그 원본과 연결이 끊깁니다. 아무것도 변경하지 않았습니다. 그날의 원본을 다시 가져오려면 `{ $command } { $day }` 명령을 실행한 다음 구간을 옮기세요.

journal.cli.segment.move.held.unknown = { $day }의 백업 내용을 적은 기록 일부가 없거나 읽을 수 없어, 이 구간을 옮겨도 안전한지 내 저널이 알 수 없습니다. 아무것도 변경하지 않았습니다. 이 문제는 도움을 받고, 그때까지 백업을 지금 그대로 두세요. 백업을 끄거나 백업 위치를 변경하지 마세요.

journal.cli.segment.move.markers.touched = 시스템 상태 표시를 갱신함: { $days }

journal.cli.segment.move.no.duration = 원래 구간의 키에 길이가 없습니다

journal.cli.segment.move.no.marker = 원래 구간에 { $stream_file } 파일이 없습니다

journal.cli.segment.move.no.slot = { $to_day } 날짜의 { $destination_segment } 근처에 사용 가능한 구간 자리가 없습니다

journal.cli.segment.move.plan = 옮기기: { $source } -> { $destination }

journal.cli.segment.move.plan.ambiguous = { $quantity ->
   *[other] 수정할 다음 구간: (모호성: 다음 구간 { $count }개)
}

journal.cli.segment.move.plan.events = { $event_file } 줄 수: { $count }

journal.cli.segment.move.plan.index = 색인 조각: { $chunks }

journal.cli.segment.move.plan.index.error = 색인 읽기 오류: { $error } (삭제 후 다시 색인을 시도합니다. 실행할 명령: { $index_command })

journal.cli.segment.move.plan.markers = 시스템 상태 표시: { $source_day }, { $destination_day }

journal.cli.segment.move.plan.successor = 수정할 다음 구간: { $path }

journal.cli.segment.move.plan.tail = 수정할 다음 구간: (없음 - 스트림의 끝)

journal.cli.segment.move.running = 옮기기 실행 중...

journal.cli.segment.move.same = 원래 위치와 옮겨 갈 위치가 같습니다

journal.cli.segment.move.search.queued = 검색 업데이트를 대기열에 넣음

journal.cli.segment.move.stream.mismatch = 스트림 불일치: 경로에는 '{ $path_stream }', { $stream_file } 파일에는 '{ $marker_stream }' 값이 있습니다

journal.cli.segment.move.stream.rebuilt = 스트림 상태를 다시 만듦: { $stream }

journal.cli.segment.move.successor.none = 수정할 다음 구간이 없음(스트림의 끝)

journal.cli.segment.move.successor.patched = 다음 구간 { $path } 항목을 수정함

journal.cli.segment.move.talents = { $command } 명령이 변경된 날짜의 일일 처리 모듈을 다시 실행합니다

journal.cli.segment.move.time.format = 잘못된 { $to_time_flag } 형식: { $time } (필요한 형식: { $time_format })

journal.cli.segment.path.syntax = 구간 경로는 { $path_form } 형식이어야 합니다(예: { $example })

journal.cli.segment.relocation.deleted = 소유자가 구간을 삭제했습니다

journal.cli.segment.relocation.glow = 이 구간은 glow입니다. glow는 새 위치로 옮길 수 없고 처음 있던 곳으로만 되돌릴 수 있습니다. 아무것도 변경하지 않았습니다.

journal.cli.segment.relocation.location = 구간 위치가 계획한 이동과 일치하지 않습니다

journal.cli.segment.relocation.marker = 표시를 읽지 못했습니다

journal.cli.segment.relocation.successor = 다음 구간이 더 이상 이 구간 뒤에 이어지지 않아, 다음 구간은 그대로 두었습니다

journal.cli.segment.status.pass = 통과

journal.cli.segment.verify.day.result = { $quantity ->
   *[other] 요약: 검사 { $total }개 중 { $passed }개 통과
}

journal.cli.segment.verify.input = { $verb } 명령에는 구간 경로 또는 { $day_flag } 옵션이 필요합니다

journal.cli.segment.verify.result = { $quantity ->
   *[other] 검사 { $total }개 중 { $passed }개 통과
}

journal.cli.sol.call.activities.day.invalid = 오류: 잘못된 날짜 '{ $value }'

journal.cli.sol.call.activities.day.missing = 오류: 날짜가 필요합니다(인수로 전달하거나 { $literal_1 } 값을 설정하세요).

journal.cli.sol.call.activities.empty = 활동을 찾지 못했습니다.

journal.cli.sol.call.activities.exists = 오류: 활동이 이미 있습니다: { $detail }

journal.cli.sol.call.activities.facet.missing = 오류: 패싯이 필요합니다(인수로 전달하거나 { $literal_1 } 값을 설정하세요).

journal.cli.sol.call.activities.facet.unknown = 오류: '{ $facet }' 패싯에서 알 수 없는 활동: { $activity_type }

journal.cli.sol.call.activities.kind.option = 오류: { $literal_1 } 옵션이 필요합니다.

journal.cli.sol.call.activities.kind.required = 오류: 활동이 필요합니다.

journal.cli.sol.call.activities.participation.array = 오류: { $literal_1 } 값은 배열이어야 합니다

journal.cli.sol.call.activities.participation.confidence = 오류: { $literal_1 }[{ $index }]의 '{ $literal_2 }' 값은 숫자여야 합니다

journal.cli.sol.call.activities.participation.context = 오류: { $literal_1 }[{ $index }]의 '{ $literal_2 }' 값은 문자열이어야 합니다

journal.cli.sol.call.activities.participation.name = 오류: { $literal_1 }[{ $index }]에는 비어 있지 않은 문자열 '{ $literal_2 }' 값이 필요합니다

journal.cli.sol.call.activities.participation.object = 오류: { $literal_1 }[{ $index }] 값은 객체여야 합니다

journal.cli.sol.call.activities.participation.role = 오류: { $literal_1 }[{ $index }]의 역할 '{ $role }' 값이 잘못되었습니다(다음 중 하나여야 합니다: ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }'])

journal.cli.sol.call.activities.participation.source = 오류: { $literal_1 }[{ $index }]의 소스 '{ $source }' 값이 잘못되었습니다(다음 중 하나여야 합니다: ['{ $literal_2 }', '{ $literal_3 }', '{ $literal_4 }', '{ $literal_5 }', '{ $literal_6 }'])

journal.cli.sol.call.activities.patch.disallowed = 오류: 업데이트할 수 없는 필드: { $fields }

journal.cli.sol.call.activities.patch.empty = 오류: 업데이트 페이로드에는 변경할 수 있는 필드가 하나 이상 있어야 합니다.

journal.cli.sol.call.activities.range.options = 오류: { $literal_1 } 옵션은 { $literal_2 }/{ $literal_3 } 옵션과 함께 사용할 수 없습니다.

journal.cli.sol.call.activities.range.reversed = 오류: { $literal_1 } ({ $end_day }) 날짜는 { $literal_2 } ({ $start_day }) 날짜보다 앞설 수 없습니다

journal.cli.sol.call.activities.segment.invalid = 오류: 잘못된 { $literal_1 } 값 '{ $segment }' (필요한 형식: { $literal_2 })

journal.cli.sol.call.activities.source.create = 오류: { $literal_1 } 값은 '{ $literal_2 }'여야 합니다.

journal.cli.sol.call.activities.source.list = 오류: { $literal_1 } 값은 '{ $literal_2 }' 또는 '{ $literal_3 }' 중 하나여야 합니다.

journal.cli.sol.call.activities.span.absent = 활동을 찾지 못했습니다: { $span_id }

journal.cli.sol.call.activities.span.missing = 오류: 인수 '{ $literal_1 }' 값이 없습니다.

journal.cli.sol.call.activities.stdin.json = 오류: stdin의 { $literal_1 } 형식이 잘못되었습니다: { $error }

journal.cli.sol.call.activities.stdin.object = 오류: stdin에는 { $literal_1 } 객체가 필요합니다.

journal.cli.sol.call.activities.title.option = 오류: { $literal_1 } 옵션이 필요합니다.

journal.cli.sol.call.activities.title.required = 오류: 제목이 필요합니다.

journal.cli.sol.call.body.coverage = 데이터 범위: { $start }~{ $end }

journal.cli.sol.call.body.day = 날짜: { $day }

journal.cli.sol.call.body.days = 일수: { $days }

journal.cli.sol.call.body.entries = 항목: { $count }

journal.cli.sol.call.body.imports = 가져온 항목: { $imported }

journal.cli.sol.call.body.range = 기간: { $start }~{ $end }

journal.cli.sol.call.body.sources = 소스: { $sources }

journal.cli.sol.call.body.unreadable = 신체 화면의 응답을 읽지 못했습니다.

journal.cli.sol.call.facets.accepted = 패싯 후보 '{ $name_key }' 항목을 '{ $facet }' 패싯으로 수락했습니다.

journal.cli.sol.call.facets.action = '{ $name_key }' 항목의 { $action } 결과: { $result }

journal.cli.sol.call.facets.already.accepted = 패싯 후보 '{ $name_key }' 항목은 이미 수락했습니다.

journal.cli.sol.call.facets.already.dismissed = 패싯 후보 '{ $name_key }' 항목은 이미 무시했습니다.

journal.cli.sol.call.facets.candidate = { $name }  [{ $status }]  count={ $count }  last={ $day }

journal.cli.sol.call.facets.dismissed = 패싯 후보 '{ $name_key }' 항목을 무시했습니다.

journal.cli.sol.call.facets.empty = 패싯 후보를 찾지 못했습니다.

journal.cli.sol.call.thinking.attestation.expires = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.observed = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.reason = { $field_key }: { $value }

journal.cli.sol.call.thinking.attestation.state = { $field_key }: { $value }

journal.cli.sol.call.thinking.continuing = 작업은 서버에서 계속됩니다. 진행 상황은 { $literal_1 } 명령으로 볼 수 있습니다.

journal.cli.sol.call.thinking.enabled = { $field_key }: { $value }

journal.cli.sol.call.thinking.ended = 기밀 컴퓨팅이 켜지지 않은 채 작업이 끝났습니다. { $literal_1 } 명령으로 확인하세요.

journal.cli.sol.call.thinking.key.set = 키 설정됨

journal.cli.sol.call.thinking.lane = 활성 방식: { $lane }

journal.cli.sol.call.thinking.next = 다음: { $literal_1 }

journal.cli.sol.call.thinking.not.ready = 준비되지 않음

journal.cli.sol.call.thinking.operation = 작업: { $operation_phase }

journal.cli.sol.call.thinking.portal = 브라우저에서 계속하기 { $arrow } { $url }

journal.cli.sol.call.thinking.provenance = { $field_key }: { $value }

journal.cli.sol.call.thinking.ready = 준비됨

journal.cli.sol.call.thinking.subscribe = { $field_key }: { $url }

journal.cli.sol.call.transcripts.actionable = { $marker } 수정 가능: { $literal_1 }

journal.cli.sol.call.transcripts.day.totals = { $day }  전사문:{ $n_transcripts } 화면 인식 결과:{ $n_percepts }

journal.cli.sol.call.transcripts.full.raw = 오류: { $literal_1 } 옵션과 { $literal_2 } 옵션은 함께 사용할 수 없습니다.

journal.cli.sol.call.transcripts.heading.percepts = 화면 인식 결과:

journal.cli.sol.call.transcripts.heading.transcripts = 전사문:

journal.cli.sol.call.transcripts.length.integer = 오류: { $literal_1 } 옵션에는 정수가 필요합니다.

journal.cli.sol.call.transcripts.max.integer = 오류: { $literal_1 } 옵션에는 정수가 필요합니다.

journal.cli.sol.call.transcripts.month.empty = { $month }의 데이터가 없습니다.

journal.cli.sol.call.transcripts.none = (없음)

journal.cli.sol.call.transcripts.pending = { $count ->
   *[other] { $indent }{ $start } - { $end }(대기 중인 구간 { $display_count }개, 시작 시각 { $starts })
}

journal.cli.sol.call.transcripts.range.flags = 오류: { $literal_1 }, { $literal_2 }, { $literal_3 }/{ $literal_4 } 옵션은 섞어서 사용할 수 없습니다.

journal.cli.sol.call.transcripts.segments.empty = 구간이 없습니다.

journal.cli.sol.call.transcripts.source.flags = 오류: { $literal_1 }/{ $literal_2 } 옵션은 개별 소스 플래그와 섞어서 사용할 수 없습니다.

journal.cli.sol.call.transcripts.speakers.heading = { $day }/{ $stream }/{ $segment } 구간의 화자:

journal.cli.sol.call.transcripts.start.invalid = 오류: 시작 시각은 { $literal_1 } 형식이어야 합니다.

journal.cli.sol.call.transcripts.tag.owner = { $marker } 수정 불가: { $literal_1 }

journal.cli.sol.call.transcripts.total.days = { $count ->
   *[other] 합계: 데이터가 있는 날 { $display_count }일
}

journal.cli.sol.call.transcripts.truncated = [잘림: 총 { $total }바이트, { $literal_1 } { $maximum }]

journal.cli.sol.call.transcripts.unknown.voice = 알 수 없는 목소리

journal.cli.sol.call.typer.error = 오류

journal.cli.sol.call.typer.missing.argument = 인수 '{ $name }' 값이 없습니다.

journal.cli.sol.call.typer.missing.option = 옵션 '{ $option }' 값이 없습니다.

journal.cli.sol.call.typer.try = 도움말을 보려면 '{ $command } { $literal_1 }' 명령을 실행하세요.

journal.cli.sol.dispatch.unsupported.command = 지원하지 않는 명령입니다.

journal.cli.sol.entities.accept.merge.candidate.accept.result.for = { $source_slug } -> { $target_slug } 수락 결과: { $status }

journal.cli.sol.entities.accept.merge.candidate.accepted.merge.candidate = 합칠 후보를 수락했습니다: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.candidate.already.accepted = 이미 수락한 합칠 후보입니다: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.accept.merge.candidate.merge.is.permanent = 합치기 { $merge_id } 작업은 영구적입니다.

journal.cli.sol.entities.aka.added.alias.to = 별칭 '{ $aka_value }' 항목을 '{ $resolved_name }'에 추가했습니다.

journal.cli.sol.entities.aka.alias.already.exists.for = 별칭 '{ $aka_value }' 항목이 '{ $resolved_name }'에 이미 있습니다.

journal.cli.sol.entities.aka.alias.is.the.first.word = 별칭 '{ $aka_value }' 항목은 '{ $resolved_name }'의 첫 단어입니다(건너뜀).

journal.cli.sol.entities.ambiguities.error.status.must.be.open = 오류: { $option_status } 값은 open 또는 resolved 중 하나여야 합니다.

journal.cli.sol.entities.ambiguities.from = { $spacing_2 }출처: { $sources }

journal.cli.sol.entities.ambiguities.no.entity.ambiguities.found = 일치 여부가 불확실한 개체를 찾지 못했습니다.

journal.cli.sol.entities.ambiguities.scope.tier = { $ambiguity_id }{ $spacing_2 }{ $name }{ $spacing_2 }[{ $status }]{ $spacing_2 }scope={ $scope }{ $spacing_2 }tier={ $tier }

journal.cli.sol.entities.ambiguities.score = { $spacing_2 }- { $candidate } score={ $score }

journal.cli.sol.entities.attach.entity.already.attached = 개체 '{ $entity }' 항목은 이미 연결되어 있습니다.

journal.cli.sol.entities.attach.entity.attached = 개체 '{ $entity }' 항목을 연결했습니다.

journal.cli.sol.entities.busy = 그 개체가 사용 중이어서 지금 업데이트하지 못했습니다. 잠시 후 다시 시도하세요.

journal.cli.sol.entities.delete.approval = 삭제하면 개체와 개체의 패싯 연결이 휴지통으로 이동합니다. { $option_erase } 옵션을 쓰면 영구 삭제됩니다. 소유자가 승인하면 { $option_yes } 옵션을 붙여 다시 실행하세요.

journal.cli.sol.entities.delete.entity.erased = '{ $entity_id }' 항목을 영구 삭제했습니다.

journal.cli.sol.entities.delete.entity.error.wasn.t.deleted = 오류: '{ $entity_id }' 항목을 삭제하지 못했습니다: { $reason }.

journal.cli.sol.entities.delete.failed.without.reason.error.wasn.t.deleted.it = 오류: '{ $entity_id }' 항목을 삭제하지 못했습니다.

journal.cli.sol.entities.detect.entity.detected.for = { $day } 날짜에 개체 '{ $entity_name }' 항목을 감지했습니다.

journal.cli.sol.entities.dismiss.merge.candidate.dismiss.result.for = { $source_slug } -> { $target_slug } 무시 결과: { $status }

journal.cli.sol.entities.dismiss.merge.candidate.dismissed.merge.candidate = 합칠 후보를 무시했습니다: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.dismiss.merge.candidate.merge.candidate.already.dismissed = 이미 무시한 합칠 후보입니다: { $source_slug } -> { $target_slug }

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found = 오류: 개체 '{ $query }' 항목을 찾지 못했습니다.

journal.cli.sol.entities.edge.resolution.error.error.entity.not.found.did = 오류: 개체 '{ $query }' 항목을 찾지 못했습니다. 비슷한 이름: { $labels }

journal.cli.sol.entities.edge.resolution.without.query.empty.error.entity.entity.not.found = 오류: 개체를 찾지 못했습니다.

journal.cli.sol.entities.edge.resolution.without.query.suggestions.error.entity.entity.not.found = 오류: 개체를 찾지 못했습니다. 비슷한 이름: { $labels }

journal.cli.sol.entities.edges.unavailable = 지금은 연결 관계를 사용할 수 없습니다.

journal.cli.sol.entities.entity.error.error.entity.is.hidden = 오류: 개체 '{ $name }' 항목이 숨겨져 있습니다.

journal.cli.sol.entities.entity.error.error.entity.not.found = 오류: 개체 '{ $name }' 항목을 찾지 못했습니다.

journal.cli.sol.entities.entity.error.error.invalid.entity.type = 오류: 잘못된 개체 유형 '{ $entity_type }'.

journal.cli.sol.entities.entity.versions.merge = { $spacing_2 }merge={ $merge_id } ({ $description })

journal.cli.sol.entities.entity.versions.no.identity.history.for = { $entity } 개체의 식별 정보 내역이 없습니다.

journal.cli.sol.entities.entity.versions.unknown.no.identity.history.for.entity = 개체의 식별 정보 내역이 없습니다.

journal.cli.sol.entities.error.without.name.hidden.error.entity.entity.is.hidden = 오류: 개체가 숨겨져 있습니다.

journal.cli.sol.entities.evidence.default.day.unknown.day = 날짜 알 수 없음

journal.cli.sol.entities.evidence.kind.missing.unknown = 알 수 없음

journal.cli.sol.entities.history.all.evidence.rows.for = { $quantity ->
   *[other] { $entity_id } <-> { $peer }의 근거 { $total }개:
}

journal.cli.sol.entities.history.no.recorded.connection.history.between = { $entity_id } 및 { $peer } 사이에 저장된 연결 내역이 없습니다.

journal.cli.sol.entities.history.no.visible.rows = { $quantity ->
   *[other] { $entity_id } <-> { $peer }의 근거 { $total }개(0개 표시):
}

journal.cli.sol.entities.history.range.evidence.rows.for.showing = { $quantity ->
   *[other] { $entity_id } <-> { $peer }의 근거 { $total }개({ $first }-{ $last } 표시):
}

journal.cli.sol.entities.list.attached.attached.entities = { $quantity ->
   *[other] 연결된 개체 { $count }개:
}

journal.cli.sol.entities.list.detected.detected.for.entities = { $quantity ->
   *[other] { $day } 날짜에 감지된 개체 { $count }개:
}

journal.cli.sol.entities.list.hidden.hidden = { $spacing_2 }- { $name } 숨겨짐 ({ $entity_type }): { $description }

journal.cli.sol.entities.list.no.entities.found = 개체를 찾지 못했습니다.

journal.cli.sol.entities.list.visible.row = { $spacing_2 }- { $name } ({ $entity_type }): { $description }

journal.cli.sol.entities.merge.approval = 합치기는 되돌릴 수 없습니다. { $option_commit } 옵션 없이 미리 확인한 다음, 소유자가 승인하면 { $option_commit } { $option_yes } 옵션을 붙여 다시 실행하세요.

journal.cli.sol.entities.merge.candidates.facet.detections.needs.last = { $source } -> { $target }{ $spacing_2 }[{ $status }]{ $spacing_2 }facet={ $facet }{ $spacing_2 }detections={ $detections }{ $spacing_2 }needs={ $needs }{ $spacing_2 }last={ $last }

journal.cli.sol.entities.merge.candidates.no.merge.candidates.found = 합칠 후보를 찾지 못했습니다.

journal.cli.sol.entities.merge.failure.default.error.operation.failed = 오류: 작업 실패

journal.cli.sol.entities.merge.preview.aliases.added = { $spacing_2 }추가되는 별칭: { $aliases }

journal.cli.sol.entities.merge.preview.emails.added = { $spacing_2 }추가되는 이메일: { $emails }

journal.cli.sol.entities.merge.preview.facet.links.moved.merged = { $spacing_2 }패싯 연결: { $moved }개 옮김, { $merged }개 합침

journal.cli.sol.entities.merge.preview.merge.preview = 합치기 미리보기:

journal.cli.sol.entities.merge.preview.observations.moved = { $spacing_2 }옮겨지는 관찰값: { $observations }

journal.cli.sol.entities.merge.preview.segment.update.errors = { $spacing_2 }구간 업데이트 오류: { $errors }

journal.cli.sol.entities.merge.preview.speaker.labels.updated.labels.corrections = { $quantity ->
   *[other] { $corrections_quantity ->
   *[other] { $spacing_2 }업데이트되는 화자 이름표: 이름표 { $labels }개, 수정 { $corrections }개
}
}

journal.cli.sol.entities.merge.preview.this.preview.covers.alias.and = { $spacing_2 }이 미리보기에는 별칭과 이메일 추가만 나옵니다. 합치면 패싯 연결, 메모, 화자 이름표, 목소리 샘플도 변경될 수 있습니다.

journal.cli.sol.entities.merge.preview.voice.samples.moved.added.total = { $spacing_2 }옮겨지는 목소리 샘플: { $added }개 추가, 총 { $total }개

journal.cli.sol.entities.move.entity.error.facet.from.does.not = 오류: 패싯 '{ $from_facet }' ({ $option_from }) 항목이 없습니다.

journal.cli.sol.entities.move.entity.error.facet.to.does.not = 오류: 패싯 '{ $to_facet }' ({ $option_to }) 항목이 없습니다.

journal.cli.sol.entities.move.entity.moved.entity.from.to = 개체 '{ $entity_name }' 항목을 '{ $from_facet }' 패싯에서 '{ $to_facet }' 패싯으로 옮겼습니다.

journal.cli.sol.entities.neighbor.count = count={ $count }

journal.cli.sol.entities.neighbor.kinds = kinds={ $kinds }

journal.cli.sol.entities.neighbor.score = score={ $score }

journal.cli.sol.entities.network.all.recorded.connections.for = { $quantity ->
   *[other] { $entity_id } 개체의 저장된 연결 관계 { $total }개:
}

journal.cli.sol.entities.network.directed.both.directed.out.in = directed=out:{ $out_count }, in:{ $in_count }

journal.cli.sol.entities.network.directed.in.directed.in = directed=in:{ $in_count }

journal.cli.sol.entities.network.directed.out.directed.out = directed=out:{ $out_count }

journal.cli.sol.entities.network.limited.recorded.connections.for.showing = { $quantity ->
   *[other] { $entity_id } 개체의 저장된 연결 관계 { $total }개({ $shown }개 표시):
}

journal.cli.sol.entities.network.no.recorded.connections.for = { $entity_id } 개체의 저장된 연결 관계가 없습니다.

journal.cli.sol.entities.network.seen.range.seen = seen={ $first }..{ $last }

journal.cli.sol.entities.network.seen.seen = seen={ $day }

journal.cli.sol.entities.observation.error.couldn.t.read.the.moments = '{ $name }'의 저장된 순간을 읽지 못했습니다. 파일의 { $line_str }번째 줄이 올바르지 않습니다. 아무것도 변경하지 않았습니다.

journal.cli.sol.entities.observations.newest.moments.for.in.newest.first = { $quantity ->
   *[other] '{ $facet }' 패싯에 있는 '{ $name }'의 순간 { $total }개, 최신순:
}

journal.cli.sol.entities.observations.nothing.with.yet = { $resolved_name }의 순간이 아직 없습니다.

journal.cli.sol.entities.observations.oldest.moments.for.in.oldest.first = { $quantity ->
   *[other] '{ $facet }' 패싯에 있는 '{ $name }'의 순간 { $total }개, 오래된 순:
}

journal.cli.sol.entities.observations.partial.most.recent.showing.the.most.recent.of = '{ $name }'의 순간 { $total }개 중 가장 최근 { $shown }개를 표시합니다. 모두 보려면 { $option_all } 옵션을 추가하세요.

journal.cli.sol.entities.observations.partial.oldest.showing.the.oldest.of.moments = '{ $name }'의 순간 { $total }개 중 가장 오래된 { $shown }개를 표시합니다. 모두 보려면 { $option_all } 옵션을 추가하세요.

journal.cli.sol.entities.observe.added.added.moments.for.in = { $quantity ->
   *[other] 추가했습니다. '{ $facet }' 패싯에 있는 '{ $name }'의 순간 { $count }개.
}

journal.cli.sol.entities.observe.your.journal.already.holds.that = 내 저널에 '{ $resolved_name }'의 그 순간이 이미 있습니다. 아무것도 추가하지 않았습니다.

journal.cli.sol.entities.overview.all.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
   *[other] 네트워크 개요: 개체 { $entities }개, 연결선 { $edges }개:
}
}

journal.cli.sol.entities.overview.kinds = 종류: { $kinds }

journal.cli.sol.entities.overview.limited.network.overview.edges.across.entities = { $quantity ->
   *[other] { $entities_quantity ->
   *[other] 네트워크 개요: 개체 { $entities }개, 연결선 { $edges }개({ $shown }개 표시):
}
}

journal.cli.sol.entities.overview.no.recorded.connections.in.the = 연결선 색인에 저장된 연결 관계가 없습니다.

journal.cli.sol.entities.overview.type = type={ $entity_type }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.recorded = 합칠 후보를 저장함: { $source } -> { $target }

journal.cli.sol.entities.record.merge.candidate.merge.candidate.updated.status = 합칠 후보를 업데이트함: { $source } -> { $target } (상태: { $status })

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.member = 오류: 필수 옵션이 없습니다: { $option_member_id }

journal.cli.sol.entities.resolve.ambiguity.group.error.missing.required.option.revision = 오류: 필수 옵션이 없습니다: { $option_revision }

journal.cli.sol.entities.resolve.ambiguity.group.refusing.to.resolve.this.ambiguity = { $option_yes } 옵션 없이는 이 불확실한 일치 그룹을 확정하지 않습니다.

journal.cli.sol.entities.resolve.ambiguity.group.resolved.ambiguities.to = { $quantity ->
   *[other] 불확실한 일치 { $count }개를 { $entity_id } 개체로 확정했습니다.
}

journal.cli.sol.entities.resolve.ambiguity.refusing.to.resolve.this.ambiguity = { $option_yes } 옵션 없이는 이 불확실한 일치를 확정하지 않습니다.

journal.cli.sol.entities.resolve.ambiguity.resolved.to.at = { $ambiguity_id } 항목을 { $entity_id } 개체로 확정했습니다. 시각: { $resolved_at }.

journal.cli.sol.entities.resolve.day.error.day.is.required.pass = 오류: 날짜가 필요합니다(인수로 전달하거나 { $literal_sol_day } 값을 설정하세요).

journal.cli.sol.entities.resolve.error.error.entity.is.hidden = 오류: 개체 '{ $blocked_name }' 항목이 숨겨져 있습니다.

journal.cli.sol.entities.resolve.error.error.entity.not.found.did = 오류: 개체 '{ $entity }' 항목을 찾지 못했습니다. 비슷한 이름: { $names }

journal.cli.sol.entities.resolve.error.error.entity.not.found.in = 오류: '{ $facet }' 패싯에서 개체 '{ $entity }' 항목을 찾지 못했습니다.

journal.cli.sol.entities.resolve.facet.error.facet.is.required.pass = 오류: 패싯이 필요합니다(인수로 전달하거나 { $literal_sol_facet } 값을 설정하세요).

journal.cli.sol.entities.restore.review.error.missing.required.option.ambiguity = 오류: 필수 옵션이 없습니다: { $option_ambiguity_id }

journal.cli.sol.entities.restore.review.error.missing.required.option.facet = 오류: 필수 옵션이 없습니다: { $option_facet }

journal.cli.sol.entities.restore.review.error.missing.required.option.source = 오류: 필수 옵션이 없습니다: { $option_source_slug }

journal.cli.sol.entities.restore.review.error.missing.required.option.target = 오류: 필수 옵션이 없습니다: { $option_target_slug }

journal.cli.sol.entities.restore.review.error.target.must.be.ambiguity = 오류: { $literal_target } 값은 ambiguity 또는 merge_candidate 중 하나여야 합니다

journal.cli.sol.entities.restore.review.refusing.to.restore.review.item = { $option_yes } 옵션 없이는 검토 항목을 복원하지 않습니다.

journal.cli.sol.entities.restore.review.restored.review.item = 검토 항목 { $target } 복원을 마쳤습니다.

journal.cli.sol.entities.restore.version.refusing.to.restore.this.identity = { $option_yes } 옵션 없이는 이 식별 정보 버전을 복원하지 않습니다.

journal.cli.sol.entities.restore.version.restored.from.new.history.version = { $entity_id } 개체를 { $version_id } 버전에서 복원했습니다. 새 내역 버전: { $version }.

journal.cli.sol.entities.review.review.items.ambiguity.card.s = { $quantity ->
   *[other] { $ambiguities_quantity ->
   *[other] { $candidates_quantity ->
   *[other] 검토 항목: 불확실한 일치 카드 { $cards }개, 따로 둔 불확실한 일치 { $ambiguities }개, 따로 둔 합칠 후보 { $candidates }개.
}
}
}

journal.cli.sol.entities.search.activity.unreadable = 감지된 개체의 활동을 읽을 수 없습니다. `{ $command }` 명령을 실행하고, 보고된 항목을 복구한 다음 다시 시도하세요.

journal.cli.sol.entities.search.entities = { $quantity ->
   *[other] 개체 { $count }개:
}

journal.cli.sol.entities.search.facets = { $spacing_4 }패싯: { $facets }

journal.cli.sol.entities.search.index.busy = 색인이 진행 중인 동안에는 개체 검색을 사용할 수 없습니다. 색인이 끝나면 다시 시도하세요.

journal.cli.sol.entities.search.index.stale = 개체 검색 색인이 최신이 아닙니다. `{ $command }` 명령을 실행하고 다시 시도하세요.

journal.cli.sol.entities.search.index.unavailable = 개체 검색 색인을 사용할 수 없습니다. `{ $command }` 명령을 실행하고 다시 시도하세요.

journal.cli.sol.entities.sweep.review.completed.entity.review.sweep = 개체 검토 일괄 점검을 완료했습니다.

journal.cli.sol.entities.sweep.review.refusing.to.run.review.sweep = { $option_yes } 옵션 없이는 검토 일괄 점검을 실행하지 않습니다.

journal.cli.sol.entities.update.entity.updated = 개체 '{ $resolved_name }' 항목을 업데이트했습니다.

journal.cli.sol.entities.update.entity.updated.for = { $day } 날짜의 개체 '{ $entity }' 항목을 업데이트했습니다.

journal.cli.sol.health.activities.count = { $space_2 }{ $activities_count }: { $value }

journal.cli.sol.health.activities.user.edited = { $space_2 }{ $activities_user_edited }: { $value }

journal.cli.sol.health.activities.with.participation = { $space_2 }{ $activities_with_participation }: { $value }

journal.cli.sol.health.activities.with.story = { $space_2 }{ $activities_with_story }: { $value }

journal.cli.sol.health.argument.unexpected = 오류: 예기치 않은 인수 { $token }.

journal.cli.sol.health.backlog.days = { $days_quantity ->
   *[other] { $space_3 }{ $days }일에 걸쳐 있음
}

journal.cli.sol.health.backlog.days.incomplete = { $days_quantity ->
   *[other] { $space_3 }{ $days }일에 걸쳐 있음(상태 정보 불완전)
}

journal.cli.sol.health.backlog.media.days = { $media_quantity ->
   *[other] { $days_quantity ->
   *[other] { $space_2 }{ $days }일에 걸쳐 미디어 처리 대기 중인 구간 { $media }개
}
}

journal.cli.sol.health.backlog.media.days.incomplete = { $media_quantity ->
   *[other] { $days_quantity ->
   *[other] { $space_2 }{ $days }일에 걸쳐 미디어 처리 대기 중인 구간 최소 { $media }개(상태 정보 불완전)
}
}

journal.cli.sol.health.backlog.thinking.days = { $thinking_quantity ->
   *[other] { $days_quantity ->
   *[other] { $space_2 }{ $days }일에 걸쳐 생각 대기 중인 구간 { $thinking }개
}
}

journal.cli.sol.health.backlog.thinking.days.incomplete = { $thinking_quantity ->
   *[other] { $days_quantity ->
   *[other] { $space_2 }{ $days }일에 걸쳐 생각 대기 중인 구간 최소 { $thinking }개(상태 정보 불완전)
}
}

journal.cli.sol.health.backlog.thinking.media.days = { $thinking_quantity ->
   *[other] { $media_quantity ->
   *[other] { $days_quantity ->
   *[other] { $space_2 }{ $days }일에 걸쳐 생각 대기 중인 구간 { $thinking }개, 미디어 처리 대기 중인 구간 { $media }개
}
}
}

journal.cli.sol.health.backlog.thinking.media.days.incomplete = { $thinking_quantity ->
   *[other] { $media_quantity ->
   *[other] { $days_quantity ->
   *[other] { $space_2 }{ $days }일에 걸쳐 생각 대기 중인 구간 최소 { $thinking }개, 미디어 처리 대기 중인 구간 최소 { $media }개(상태 정보 불완전)
}
}
}

journal.cli.sol.health.backlog.unavailable = { $space_2 }구간 분석 상태를 확인할 수 없음

journal.cli.sol.health.consumer = 데이터를 쓰는 구성 요소의 신호

journal.cli.sol.health.coverage.ratio = { $space_2 }{ $coverage_ratio }: { $value }

journal.cli.sol.health.facets.silent.past.day = { $space_2 }{ $facets_silent_24h }: { $value }

journal.cli.sol.health.facets.with.recent.capture = { $space_2 }{ $facets_with_recent_capture }: { $value }

journal.cli.sol.health.hours.total = { $space_2 }{ $hours_total }: { $value }

journal.cli.sol.health.hours.with.capture = { $space_2 }{ $hours_with_capture }: { $value }

journal.cli.sol.health.index = { $space_2 }search_index: { $state } (오래됨 { $stale }, 없음 { $missing }, 원본 없음 { $orphaned }, 실패 { $failed })

journal.cli.sol.health.index.activity.at = { $space_2 }{ $index_activity_at }: { $value }

journal.cli.sol.health.intake = 수신

journal.cli.sol.health.last.segment.at = { $space_2 }{ $last_segment_at }: { $value }

journal.cli.sol.health.none = { $space_2 }없음

journal.cli.sol.health.notes = 참고 사항

journal.cli.sol.health.profile.entities.total = { $space_2 }{ $profile_entities_total }: { $value }

journal.cli.sol.health.range = 범위: { $start } -> { $end }

journal.cli.sol.health.silent = 새로 들어온 것이 없는 패싯 세부 정보

journal.cli.sol.health.synthesis = 종합

journal.cli.sol.health.talent.degraded.outputs.past.day = { $space_2 }{ $talent_degraded_outputs_24h }: { $value }

journal.cli.sol.health.talent.run.failures.past.day = { $space_2 }{ $talent_run_failures_24h }: { $value }

journal.cli.sol.help.apps = 앱({ $invocation }):

journal.cli.sol.help.authority = 기준 소스: { $path }

journal.cli.sol.help.command.activities.create = { $argv } 플래그 또는 { $stdin }의 { $json } 값으로 새 합성 활동 항목 만들기.

journal.cli.sol.help.command.activities.get = ID로 활동 항목 하나 가져오기.

journal.cli.sol.help.command.activities.list = 하루 또는 시작일과 종료일을 포함한 기간의 활동 항목 목록 표시.

journal.cli.sol.help.command.activities.mute = 활동 항목을 삭제하지 않고 숨기기.

journal.cli.sol.help.command.activities.unmute = 이전에 숨긴 활동 항목 복원.

journal.cli.sol.help.command.activities.update = { $argv } 플래그 또는 { $stdin }의 { $json } 패치를 활동 항목 하나에 적용.

journal.cli.sol.help.command.awareness.imports = 가져오기 추적 상태 읽기 또는 업데이트.

journal.cli.sol.help.command.awareness.log = 일일 상황 인식 로그에 항목 추가.

journal.cli.sol.help.command.awareness.log.read = 일일 상황 인식 로그에서 항목 읽기.

journal.cli.sol.help.command.awareness.status = 현재 상황 인식 상태 표시.

journal.cli.sol.help.command.body.day = 가져온 하루치 신체 데이터 표시.

journal.cli.sol.help.command.body.status = 가져온 신체 데이터의 상태 표시.

journal.cli.sol.help.command.body.window = 지정한 기간의 가져온 신체 정보 맥락 표시.

journal.cli.sol.help.command.entities.accept.merge.candidate = 저장된 합칠 후보 하나 미리보기 또는 수락.

journal.cli.sol.help.command.entities.aka = 연결된 개체에 별칭 추가.

journal.cli.sol.help.command.entities.ambiguities = 일치 여부가 불확실해 검토할 수 있는 개체 목록 표시.

journal.cli.sol.help.command.entities.attach = 개체를 패싯에 영구적으로 연결.

journal.cli.sol.help.command.entities.delete = 개체와 개체의 패싯 연결을 휴지통으로 옮기기. { $erase_flag } 옵션을 쓰면 바로 영구 삭제합니다. { $erase_flag } 옵션과 함께 { $from_backups_flag } 옵션을 쓰면 내 백업에서도 제거하고, { $not_from_backups_flag } 옵션을 쓰면 백업에는 남겨 둡니다. 둘 다 쓰지 않으면 휴지통 설정에 따릅니다.

journal.cli.sol.help.command.entities.detect = 하루 동안 패싯에서 감지된 개체 저장.

journal.cli.sol.help.command.entities.dismiss.merge.candidate = 저장된 합칠 후보 하나 무시.

journal.cli.sol.help.command.entities.entity.history = 지속되는 식별 정보 버전 표시(관계 내역이 아님).

journal.cli.sol.help.command.entities.history = 개체 한 쌍의 저장된 연결 근거 표시.

journal.cli.sol.help.command.entities.list = 패싯의 개체 목록 표시.

journal.cli.sol.help.command.entities.merge = 저널 개체 합치기 계획 또는 확정.

journal.cli.sol.help.command.entities.merge.candidates = 저장된 합칠 후보 목록 표시.

journal.cli.sol.help.command.entities.move = 개체를 한 패싯에서 다른 패싯으로 옮기기.

journal.cli.sol.help.command.entities.network = 개체와 한 단계로 직접 이어진 저장된 연결 관계 표시.

journal.cli.sol.help.command.entities.observations = 연결된 개체의 관찰값 목록 표시.

journal.cli.sol.help.command.entities.observe = 연결된 개체에 관찰값 추가.

journal.cli.sol.help.command.entities.overview = 저장된 연결 관계 전체의 개요 표시.

journal.cli.sol.help.command.entities.record.merge.candidate = 제안된 개체 합치기 저장(원래 이름 변형 -> 표준 대상).

journal.cli.sol.help.command.entities.resolve.ambiguity = 저장된 불확실한 일치 선택 하나 확정 또는 교체.

journal.cli.sol.help.command.entities.resolve.ambiguity.group = 한 개체 후보의 불확실한 일치 카드 그룹 확정.

journal.cli.sol.help.command.entities.restore.review = 따로 둔 검토 항목 하나 복원 또는 자동 선택 실행 취소.

journal.cli.sol.help.command.entities.restore.version = 일반 식별 정보 버전 하나 복원.

journal.cli.sol.help.command.entities.review = 그룹으로 묶은 개체 검토 카드와 따로 둔 항목의 목록 표시.

journal.cli.sol.help.command.entities.search = 텍스트, 유형, 패싯 또는 활동으로 개체 검색.

journal.cli.sol.help.command.entities.sweep.review = 개체 검토 정책 일괄 점검 실행.

journal.cli.sol.help.command.entities.update = 개체 설명 업데이트.

journal.cli.sol.help.command.facets.accept = 패싯 검토 후보 하나 수락.

journal.cli.sol.help.command.facets.dismiss = 패싯 검토 후보 하나 무시.

journal.cli.sol.help.command.facets.list.candidates = 저장된 패싯 검토 후보 목록 표시.

journal.cli.sol.help.command.health.for.range = 시작일과 종료일을 포함한 기간의 저널 데이터 신뢰 보고서 표시.

journal.cli.sol.help.command.health.full = 하루의 전체 저널 데이터 신뢰 보고서 표시.

journal.cli.sol.help.command.health.pipeline = { $pipeline_module } 모듈의 얇은 래퍼입니다. 저널 데이터 신뢰 점검에는 `{ $summary_verb }` / `{ $full_verb }` / `{ $for_range_verb }` 명령을 사용하세요.

journal.cli.sol.help.command.health.summary = 하루의 저널 데이터 신뢰 신호 요약.

journal.cli.sol.help.command.import.top.level = 저널을 통해 미디어 가져오기

journal.cli.sol.help.command.journal.agents = 하루에 사용할 수 있는 에이전트 결과물 목록 표시.

journal.cli.sol.help.command.journal.facet.create = 새 패싯 만들기.{ $line_break }{ $line_break }{ $consent_flag } 옵션은 소유자가 이 작업을 승인했다는 사실을 패싯의 감사 로그에 남깁니다.{ $line_break }에이전트는 자신이 제안한 변경을 소유자가 승인한 뒤에 이 옵션을 전달하며,{ $line_break }소유자가 직접 요청한 변경에는 전달하지 않습니다. 만들어지는 내용은 달라지지 않습니다.

journal.cli.sol.help.command.journal.facet.delete = 패싯과 그 안의 모든 항목을 휴지통으로 옮기기. 영구 삭제되기 전까지는 휴지통에서 복원할 수 있습니다.{ $line_break }{ $line_break }{ $yes_flag } 옵션이 필요하며, 없으면 명령이 거부됩니다. 모든 삭제는{ $line_break }소유자가 승인한 것으로 저널의 작업 기록에 남습니다. { $consent_flag } 옵션은 허용되지만{ $line_break }아무것도 바꾸지 않습니다.

journal.cli.sol.help.command.journal.facet.mute = 패싯 일시 중지(기본 목록에서 숨김).

journal.cli.sol.help.command.journal.facet.rename = 패싯 이름 바꾸기.{ $line_break }{ $line_break }{ $consent_flag } 옵션은 소유자가 이 작업을 승인했다는 사실을 패싯의 감사 로그에 남깁니다.{ $line_break }에이전트는 자신이 제안한 변경을 소유자가 승인한 뒤에 이 옵션을 전달하며,{ $line_break }소유자가 직접 요청한 변경에는 전달하지 않습니다. 이름 바꾸기 결과는 달라지지 않습니다.

journal.cli.sol.help.command.journal.facet.show = 패싯 요약 표시.

journal.cli.sol.help.command.journal.facet.unmute = 패싯 일시 중지 해제(기본 목록에 표시).

journal.cli.sol.help.command.journal.facet.update = 패싯 구성 업데이트.

journal.cli.sol.help.command.journal.facets = 패싯 목록 표시.

journal.cli.sol.help.command.journal.import = 가져오기 한 건의 전체 메타데이터 표시.

journal.cli.sol.help.command.journal.imports = 최근 가져오기 목록을 메타데이터와 함께 표시.

journal.cli.sol.help.command.journal.read = 에이전트 결과물의 전체 내용 읽기.

journal.cli.sol.help.command.journal.retention.config = 보존 구성 표시 또는 업데이트.

journal.cli.sol.help.command.journal.retention.list = 제거할 준비가 된 원본 미디어 목록 표시.

journal.cli.sol.help.command.journal.search = 저널 색인 검색.{ $line_break }{ $line_break }자연어 질문 대신 핵심 단어를 2~4개 사용하세요. { $example_terms } 같은{ $line_break }의문사는 이 키워드/{ $bm25 } 색인에서 잡음이 됩니다. 구문: 단어 중 하나라도{ $line_break }포함하려면 { $or_operator }, 정확한 문구는 따옴표, 앞부분 일치는 { $wildcard } 기호를 사용합니다.{ $line_break }{ $n_flag }/{ $limit_flag } 옵션은 하루당 최대 결과 수입니다. 결과는 날짜별로 묶어{ $line_break }최신순으로 한 페이지에 최대 20일까지 표시합니다. { $offset_flag } 옵션은 날짜를 건너뜁니다.{ $line_break }{ $d_flag }/{ $day_flag } 옵션은 정확히 하루만 지정하며 { $day_from_flag } 또는 { $day_to_flag } 옵션과 함께{ $line_break }사용할 수 없습니다. 저널 전체에서 다른 필터(패싯, 에이전트, 스트림, 시간대) 안에{ $line_break }모든 단어와 일치하는 결과가 없으면 응답에 { $relaxed } 표시가 붙고, 그 결과는{ $line_break }일치도가 낮습니다. 이 판단은 날짜 필터보다 먼저 이루어지므로, 어떤 날짜나{ $line_break }기간의 결과가 비어 있어도 그 기간에 해당 단어가 전혀 나오지 않는다는{ $line_break }뜻은 아닙니다. 범위를 넓히려면 단어를 줄이고, 다음으로 { $or_operator }, 그다음{ $line_break }{ $wildcard } 기호를 사용하세요. 출력은 항상 { $json } 형식이므로 { $json_flag } 옵션을 써도 달라지지 않습니다.{ $line_break }결과 하나를 마지막으로 색인된 상태로 읽으려면 `{ $command }` 명령을 사용하세요. 같은 결과에서 세 필드를 모두 복사하고, 표시용 ID를 파일 경로로 사용하지 마세요.

journal.cli.sol.help.command.journal.storage.summary = 저널 저장 공간 요약 표시.

journal.cli.sol.help.command.link.authorized.clients = 승인된 모든 클라이언트 인증서 목록 표시: 지문, 레이블, 마지막으로 확인된 시각(단순 목록).

journal.cli.sol.help.command.link.confirm = 표식 확인을 기다리는 연결에서 저널의 표식 확인

journal.cli.sol.help.command.link.join = 짧은 코드나 페어링 링크로 { $solstone }에 참여

journal.cli.sol.help.command.link.list = 페어링된 모든 기기와 마지막으로 확인된 시각 출력.

journal.cli.sol.help.command.link.local.network.close = 내 네트워크의 기기에 내 저널 닫기.

journal.cli.sol.help.command.link.local.network.open = 내 네트워크의 기기에 내 저널 열기.

journal.cli.sol.help.command.link.local.network.status = 내 저널이 내 네트워크의 기기에 열려 있는지 표시.

journal.cli.sol.help.command.link.observer.pause = 페어링된 기기 일시 중지(아직 사용할 수 없음).

journal.cli.sol.help.command.link.open = 제공 중인 저널을 브라우저에서 열기

journal.cli.sol.help.command.link.pair = 페어링 링크 시작, 참여에 필요한 자격 증명 출력, 원하면 대기.

journal.cli.sol.help.command.link.private.link.disable = 비공개 네트워크 끄기.

journal.cli.sol.help.command.link.private.link.setup = 비공개 네트워크 설정.

journal.cli.sol.help.command.link.private.link.status = 비공개 네트워크 상태 표시.

journal.cli.sol.help.command.link.serve = 로컬 연결 브리지로 페어링된 저널 제공

journal.cli.sol.help.command.link.set.label = 페어링된 기기에 소유자가 붙인 레이블 설정 또는 지우기.

journal.cli.sol.help.command.link.status = 등록, { $listen_ws } 상태, 활성 터널 수, 릴레이 엔드포인트 보고.

journal.cli.sol.help.command.link.top.level.status = 연결 상태와 확인된 원격 저널 버전 표시

journal.cli.sol.help.command.link.unpair = 페어링된 기기의 접근 권한 철회. 그 기기가 다음에 다시 연결하려 하면 { $tls } 핸드셰이크에서 실패합니다.

journal.cli.sol.help.command.moved.navigate = `{ $command }` 명령으로 옮겼습니다.

journal.cli.sol.help.command.settings.convey.status = { $convey } 네트워크와 대시보드 URL의 상태 표시.

journal.cli.sol.help.command.settings.identity.set = 저널 소유자의 신원 업데이트.

journal.cli.sol.help.command.settings.identity.show = 저널 신원 구성 표시.

journal.cli.sol.help.command.settings.keys.clear = 저널 구성에서 API 키 지우기.

journal.cli.sol.help.command.settings.keys.set = 저널 구성에 API 키 설정.

journal.cli.sol.help.command.settings.keys.show = 구성된 API 키의 상태 표시.

journal.cli.sol.help.command.settings.keys.validate = 구성된 모든 API 키의 유효성 검사. 기본적으로 검사 결과는 저장하지 않습니다.

journal.cli.sol.help.command.settings.processing.set = 나중에 처리하기 모드와 남은 작업을 비우는 시간 설정.

journal.cli.sol.help.command.settings.processing.show = 적용 중인 나중에 처리하기 설정 표시.

journal.cli.sol.help.command.settings.show = 저널 설정 요약 표시.

journal.cli.sol.help.command.settings.transcribe.set.backend = 전사 백엔드 설정.

journal.cli.sol.help.command.settings.transcribe.show = 전사 백엔드 구성 표시.

journal.cli.sol.help.command.speakers.attribute.segment = 구간 하나에서 화자 지정(1~3단계) 실행.{ $line_break }{ $line_break }소유자 목소리 감지, 구조 휴리스틱, 음향 성문 일치를 사용해{ $line_break }각 문장을 분류합니다. 선택에 따라 { $labels_file } 파일을 쓰고{ $line_break }신뢰도가 높은 성문을 쌓습니다.

journal.cli.sol.help.command.speakers.backfill = 임베딩이 있는 모든 구간에서 화자 지정 실행.{ $line_break }{ $line_break }성문을 점차 쌓을 수 있도록 가장 오래된 구간부터 처리합니다.{ $line_break }{ $labels_file } 파일이 이미 있는 구간은 건너뜁니다(다시 실행해도 안전함).

journal.cli.sol.help.command.speakers.backfill.last.seen = 기존 성문 메타데이터 행에 { $last_seen_field } 값 채우기.

journal.cli.sol.help.command.speakers.backfill.resume = 중단되거나 실패한 지난 화자 지정 채우기 작업 이어서 하기.

journal.cli.sol.help.command.speakers.backfill.status = 지난 화자 지정 채우기 작업의 상태 표시.

journal.cli.sol.help.command.speakers.bootstrap = 화자가 한 명뿐인 구간에서 성문의 초기 구성 만들기.{ $line_break }{ $line_break }저널 전체에서 { $speakers_file } 파일에 화자가 정확히 한 명만 있는{ $line_break }구간을 찾습니다. 이런 구간에서는 소유자가 아닌 임베딩이 모두 그 화자의 것입니다.{ $line_break }소유자 중심점으로 소유자를 제외한 다음{ $line_break }성문으로 저장합니다.

journal.cli.sol.help.command.speakers.build.from.tags = 유효성이 확인된 직접 붙인 소유자 태그로 소유자 목소리 중심점 만들기.

journal.cli.sol.help.command.speakers.confirm.owner = 브라우저에서 소유자 목소리 후보 확인.{ $line_break }{ $line_break }네이티브 { $confirm_verb } 명령은 중심점을 저장하지 않습니다. 브라우저의 { $speakers_page } 페이지에서 후보를 검토하고 확인하세요.

journal.cli.sol.help.command.speakers.correct = 화자 지정 하나를 바로 수정.

journal.cli.sol.help.command.speakers.day.segments = 하루의 화자 검토 구간 목록 표시.

journal.cli.sol.help.command.speakers.detect = 소유자 목소리 후보 감지 실행.

journal.cli.sol.help.command.speakers.discover = 여러 구간에서 되풀이해 나오는 알 수 없는 화자 찾기.

journal.cli.sol.help.command.speakers.dismiss.cluster = 현재 발견된 묶음 하나를 무시해 목록에서 제외.

journal.cli.sol.help.command.speakers.dismissals = 합쳐진 화자 묶음 무시 내역의 목록 표시.

journal.cli.sol.help.command.speakers.identify = 발견된 알 수 없는 화자 묶음이 누구인지 지정.

journal.cli.sol.help.command.speakers.identify.operation = 민감한 내용을 가린 화자 식별 작업 하나 표시.

journal.cli.sol.help.command.speakers.identify.operations = 민감한 내용을 가린 화자 식별 작업 목록 표시.

journal.cli.sol.help.command.speakers.identify.undo = 확정된 화자 식별 작업 실행 취소.

journal.cli.sol.help.command.speakers.keep.separate.list = 합쳐진 화자 합치지 않기 지정의 목록 표시.

journal.cli.sol.help.command.speakers.link.import = 가져온 참여자 이름을 기존 개체의 별칭으로 연결.

journal.cli.sol.help.command.speakers.merge.names = 화자 이름 변형을 표준 개체에 합치기.

journal.cli.sol.help.command.speakers.owner.ready = 소유자 목소리 감지를 표시할 준비가 되었는지 확인.

journal.cli.sol.help.command.speakers.presence = 발견된 알 수 없는 목소리 묶음의 주변에 누가 있었는지 표시.

journal.cli.sol.help.command.speakers.propagate.correction = 정해진 범위에 수정을 전파하는 작업 미리보기 또는 적용.{ $line_break }{ $line_break }되돌리려면 같은 명령에서 두 화자 ID를 서로 바꿔 사용하세요.

journal.cli.sol.help.command.speakers.rebuild.owner = 현재 직접 붙인 소유자 태그로 소유자 목소리 중심점 다시 만들기.

journal.cli.sol.help.command.speakers.reject.owner = 표시된 세대의 소유자 목소리 후보 거부.

journal.cli.sol.help.command.speakers.repair = { $person_type } 유형이 아닌 화자가 섞인 것을 다시 학습하지 않고 복구.{ $line_break }{ $line_break }신원과 성문을 살펴보고, { $person_type } 유형이 아닌 화자가 섞인 성문을 제거하고,{ $line_break }현재 상태에서 새로 화자를 지정해 구간의 이름표를 업데이트합니다.

journal.cli.sol.help.command.speakers.repair.resume = 중단되거나 실패한 화자 복구 작업 이어서 하기.

journal.cli.sol.help.command.speakers.repair.status = 화자 복구 작업의 상태 표시.

journal.cli.sol.help.command.speakers.resolve.names = 성문 유사도를 사용해 화자 이름 변형 정리.{ $line_break }{ $line_break }모든 개체의 성문 중심점을 서로 비교합니다. 코사인 유사도가{ $line_break }0.90보다 큰 쌍은 같은 사람으로 표시합니다. 모호하지 않은 변형{ $line_break }(짧은 이름이 전체 이름의 첫 단어인 경우)은 짧은 이름을{ $line_break }표준 개체의 별칭으로 추가해 자동으로 합칩니다.

journal.cli.sol.help.command.speakers.seed.from.imports = 화자가 지정된 전사문이 있는 가져온 구간으로 성문의 바탕 만들기.{ $line_break }{ $line_break }가져오기 스트림에서 { $transcript_file } 파일(화자 이름표 포함)과{ $line_break }오디오 임베딩이 모두 있는 구간을 찾습니다. 시간 정렬로{ $line_break }각 임베딩을 화자에 대응시키고, 화자를 기존 개체와 맞춘 다음,{ $line_break }소유자 목소리가 섞이지 않게 막으면서 임베딩을 성문으로 저장합니다.

journal.cli.sol.help.command.speakers.sentences = 화자 검토 소스 하나의 문장 ID 목록 표시.

journal.cli.sol.help.command.speakers.status = 화자 하위 시스템의 상태를 { $json } 형식으로 표시.

journal.cli.sol.help.command.speakers.suggest = 화자를 다듬을 만한 항목 제안.

journal.cli.sol.help.command.speakers.tag.owner = 문장 하나에 소유자 목소리 태그 붙이기.

journal.cli.sol.help.command.speakers.wipe = 저널의 모든 화자 목소리 파일을 휴지통으로 옮기기.{ $line_break }{ $line_break }{ $commit_flag } 옵션이 없으면 옮길 항목의 보고서만 출력합니다.{ $line_break }{ $commit_flag } 옵션을 쓰면 구간 임베딩 NPZ 파일, 화자 이름표와 수정,{ $line_break }개체별 성문, 소유자 중심점, 소유자 후보 스냅샷,{ $line_break }후보 모음을 휴지통으로 옮기며, 영구 삭제되기 전까지{ $line_break }휴지통에서 복원할 수 있습니다. { $erase_flag } 옵션을 쓰면 대신 바로 영구 삭제합니다.{ $line_break }{ $line_break }{ $erase_flag } 옵션과 함께 { $from_backups_flag } 옵션을 쓰면 내 백업에서도 제거하고,{ $line_break }{ $not_from_backups_flag } 옵션을 쓰면 백업에는 남겨 둡니다. 둘 다 쓰지 않으면{ $line_break }휴지통 설정에 따릅니다.

journal.cli.sol.help.command.status.top.level = 저널 네트워크 상태 표시.

journal.cli.sol.help.command.thinking.clear.local.endpoint = 직접 준비한 로컬 제공업체의 엔드포인트 지우기.

journal.cli.sol.help.command.thinking.confidential.disable = 기밀 컴퓨팅 끄기.

journal.cli.sol.help.command.thinking.confidential.enable = 기밀 컴퓨팅 켜기.

journal.cli.sol.help.command.thinking.confidential.recheck = 기밀 컴퓨팅 다시 확인.

journal.cli.sol.help.command.thinking.confidential.status = 기밀 컴퓨팅 상태 표시.

journal.cli.sol.help.command.thinking.keys.clear = 저널 구성에서 AI 키 지우기.

journal.cli.sol.help.command.thinking.keys.set = 저널 구성에 AI 키 설정.

journal.cli.sol.help.command.thinking.keys.show = 구성된 AI 키의 상태 표시.

journal.cli.sol.help.command.thinking.keys.validate = 구성된 AI 키의 유효성 검사.

journal.cli.sol.help.command.thinking.local.availability = 로컬 모델을 사용할 수 있는지 표시.

journal.cli.sol.help.command.thinking.local.bootstrap = 로컬 모델 초기 설정 시작.

journal.cli.sol.help.command.thinking.local.bootstrap.cancel = 로컬 모델 초기 설정 취소.

journal.cli.sol.help.command.thinking.local.bootstrap.status = 로컬 초기 설정 상태 표시.

journal.cli.sol.help.command.thinking.local.models = 로컬 모델 목록 표시.

journal.cli.sol.help.command.thinking.local.readiness = 로컬 제공업체의 준비 상태 표시.

journal.cli.sol.help.command.thinking.local.status = 로컬 제공업체의 상태 표시.

journal.cli.sol.help.command.thinking.providers.set.active = 모든 생각에 사용할 제공업체와 모델 설정.

journal.cli.sol.help.command.thinking.providers.show = 제공업체 구성 표시.

journal.cli.sol.help.command.thinking.set.local.endpoint = 직접 준비한 로컬 제공업체의 엔드포인트 설정.

journal.cli.sol.help.command.transcripts.read = 하루, 구간 또는 시간 범위의 전사 내용 읽기.

journal.cli.sol.help.command.transcripts.scan = 하루 중 전사문이 있는 시간 범위의 목록 표시.

journal.cli.sol.help.command.transcripts.segments = 하루의 구간 목록 표시.

journal.cli.sol.help.command.transcripts.speakers = 전사 구간 하나의 화자 수정 행 목록 표시.

journal.cli.sol.help.command.transcripts.stats = 한 달 동안 전사문이 있는 날짜별 개수 표시.

journal.cli.sol.help.command.usage = 사용법: { $syntax }

journal.cli.sol.help.computer = 이 컴퓨터

journal.cli.sol.help.desc.about = 버전 및 저널 빌드 정보 표시

journal.cli.sol.help.desc.call = 저널 앱 { $api_term } 호출(스크립트 및 관리용)

journal.cli.sol.help.desc.import = 파일이나 압축 파일을 내 저널로 가져오기

journal.cli.sol.help.desc.journal = 이 컴퓨터의 저널을 시작, 중지, 열기 또는 살펴보기

journal.cli.sol.help.desc.link = 이 컴퓨터를 다른 컴퓨터의 저널에 기기로 페어링

journal.cli.sol.help.desc.mcp = 코딩 에이전트({ $claude_code }, { $codex }, { $gemini_cli })를 내 저널에 연결

journal.cli.sol.help.desc.skills = 로컬 코딩 에이전트 스킬 파일 관리

journal.cli.sol.help.desc.status = 저널 네트워크 및 페어링 상태 표시

journal.cli.sol.help.desc.update = { $solstone_name } 업데이트 확인 및 설치

journal.cli.sol.help.journal = 내 저널

journal.cli.sol.help.operation = 작업: { $operation }

journal.cli.sol.help.parameter = { $shape ->
    *[count] { $syntax } [횟수]
    [multiple] { $syntax } [여러 번 지정 가능]
    [multiple_count] { $syntax } [여러 번 지정 가능, 횟수]
    [required] { $syntax } [필수]
    [required_count] { $syntax } [필수, 횟수]
    [required_multiple] { $syntax } [필수, 여러 번 지정 가능]
    [required_multiple_count] { $syntax } [필수, 여러 번 지정 가능, 횟수]
    }

journal.cli.sol.help.parameter.default = { $shape ->
    *[plain] { $syntax } [기본값: { $default_value }]
    [count] { $syntax } [기본값: { $default_value }, 횟수]
    [multiple] { $syntax } [기본값: { $default_value }, 여러 번 지정 가능]
    [multiple_count] { $syntax } [기본값: { $default_value }, 여러 번 지정 가능, 횟수]
    [required] { $syntax } [필수, 기본값: { $default_value }]
    [required_count] { $syntax } [필수, 기본값: { $default_value }, 횟수]
    [required_multiple] { $syntax } [필수, 기본값: { $default_value }, 여러 번 지정 가능]
    [required_multiple_count] { $syntax } [필수, 기본값: { $default_value }, 여러 번 지정 가능, 횟수]
    }

journal.cli.sol.help.parameter.default.flag = { $shape ->
    *[plain] { $syntax } [기본값: { $default_value }, 플래그 값: { $flag_value }]
    [count] { $syntax } [기본값: { $default_value }, 플래그 값: { $flag_value }, 횟수]
    [multiple] { $syntax } [기본값: { $default_value }, 플래그 값: { $flag_value }, 여러 번 지정 가능]
    [multiple_count] { $syntax } [기본값: { $default_value }, 플래그 값: { $flag_value }, 여러 번 지정 가능, 횟수]
    [required] { $syntax } [필수, 기본값: { $default_value }, 플래그 값: { $flag_value }]
    [required_count] { $syntax } [필수, 기본값: { $default_value }, 플래그 값: { $flag_value }, 횟수]
    [required_multiple] { $syntax } [필수, 기본값: { $default_value }, 플래그 값: { $flag_value }, 여러 번 지정 가능]
    [required_multiple_count] { $syntax } [필수, 기본값: { $default_value }, 플래그 값: { $flag_value }, 여러 번 지정 가능, 횟수]
    }

journal.cli.sol.help.parameter.flag = { $shape ->
    *[plain] { $syntax } [플래그 값: { $flag_value }]
    [count] { $syntax } [플래그 값: { $flag_value }, 횟수]
    [multiple] { $syntax } [플래그 값: { $flag_value }, 여러 번 지정 가능]
    [multiple_count] { $syntax } [플래그 값: { $flag_value }, 여러 번 지정 가능, 횟수]
    [required] { $syntax } [필수, 플래그 값: { $flag_value }]
    [required_count] { $syntax } [필수, 플래그 값: { $flag_value }, 횟수]
    [required_multiple] { $syntax } [필수, 플래그 값: { $flag_value }, 여러 번 지정 가능]
    [required_multiple_count] { $syntax } [필수, 플래그 값: { $flag_value }, 여러 번 지정 가능, 횟수]
    }

journal.cli.sol.help.section.arguments = 인수:

journal.cli.sol.help.section.commands = 명령:

journal.cli.sol.help.section.options = 옵션:

journal.cli.sol.help.title = { $solstone_name } - 명령줄에서 만나는 내 저널

journal.cli.sol.help.tools = 도구

journal.cli.sol.import.already.started = 이미 시작됨{ $line_break }

journal.cli.sol.import.argument.media = 다음 인수가 필요합니다: media

journal.cli.sol.import.argument.unexpected = 예기치 않은 인수: { $arguments }

journal.cli.sol.import.argument.unknown = 인식할 수 없는 인수: { $token }

journal.cli.sol.import.duplicate.entries = { $entries_quantity ->
   *[other] { $solstone_import }: { $date }에 이미 가져왔습니다(항목 { $entries }개). 건너뜁니다
}

journal.cli.sol.import.duplicate.entries.literal = { $solstone_import }: { $date }에 이미 가져왔습니다(항목 { $entries }개). 건너뜁니다{ $line_break }

journal.cli.sol.import.duplicate.entries.literal.unknown = { $solstone_import }: 알 수 없는 날짜에 이미 가져왔습니다(항목 { $entries }개). 건너뜁니다{ $line_break }

journal.cli.sol.import.duplicate.entries.unknown = { $entries_quantity ->
   *[other] { $solstone_import }: 알 수 없는 날짜에 이미 가져왔습니다(항목 { $entries }개). 건너뜁니다
}

journal.cli.sol.import.duplicate.imported = { $solstone_import }: { $date }에 이미 가져왔습니다. 건너뜁니다{ $line_break }

journal.cli.sol.import.duplicate.imported.unknown = { $solstone_import }: 알 수 없는 날짜에 이미 가져왔습니다. 건너뜁니다{ $line_break }

journal.cli.sol.import.duplicate.skipping = { $solstone_import }: 중복된 가져오기입니다. 건너뜁니다{ $line_break }

journal.cli.sol.import.duplicate.staged = { $solstone_import }: 이미 { $import_id } 항목으로 처리 대기 중입니다. 건너뜁니다{ $line_break }

journal.cli.sol.import.duplicate.staged.unknown = { $solstone_import }: 이미 알 수 없는 항목으로 처리 대기 중입니다. 건너뜁니다{ $line_break }

journal.cli.sol.import.help = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }저널을 통해 미디어 가져오기{ $line_break }

journal.cli.sol.import.host.option = `{ $option }` 옵션은 내 저널이 있는 기기에서 `{ $solstone_journal_importer }` 명령으로만 사용할 수 있습니다.

journal.cli.sol.import.journal.unreachable = { $solstone_import }: 저널에 연결하지 못했습니다. '{ $solstone_journal_up }' 명령으로 저널을 시작한 다음 다시 시도하세요.{ $line_break }

journal.cli.sol.import.notice.failed = 가져온 날짜 안내를 표시하지 못했습니다: { $error }

journal.cli.sol.import.queued = 처리를 대기열에 넣음{ $line_break }

journal.cli.sol.import.response.malformed = { $solstone_import }: 저널의 응답을 읽지 못했습니다{ $line_break }

journal.cli.sol.import.size.failed = 가져온 크기를 표시하지 못했습니다: { $error }

journal.cli.sol.import.size.skipped = { $skipped }개 건너뜀{ $line_break }

journal.cli.sol.import.size.total = { $recordings_quantity ->
   *[other] { $days_quantity ->
   *[other] { $days }일에 걸친 녹음·녹화 { $recordings }개
}
}

journal.cli.sol.import.stage.failed = { $solstone_import }: 가져오기를 준비하지 못했습니다: { $error }{ $line_break }

journal.cli.sol.import.staged.failed = { $solstone_import }: { $staged_path } 파일을 준비했지만 처리를 대기열에 넣지 못했습니다: { $error }{ $line_break }

journal.cli.sol.import.staged.malformed = { $solstone_import }: { $staged_path } 파일을 준비했지만 처리를 대기열에 넣지 못했습니다: 저널의 응답을 읽지 못했습니다{ $line_break }

journal.cli.sol.import.staged.path = 준비됨: { $path }{ $line_break }

journal.cli.sol.import.staged.timestamp = 타임스탬프 { $timestamp }{ $line_break }

journal.cli.sol.import.staged.unreachable = { $solstone_import }: { $staged_path } 파일을 준비했지만 처리를 대기열에 넣지 못했습니다: 저널에 연결하지 못했습니다{ $line_break }

journal.cli.sol.import.task.queued = 처리 작업 { $task_id } 항목을 대기열에 넣음{ $line_break }

journal.cli.sol.import.task.started = 작업 { $task_id } 항목으로 이미 시작됨{ $line_break }

journal.cli.sol.import.usage.error = usage: { $solstone_import_h_timestamp_ti }{ $line_break }{ $line_break }저널을 통해 미디어 가져오기{ $line_break }{ $solstone_import }: 오류: { $error }{ $line_break }

journal.cli.sol.journal.facet.delete.yes = 오류: 패싯을 삭제하려면 { $yes } 옵션이 필요합니다.

journal.cli.sol.launcher.cycle.mac = { $solstone_name }: 네이티브 실행 프로그램의 심볼릭 링크 순환이 감지되었습니다. 저널 앱을 다시 설치하세요.

journal.cli.sol.launcher.cycle.unix = { $solstone_name }: 네이티브 실행 프로그램의 심볼릭 링크 순환이 감지되었습니다. { $solstone_name } 및 { $sibling } 항목을 다시 설치하세요.

journal.cli.sol.launcher.dangling.mac = { $solstone_name }: 네이티브 실행 프로그램의 심볼릭 링크 대상이 없습니다: { $path }. 저널 앱을 다시 설치하세요.

journal.cli.sol.launcher.dangling.unix = { $solstone_name }: 네이티브 실행 프로그램의 심볼릭 링크 대상이 없습니다: { $path }. { $solstone_name } 및 { $sibling } 항목을 다시 설치하세요.

journal.cli.sol.launcher.executable.mac = { $solstone_name }: 함께 있어야 할 네이티브 { $sibling } 프로그램 파일을 실행할 수 없습니다: { $path }. 저널 앱을 다시 설치하세요.

journal.cli.sol.launcher.executable.unix = { $solstone_name }: 함께 있어야 할 네이티브 { $sibling } 프로그램 파일을 실행할 수 없습니다: { $path }. { $solstone_name } 및 { $sibling } 항목을 다시 설치하세요.

journal.cli.sol.launcher.missing.mac = { $solstone_name }: 함께 있어야 할 네이티브 { $sibling } 프로그램 파일이 없습니다: { $path }. 저널 앱을 다시 설치하세요.

journal.cli.sol.launcher.missing.unix = { $solstone_name }: 함께 있어야 할 네이티브 { $sibling } 프로그램 파일이 없습니다: { $path }. { $solstone_name } 및 { $sibling } 항목을 다시 설치하세요.

journal.cli.sol.link.argument.expected = 인수 { $option }: 인수 하나가 필요합니다

journal.cli.sol.link.argument.unrecognized = 인식할 수 없는 인수: { $unknown }

journal.cli.sol.link.bundle.chain.empty = { $chain_pem } 파일에 인증서가 없습니다

journal.cli.sol.link.bundle.chain.incomplete = { $chain_pem } 파일에 불완전한 인증서가 있습니다

journal.cli.sol.link.bundle.endpoint.ip = { $lan } 엔드포인트에 ip 값이 없습니다

journal.cli.sol.link.bundle.endpoint.port = { $lan } 엔드포인트의 포트가 잘못되었습니다

journal.cli.sol.link.bundle.endpoints.list = { $peer_json } 파일의 { $local_endpoints } 값은 목록이어야 합니다

journal.cli.sol.link.bundle.endpoints.objects = { $peer_json } 파일의 { $local_endpoints } 항목은 객체여야 합니다

journal.cli.sol.link.bundle.exists = 자격 증명 경로가 이미 있습니다: { $path }. 다시 페어링하는 중이라면 제거하고 다시 실행하세요.

journal.cli.sol.link.bundle.exists.spent = 자격 증명 경로가 이미 있습니다: { $path }. 이제 이 페어링 코드는 이미 사용되었습니다. 경로를 제거하고 새 코드를 생성한 다음 다시 실행하세요.

journal.cli.sol.link.bundle.files.incomplete = 자격 증명 번들의 파일이 모두 있지 않습니다

journal.cli.sol.link.bundle.files.missing = { $pl } 번들 파일이 없습니다: { $paths }

journal.cli.sol.link.bundle.home.missing = 이 기기의 페어링 자격 증명을 보관할 홈 디렉터리를 확인하지 못했습니다.

journal.cli.sol.link.bundle.invalid = 레이블 '{ $label }'의 연결 번들이 잘못되었습니다({ $path }): { $error }. `{ $solstone_link_join }` 명령을 실행해 이 기기를 페어링하세요.

journal.cli.sol.link.bundle.multiple = 연결 번들이 여러 개 있습니다: { $labels }. { $label } 옵션으로 하나를 선택하세요.

journal.cli.sol.link.bundle.none = { $path } 아래에서 연결 번들을 찾지 못했습니다. `{ $solstone_link_join }` 명령을 실행해 이 기기를 페어링하세요.

journal.cli.sol.link.bundle.path.missing = { $pl } 번들을 찾지 못했습니다: { $path }

journal.cli.sol.link.bundle.peer.invalid = { $path }의 { $peer_json } 파일이 잘못되었습니다: { $error }

journal.cli.sol.link.confirm.done = 내 저널의 표식은 이미 확인되었습니다. 할 일이 없습니다.{ $line_break }

journal.cli.sol.link.confirm.error = { $solstone_link_confirm }: 오류: { $error }{ $line_break }

journal.cli.sol.link.confirm.help = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $line_break }표식 확인을 기다리는 연결에서 저널의 표식 확인.{ $line_break }{ $line_break }옵션:{ $line_break }{ $h_help }{ $space_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $label_label }{ $space_2 }연결 번들 레이블(기본값: 페어링된 유일한 연결){ $line_break }{ $mark_mark }{ $space_4 }내 저널의 네트워크 화면에 표시되는 표식의 두 단어.{ $line_break }{ $space_17 }물어볼 터미널이 없을 때 필요합니다.{ $line_break }

journal.cli.sol.link.confirm.success = 페어링되었습니다.{ $line_break }

journal.cli.sol.link.confirm.usage.error = usage: { $solstone_link_confirm_h_label_ }{ $line_break }{ $solstone_link_confirm }: 오류: { $error }{ $line_break }

journal.cli.sol.link.held = 내 저널의 표식을 직접 확인하기를 기다리는 중입니다. 확인하기 전까지는 대기 중인 것이 하나도 내 저널에 들어가지 않습니다.{ $line_break }준비되면 다음 명령을 실행하세요: { $solstone_link_confirm } { $label_1 } { $label }{ $line_break }

journal.cli.sol.link.join.code.insecure = 이 링크는 HTTPS를 사용하지 않는 릴레이 주소를 사용합니다. 내 저널에서 새 페어링 링크를 받으세요.

journal.cli.sol.link.join.code.invalid = 페어링 코드가 허용되는 형식과 일치하지 않습니다. '{ $solstone_call_link_pair }' 명령에서 얻은 { $https_go_solstone_app_p }... 형식의 페어링 링크를 사용하세요.

journal.cli.sol.link.join.code.malformed = 페어링 링크의 형식이 잘못되었습니다. 페어링 출력에 있는 { $https_go_solstone_app_p }... 값 전체를 사용하세요.

journal.cli.sol.link.join.code.nonlocal = 페어링 링크가 가리키는 주소가 이 참여 프로그램이 연결하는 로컬 네트워크 밖에 있습니다.

journal.cli.sol.link.join.help = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $line_break }옵션:{ $line_break }{ $h_help }{ $space_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $home_home }{ $space_4 }수신 쪽 기본 { $url }{ $line_break }{ $code_code }{ $space_4 }페어링 링크 { $url }{ $line_break }{ $as_as_role }{ $space_3 }참여할 때 사용할 태그(선택 사항){ $line_break }{ $label_label }{ $space_2 }로컬 자격 증명 레이블(기본값: 이 컴퓨터의 호스트 이름){ $line_break }{ $mark_mark }{ $space_4 }내 저널의 네트워크 화면에 표시되는 표식의 두 단어.{ $line_break }{ $space_17 }물어볼 터미널이 없을 때 필요합니다.{ $line_break }

journal.cli.sol.link.join.invalid.role = 잘못된 역할입니다. 다음 중 하나여야 합니다: { $phone }, { $observer }{ $line_break }

journal.cli.sol.link.join.lock.error = { $solstone_link_join }: 오류: { $err }{ $line_break }

journal.cli.sol.link.join.paired = 페어링되었습니다.{ $line_break }자격 증명: { $path }{ $line_break }

journal.cli.sol.link.join.pairing.unavailable = 연결 페어링 지점을 사용할 수 없습니다.{ $line_break }

journal.cli.sol.link.join.required.code = 다음 인수가 필요합니다: { $code }

journal.cli.sol.link.join.response.large = 페어링 응답의 { $local_endpoints } 값이 너무 큽니다.{ $line_break }

journal.cli.sol.link.join.scope = { $join } 및 { $confirm } 명령은 이전 방식의 연결만 사용합니다. 내 저널에서 이전 앱용 페어링 링크를 받아 사용하세요.

journal.cli.backup.offload.restore.storage.elsewhere = 내 저널이 { $dates }의 일부 녹음·녹화를 이전 저장소에 백업했습니다. 그 저장소를 그대로 두세요. 그 저장소로 다시 전환할 수 있으면 거기에서 이 녹음·녹화의 복원을 시도할 수 있습니다.

journal.cli.backup.offload.restore.storage.unknown = { $dates }의 일부 녹음·녹화가 어느 백업에 있는지 내 저널이 알 수 없습니다. 어느 백업인지 확인할 때까지 이전 백업 저장소를 모두 그대로 두세요.

journal.cli.backup.offload.restore.storage.skipped = 내 저널이 이전 저장소에 백업한 일부 녹음·녹화가 복원되지 않았습니다.

journal.cli.sol.link.join.target.host = 페어링 링크 대상에 호스트가 없습니다.

journal.cli.sol.link.join.target.port = 페어링 링크 대상에 명시된 포트가 없습니다.

journal.cli.sol.link.join.usage.error = usage: { $solstone_link_join_h_home_home }{ $line_break }{ $label_label_mark_mark }{ $line_break }{ $solstone_link_join }: 오류: { $error }{ $line_break }

journal.cli.sol.link.label.character = { $label } 값에는 문자, 숫자, '-', '_', '.' 기호만 사용할 수 있습니다

journal.cli.sol.link.label.empty = { $label } 값은 비워 둘 수 없습니다

journal.cli.sol.link.label.length = { $label } 값은 80자 이하여야 합니다

journal.cli.sol.link.label.separator = { $label } 값에는 경로 구분 기호를 사용할 수 없습니다

journal.cli.sol.link.label.start = { $label } 값은 '.'으로 시작할 수 없습니다

journal.cli.sol.link.label.traversal = { $label } 값에는 '..'을 사용할 수 없습니다

journal.cli.sol.link.mark.ask.identified = 내 저널의 표식과 일치합니까? { $yes } 또는 { $no }라고 입력하세요:

journal.cli.sol.link.mark.ask.unavailable = 그래도 페어링하려면 { $continue }, 중지하려면 { $cancel }이라고 입력하세요:

journal.cli.sol.link.mark.confirm.cancel = 페어링이 취소되었습니다. 준비되면 내 저널에서 새 페어링 링크를 받아 { $solstone_link_join } 명령을 다시 실행하세요.{ $line_break }

journal.cli.sol.link.mark.confirm.mismatch = 페어링되지 않았습니다.{ $line_break }이 표식이 내 저널에 표시된 표식과 일치하지 않는다고 답했으므로 이 컴퓨터는 페어링되지 않았습니다. 잘못된 링크를 붙여 넣었거나 무언가 잘못되었을 수 있습니다. 내 저널에서 새 페어링 링크를 받아 { $solstone_link_join } 명령을 다시 실행하세요. 또는 { $support_solstone_app } 주소로 이메일을 보내 주시면 도와드리겠습니다.{ $line_break }

journal.cli.sol.link.mark.confirm.terminal = 여기에서는 { $solstone_link_confirm } 명령이 내 저널의 표식을 물어볼 수 없습니다. 터미널에서 실행하거나, { $mark_word_word } 옵션으로 표식의 두 단어를 전달하세요.{ $line_break }

journal.cli.sol.link.mark.confirm.unavailable = 이 컴퓨터가 저널의 표식을 알아내지 못해, 입력한 단어와 대조할 수 없습니다. 내 저널의 표식을 직접 확인하기를 기다리는 중입니다. 확인하기 전까지는 대기 중인 것이 하나도 내 저널에 들어가지 않습니다. 직접 결정하려면 터미널에서 { $solstone_link_confirm } 명령을 실행하세요.{ $line_break }

journal.cli.sol.link.mark.confirm.wrong = 페어링되지 않았습니다.{ $line_break }입력한 표식 단어가 저널의 표식과 일치하지 않으므로 이 컴퓨터는 페어링되지 않았습니다. 단어를 확인하고, 내 저널에서 새 페어링 링크를 받아 { $solstone_link_join } 명령을 다시 실행하세요.{ $line_break }

journal.cli.sol.link.mark.join.cancel = 페어링이 취소되었습니다. 이 컴퓨터가 보관한 것 중 이 링크를 통해 그 저널로 간 것은 하나도 없습니다. 준비되면 내 저널에서 새 페어링 링크를 받아 { $solstone_link_join } 명령을 다시 실행하세요.{ $line_break }

journal.cli.sol.link.mark.join.mismatch = 페어링되지 않았습니다.{ $line_break }이 표식이 내 저널에 표시된 표식과 일치하지 않는다고 답했으므로 이 컴퓨터는 페어링되지 않았습니다. 이 컴퓨터가 보관한 것 중 이 링크를 통해 그 저널로 간 것은 하나도 없습니다. 잘못된 링크를 붙여 넣었거나 무언가 잘못되었을 수 있습니다. 내 저널에서 새 페어링 링크를 받아 { $solstone_link_join } 명령을 다시 실행하세요. 또는 { $support_solstone_app } 주소로 이메일을 보내 주시면 도와드리겠습니다.{ $line_break }

journal.cli.sol.link.mark.join.unverifiable = 확인하지 못했습니다.{ $line_break }이 컴퓨터가 저널의 표식을 알아내지 못해, 입력한 단어와 대조할 수 없습니다. 이 컴퓨터는 페어링되지 않았습니다. 이 컴퓨터가 보관한 것 중 이 링크를 통해 그 저널로 간 것은 하나도 없습니다. 직접 결정하려면 내 저널에서 새 페어링 링크를 받아 터미널에서 { $solstone_link_join } 명령을 실행하세요.{ $line_break }

journal.cli.sol.link.mark.join.wrong = 페어링되지 않았습니다.{ $line_break }입력한 표식 단어가 저널의 표식과 일치하지 않으므로 이 컴퓨터는 페어링되지 않았습니다. 이 컴퓨터가 보관한 것 중 이 링크를 통해 그 저널로 간 것은 하나도 없습니다. 단어를 확인하고, 내 저널에서 새 페어링 링크를 받아 { $solstone_link_join } 명령을 다시 실행하세요.{ $line_break }

journal.cli.sol.link.mark.prompt.identified = 한 단계 더: 내 저널의 표식을 확인하세요.{ $line_break }{ $line_break }{ $space_2 }내 저널의 표식: { $spoken }{ $line_break }{ $line_break }내 저널의 네트워크 화면에 이와 같은 표식이 표시됩니다. 정확히 일치해야 합니다.{ $line_break }내 저널의 표식과 일치합니까? { $yes } 또는 { $no }라고 입력하세요:{ $line_break }

journal.cli.sol.link.mark.prompt.unavailable = 한 단계 더: 내 저널의 표식을 확인하세요.{ $line_break }{ $line_break }{ $space_2 }내 저널의 표식: 지금은 사용할 수 없음{ $line_break }{ $line_break }확인하지 못했습니다.{ $line_break }이 컴퓨터가 내 저널의 표식을 알아내지 못해 비교할 것이 없습니다. 링크가 내 저널에서 온 것이 확실할 때만 { $continue }를 입력하세요.{ $line_break }그래도 페어링하려면 { $continue }, 중지하려면 { $cancel }이라고 입력하세요:{ $line_break }

journal.cli.sol.link.mark.terminal.required = 여기에서는 { $solstone_link_join } 명령이 내 저널의 표식을 물어볼 수 없습니다. 터미널에서 실행하거나, { $mark_word_word } 옵션으로 표식의 두 단어를 전달하세요.{ $line_break }

journal.cli.sol.link.mark.usage = { $mark_bramble_quokka } 같은 형식으로 내 저널 표식의 두 단어를 입력하세요.{ $line_break }

journal.cli.sol.link.open.error = { $solstone_link_open }: 오류: { $error }{ $line_break }

journal.cli.sol.link.open.failed = { $solstone_link_serve } 명령에서 브라우저 링크를 받지 못했습니다. 다시 시도하세요.{ $line_break }

journal.cli.sol.link.open.help = usage: { $solstone_link_open_usage }{ $line_break }{ $line_break }제공 중인 내 저널을 브라우저에서 열기.{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $path_arg }{ $space_13 }열 페이지(기본값: { $slash }){ $line_break }{ $line_break }옵션:{ $line_break }{ $h_help }{ $space_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $label_label }{ $space_2 }연결 번들 레이블(기본값: 페어링된 유일한 연결){ $line_break }

journal.cli.sol.link.open.manual = 30초 안에 브라우저에서 이 링크를 여세요. 한 번만 사용할 수 있습니다:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.manual.open = 브라우저에서 이 링크를 여세요:{ $line_break }{ $url }{ $line_break }

journal.cli.sol.link.open.old.serve = 이전 버전이 이 연결을 제공하고 있습니다. { $solstone_link_serve } 명령을 다시 시작한 다음 다시 시도하세요.{ $line_break }

journal.cli.sol.link.open.opened = 브라우저에서 내 저널을 열었습니다.{ $line_break }

journal.cli.sol.link.open.path.invalid = { $path } 값은 { $slash } 기호로 시작해야 합니다

journal.cli.sol.link.open.stopped = 이 연결이 제공되고 있지 않습니다. { $solstone_link_serve } 명령으로 시작한 다음 다시 시도하세요.{ $line_break }

journal.cli.sol.link.open.unverified = 내 계정이 이 연결을 제공하고 있는지 확인하지 못해 브라우저 링크를 요청하지 않았습니다.{ $line_break }

journal.cli.sol.link.open.usage.error = usage: { $solstone_link_open_usage }{ $line_break }{ $solstone_link_open }: 오류: { $error }{ $line_break }

journal.cli.sol.link.pair.closed = 페어링하지 못했습니다. 페어링 유효 시간이 끝났거나 만료되었습니다. 새 페어링 코드를 생성하고 다시 시도하세요.

journal.cli.sol.link.pair.enrollment = 릴레이가 기기 등록을 거부했습니다({ $endpoint } { $http } { $status }).

journal.cli.sol.link.pair.failed = 페어링하지 못했습니다({ $code }). 새 페어링 코드를 생성하고 다시 시도하세요.

journal.cli.sol.link.pair.listener = 페어링 수신기에 연결하지 못했습니다.

journal.cli.sol.link.pair.rejected = 페어링하지 못했습니다({ $http } { $status }). 페어링 유효 시간이 끝났거나 코드가 이미 사용되었습니다.

journal.cli.sol.link.relay.abnormal = 릴레이 연결이 비정상적으로 닫혔습니다. 다시 시도하거나 { $lan_vpn } 환경에서 { $direct } 옵션을 사용하세요.

journal.cli.sol.link.relay.closed = 릴레이의 페어링 유효 시간이 끝났습니다. 새 코드로 { $solstone_link_join } 명령을 다시 실행하세요.

journal.cli.sol.link.relay.offline = 릴레이가 내 저널이 오프라인이라고 보고합니다. 저널을 시작하거나 LAN/VPN 환경에서 { $direct } 옵션을 사용하세요.

journal.cli.sol.link.relay.overflow = 릴레이가 일시적으로 과부하 상태입니다. 다시 시도하거나 { $lan_vpn } 환경에서 { $direct } 옵션을 사용하세요.

journal.cli.sol.link.relay.stalled = 릴레이 연결이 멈췄습니다. 다시 시도하거나 { $lan_vpn } 환경에서 { $direct } 옵션을 사용하세요.

journal.cli.sol.link.relay.unauthorized = 릴레이가 이 기기 토큰을 거부했습니다. 이 기기에서 { $solstone_link_join } 명령을 다시 실행하세요.

journal.cli.sol.link.relay.unknown = 릴레이가 이 저널을 알지 못합니다. { $solstone_link_join } 명령을 다시 실행하세요.

journal.cli.sol.link.relay.unpaid = 릴레이가 연결을 거부했습니다. 내 저널에 직접 연결할 수 있으면 { $direct } 옵션으로 바꾸세요.

journal.cli.sol.link.relay.upgrade = 릴레이가 WebSocket 업그레이드를 거부했습니다. { $relay_url } 옵션을 확인하고 다시 시도하세요.

journal.cli.sol.link.response.attestation = 페어링 응답에 { $home_attestation } 값이 없습니다

journal.cli.sol.link.response.cert = 페어링 응답에 { $client_cert } 값이 없습니다

journal.cli.sol.link.response.chain = 페어링 응답에 { $ca_chain } 값이 없습니다

journal.cli.sol.link.response.endpoints = 페어링 응답의 { $local_endpoints } 값은 배열이어야 합니다.

journal.cli.sol.link.response.instance = 페어링 응답에 { $instance_id } 값이 없습니다

journal.cli.sol.link.response.key = 페어링 응답에 생성된 클라이언트 키가 없습니다

journal.cli.sol.link.serve.bind.failed = { $value_127_0_0_1 }{ $port } 주소에 바인드할 수 없습니다: 바인드 실패

journal.cli.sol.link.serve.bind.in.use = { $value_127_0_0_1 }{ $port } 주소에 바인드할 수 없습니다: 주소를 이미 사용 중입니다. 다른 `{ $solstone_link_serve }` 명령이나 Convey가 이미 그 포트를 사용하고 있을 수 있습니다.

journal.cli.sol.link.serve.bridge.failed = 제공을 시작하기 전에 네이티브 연결 브리지를 설정하지 못했습니다. { $solstone_core } 항목을 다시 설치한 다음 다시 시도하세요.

journal.cli.sol.link.serve.credentials.invalid = 연결 자격 증명이 잘못되었습니다. { $solstone_link_serve } 명령보다 먼저 { $solstone_link_join } 명령을 실행하세요.

journal.cli.sol.link.serve.endpoint.failed = 이 연결의 비공개 엔드포인트를 만들지 못해 { $solstone_link_serve } 명령을 시작하지 못했습니다. 잠시 후 다시 시도하세요.

journal.cli.sol.link.serve.endpoint.in.use = 이 연결에서 다른 { $solstone_link_serve } 명령이 이미 실행 중입니다. 그 명령을 중지한 다음 다시 시도하세요.

journal.cli.sol.link.serve.forward.direct = 포워딩 중: { $value_127_0_0_1 }{ $port } -> { $mark }, 직접 연결{ $line_break }

journal.cli.sol.link.serve.forward.direct.unnamed = 포워딩 중: { $value_127_0_0_1 }{ $port } -> 내 저널, 직접 연결{ $line_break }

journal.cli.sol.link.serve.forward.either = 포워딩 중: { $value_127_0_0_1 }{ $port } -> { $mark }, 직접 연결 또는 릴레이{ $line_break }

journal.cli.sol.link.serve.forward.either.unnamed = 포워딩 중: { $value_127_0_0_1 }{ $port } -> 내 저널, 직접 연결 또는 릴레이{ $line_break }

journal.cli.sol.link.serve.forward.relay = 포워딩 중: { $value_127_0_0_1 }{ $port } -> { $mark }, 릴레이만{ $line_break }

journal.cli.sol.link.serve.forward.relay.unnamed = 포워딩 중: { $value_127_0_0_1 }{ $port } -> 내 저널, 릴레이만{ $line_break }

journal.cli.sol.link.serve.help.access = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $open_usage }{ $line_break }{ $line_break }옵션:{ $line_break }{ $h_help }{ $space_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $label_label }{ $space_9 }연결 번들 레이블{ $line_break }{ $port_port }{ $space_11 }제공할 루프백 포트(기본값: 5015){ $line_break }{ $relay_url_relay_url }{ $line_break }{ $space_24 }릴레이 { $url } 재정의{ $line_break }{ $direct }{ $space_14 }직접 연결만: 저널에 직접 연결로만 접속하고{ $line_break }{ $space_24 }릴레이는 절대 사용하지 않습니다. 저널에 직접{ $line_break }{ $space_24 }연결할 수 있고(같은 네트워크/VPN) 릴레이에{ $line_break }{ $space_24 }의존하지 않으려 할 때 사용하세요.{ $line_break }{ $relay_only }{ $space_10 }릴레이만: 저널에 릴레이로만 접속하고{ $line_break }{ $space_24 }직접 연결은 절대 사용하지 않습니다. 저널에{ $line_break }{ $space_24 }로컬로 연결할 수 있더라도 직접 연결을{ $line_break }{ $space_24 }시도하면 안 될 때 사용하세요.{ $line_break }{ $open }{ $space_16 }개방 접근: 이 컴퓨터의 모든 계정이 포트를{ $line_break }{ $space_24 }사용할 수 있습니다. 이 옵션이 없으면 { $solstone_link_serve }{ $line_break }{ $space_24 }명령은 내 계정에만 응답합니다. { $solstone } 명령은{ $line_break }{ $space_24 }비공개 엔드포인트를 통해, 브라우저는{ $line_break }{ $space_24 }{ $solstone_link_open } 명령을 통해 접속합니다.{ $line_break }

journal.cli.sol.link.serve.mark.unnamed = 이 연결 번들에는 저널 ID가 없어 이름을 표시할 수 없습니다. { $solstone_link_join } 명령을 다시 실행하세요.{ $line_break }

journal.cli.sol.link.serve.policy.conflict = 인수 { $direct }: { $relay_only } 인수와 함께 사용할 수 없습니다

journal.cli.sol.link.serve.port.invalid = 인수 { $port }: 잘못된 정수 값: '{ $value }'

journal.cli.sol.link.serve.port.range = { $port } 값은 1~65535 사이여야 합니다

journal.cli.sol.link.serve.private = 이 포트는 내 계정에만 응답합니다. 브라우저에서 내 저널을 열려면 { $solstone_link_open } 명령을 실행하세요.

journal.cli.sol.link.serve.runtime.unavailable = 네이티브 연결 런타임을 사용할 수 없습니다. { $solstone_core } 항목을 다시 설치한 다음 다시 시도하세요.

journal.cli.sol.link.serve.unavailable = 연결 제공 지점을 사용할 수 없습니다.{ $line_break }

journal.cli.sol.link.serve.usage.error = usage: { $solstone_link_serve_h_label_la }{ $line_break }{ $relay_url_relay_url_direct_rel }{ $line_break }{ $solstone_link_serve }: 오류: { $error }{ $line_break }

journal.cli.sol.link.serve.warning = 경고: 신뢰할 수 있는 시스템에서 개발용으로만 사용하세요.{ $line_break }이 브리지는 로컬 호출자에게 페어링된 소유자의 저널에 대한 전체 { $api } 권한을 줍니다.{ $line_break }이 시스템에서 실행되는 모든 소프트웨어를 신뢰하는 곳에서만 실행하세요.

journal.cli.sol.link.sighting.certainty = { $line_break }{ $line_break }직접 연결보다 확실성이 낮습니다.

journal.cli.sol.link.sighting.claim.unshown = 응답한 쪽:{ $space_2 }주장된 신원을 표시하지 못했습니다(주장만 있고 검증되지 않음)

journal.cli.sol.link.sighting.claimed = 응답한 쪽:{ $space_2 }{ $spoken } (주장만 있고 검증되지 않음)

journal.cli.sol.link.sighting.direct = { $addr } 주소에서 알 수 없는 저널을 발견함:

journal.cli.sol.link.sighting.journal = 내 저널: { $space_3 }{ $spoken }

journal.cli.sol.link.sighting.no.identity = 응답한 쪽:{ $space_2 }제시된 신원 없음

journal.cli.sol.link.sighting.relay = 릴레이를 통해 알 수 없는 저널을 발견함:

journal.cli.sol.link.sighting.reset = { $line_break }{ $line_break }최근에 내 저널을 초기화했다면 이 기기를 다시 페어링하세요.

journal.cli.sol.link.status.access.open = 접근: 이 컴퓨터의 모든 계정. 비공개 엔드포인트: { $endpoint }{ $line_break }

journal.cli.sol.link.status.access.private = 접근: 내 계정만. 위치: { $endpoint }{ $line_break }

journal.cli.sol.link.status.error = { $solstone_link_status }: 오류: { $error }{ $line_break }

journal.cli.sol.link.status.help = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $line_break }연결 상태와 확인된 원격 저널 버전 표시.{ $line_break }{ $line_break }옵션:{ $line_break }{ $h_help }{ $space_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $label_label }{ $space_2 }연결 번들 레이블(기본값: 페어링된 유일한 연결){ $line_break }

journal.cli.sol.link.status.label = 레이블: { $label }{ $line_break }

journal.cli.sol.link.status.live = 상태: { $state }{ $line_break }

journal.cli.sol.link.status.persist.warning = 경고: 연결 변경 내용이 저장되지 않았을 수 있습니다. 자격 증명을 보관하세요. 이전 상태가 디스크에 아직 남아 있을 수 있습니다.{ $line_break }

journal.cli.sol.link.status.stopped = 상태: 중지됨{ $line_break }

journal.cli.sol.link.status.unverified = 상태: 확인되지 않음: 비공개 엔드포인트에 무언가 있지만 내 것인지 확인하지 못했습니다{ $line_break }

journal.cli.sol.link.status.usage.error = usage: { $solstone_link_status_h_label_l }{ $line_break }{ $solstone_link_status }: 오류: { $error }{ $line_break }

journal.cli.sol.link.status.version.fresh = 저널 버전: { $version }{ $line_break }

journal.cli.sol.link.status.version.last = 저널 버전: { $version } (마지막으로 확인된 버전){ $line_break }

journal.cli.sol.link.status.version.unknown = 저널 버전: 알 수 없음{ $line_break }

journal.cli.sol.link.transport.credential = 연결 자격 증명이 잘못되었습니다. 이 기기에서 { $solstone_link_join } 명령을 다시 실행하세요.

journal.cli.sol.link.transport.enroll.rejected = 릴레이 등록이 { $http } { $status } 응답으로 거부되었습니다. 번들의 증명이 오래되었다면 { $solstone_link_join } 명령을 다시 실행하세요.

journal.cli.sol.link.transport.enrollment = 연결 자격 증명 또는 릴레이 등록에 실패했습니다. 다시 시도해도 해결되지 않으면 { $solstone_link_join } 명령을 다시 실행하세요.

journal.cli.sol.link.transport.framing = 제공하는 동안 { $spl } 스트림 프레이밍에 실패했습니다. 다시 시도하고, 계속되면 다시 페어링하세요.

journal.cli.sol.link.transport.http = 연결을 통해 받은 저널 응답을 해석하지 못했습니다. 양쪽을 모두 업데이트하거나 다시 시도하세요.

journal.cli.sol.link.transport.io = 제공하는 동안 연결 전송 I/O에 실패했습니다. { $lan_vpn } 또는 릴레이로 저널에 연결할 수 있는지 확인한 다음 다시 시도하세요.

journal.cli.sol.link.transport.json = 릴레이 또는 브리지의 { $json } 응답을 해석하지 못했습니다. 릴레이 { $url } 값을 확인하고 다시 시도하세요.

journal.cli.sol.link.transport.no.endpoint = 사용할 수 있는 저널 엔드포인트가 없습니다. 의도적으로 { $direct } 옵션을 사용하는 경우가 아니라면 { $solstone_link_join } 명령을 다시 실행하거나 { $relay_url } 옵션을 전달하세요.

journal.cli.sol.link.transport.not.paired = 연결 자격 증명이 없습니다. { $solstone_link_serve } 명령보다 먼저 { $solstone_link_join } 명령을 실행하세요.

journal.cli.sol.link.transport.offset = 로컬 시간대 오프셋을 조회하지 못했습니다. 시스템 시계를 확인하고 다시 시도하세요.

journal.cli.sol.link.transport.pair.data = 저장된 페어링 데이터가 잘못되었습니다. 이 기기에서 { $solstone_link_join } 명령을 다시 실행하세요.

journal.cli.sol.link.transport.refresh.rejected = 릴레이 토큰 새로 고침이 { $http } { $status } 응답으로 거부되었습니다. 이 기기에서 { $solstone_link_join } 명령을 다시 실행하세요.

journal.cli.sol.link.transport.rejected = 페어링된 저널이 연결 요청을 { $http } { $status } 응답으로 거부했습니다.

journal.cli.sol.link.transport.tls = 보안 연결 핸드셰이크에 실패했습니다. 저널 인증서나 페어링이 변경되었다면 { $solstone_link_join } 명령을 다시 실행하세요.

journal.cli.sol.link.unpaired.instructions = 이 기기는 저장된 페어링으로 내 저널에 연결할 수 없습니다. 다시 페어링하려면 '{ $solstone_link_serve }' 명령을 중지하고, { $path } 폴더를 제거하고, '{ $solstone_link_join_code_new_pa }' 명령을 실행한 다음, '{ $solstone_link_serve }' 명령을 다시 시작하세요.{ $line_break }

journal.cli.sol.moved = '{ $command }' 명령이 '{ $journal_command } { $command }' 명령으로 옮겨졌습니다. 그 명령을 대신 실행하세요.{ $line_break }(이 컴퓨터에서 저널을 실행하는 명령은 '{ $journal_command }' 아래에 있습니다. '{ $journal_help }' 명령을 참고하세요.)

journal.cli.sol.moved.navigate = `{ $solstone_journal_navigate }` 명령으로 옮겼습니다. 그 명령을 대신 실행하세요.{ $line_break }

journal.cli.sol.profile.cadence = 연락 주기:

journal.cli.sol.profile.description = 설명: { $value }

journal.cli.sol.profile.detached = 분리된 패싯: { $detached_label }

journal.cli.sol.profile.entity.id = 개체 ID: { $value }

journal.cli.sol.profile.full.interactions = { $space_2 }최근 30일간 상호작용 횟수: { $value }

journal.cli.sol.profile.full.interval = { $space_2 }평균 간격(일): { $value }

journal.cli.sol.profile.full.last.seen = { $space_2 }마지막으로 확인됨: { $value }

journal.cli.sol.profile.full.quiet = { $space_2 }연락이 없는 일수: { $value }

journal.cli.sol.profile.identity = { $name } · { $kind } · facets={ $facets } · self={ $self_value } · hidden={ $hidden }

journal.cli.sol.profile.interactions = 최근 30일간 상호작용 횟수: { $value }

journal.cli.sol.profile.interval = 평균 간격(일): { $value }

journal.cli.sol.profile.last.seen = 마지막으로 확인됨: { $value }

journal.cli.sol.profile.name = 이름: { $value }

journal.cli.sol.profile.not.found = 프로필을 찾지 못했습니다: { $name }

journal.cli.sol.profile.quiet = 연락이 없는 일수: { $value }

journal.cli.sol.profile.type = 유형: { $value }

journal.cli.sol.resident.platform = 이 플랫폼에서는 종료 신호를 사용할 수 없습니다

journal.cli.sol.resident.signal = 네이티브 { $solstone_name } 상주 프로그램의 신호 설정 실패: { $error }

journal.cli.sol.resident.startup = 네이티브 { $solstone_name } 상주 프로그램의 시작 플러시 실패: { $error }

journal.cli.sol.root.inspect = 네이티브 { $solstone_name } 프로젝트 루트 확인 실패: 현재 실행 파일을 검사하지 못했습니다: { $error }

journal.cli.sol.root.package = 네이티브 { $solstone_name } 프로젝트 루트 확인 실패: { $path } 경로에서 소스 체크아웃이나 설치된 { $solstone_name } 패키지를 찾지 못했습니다

journal.cli.sol.skills.agent.invalid = { $skill_command }: 오류: 지원하지 않는 { $agent_flag } 값 { $agent }

journal.cli.sol.skills.agent.required = { $skill_command }: 오류: { $agent_flag } 옵션에는 값이 필요합니다

journal.cli.sol.skills.argument.invalid = { $skill_command }: 오류: 인식할 수 없는 인수 { $argument }

journal.cli.sol.skills.bundle.linked = 함께 제공되는 스킬에 링크된 항목이나 특수 항목이 있습니다

journal.cli.sol.skills.cleanup.failed = 사용자 스킬 새로 고침: { $path } 항목을 설치했습니다. { $backup }에 있는 이전 스킬 정리 실패: { $error }

journal.cli.sol.skills.config.decode = 저널 구성 디코딩 오류: { $kind }

journal.cli.sol.skills.config.not.directory = { $path } 경로가 디렉터리가 아닙니다

journal.cli.sol.skills.copy.special = 사용자 스킬 트리에는 특수 파일을 둘 수 없습니다

journal.cli.sol.skills.copy.symlink = 사용자 스킬 트리에는 심볼릭 링크를 둘 수 없습니다

journal.cli.sol.skills.cwd.failed = { $solstone }: 네이티브 스킬의 현재 작업 디렉터리를 사용할 수 없습니다: { $error }. 접근할 수 있는 디렉터리에서 이 명령을 실행하세요.

journal.cli.sol.skills.exe.current = 현재 실행 파일을 확인할 수 없습니다: { $error }

journal.cli.sol.skills.exe.parent = 현재 실행 파일에 상위 디렉터리가 없습니다

journal.cli.sol.skills.file.utf = { $skill_file } 파일이 올바른 { $encoding } 형식이 아닙니다: { $error }

journal.cli.sol.skills.home.absolute = 홈 디렉터리는 절대 경로여야 합니다

journal.cli.sol.skills.home.missing = { $solstone }: 네이티브 스킬의 홈 디렉터리를 사용할 수 없습니다. { $home } 값을 홈 디렉터리로 설정하세요.

journal.cli.sol.skills.identity.census = 전체 집계를 읽지 못했습니다: { $detail }

journal.cli.sol.skills.identity.home.must.be.absolute = 홈 디렉터리는 절대 경로여야 합니다

journal.cli.sol.skills.identity.installation.identity.is.unsupported.for.android = Android에서는 설치 식별 정보를 지원하지 않습니다

journal.cli.sol.skills.identity.io.clone.namespace.directory = 네임스페이스 디렉터리를 복제하지 못했습니다: { $error }

journal.cli.sol.skills.identity.io.clone.namespace.registry = 네임스페이스 레지스트리를 복제하지 못했습니다: { $error }

journal.cli.sol.skills.identity.io.open.home.directory = 홈 디렉터리를 열지 못했습니다: { $error }

journal.cli.sol.skills.identity.io.open.namespace.directory = 네임스페이스 디렉터리를 열지 못했습니다: { $error }

journal.cli.sol.skills.identity.io.open.namespace.registry = 네임스페이스 레지스트리를 열지 못했습니다: { $error }

journal.cli.sol.skills.identity.io.read.namespace.registry = 네임스페이스 레지스트리를 읽지 못했습니다: { $error }

journal.cli.sol.skills.identity.io.stat.storage.directory = 저장소 디렉터리 상태를 확인하지 못했습니다: { $error }

journal.cli.sol.skills.identity.io.stat.storage.file = 저장소 파일 상태를 확인하지 못했습니다: { $error }

journal.cli.sol.skills.identity.namespace.entry.is.not.lowercase.hex = 네임스페이스 항목이 소문자 16진수가 아닙니다

journal.cli.sol.skills.identity.namespace.registry.entries.limit = 네임스페이스 레지스트리의 항목이 1024개를 넘습니다

journal.cli.sol.skills.identity.namespace.registry.size.limit = 네임스페이스 레지스트리의 크기가 16 MiB를 넘습니다

journal.cli.sol.skills.identity.path.escapes.its.absolute.root = 경로가 절대 루트 밖을 가리킵니다

journal.cli.sol.skills.identity.path.must.be.absolute.and.nul.free = 경로는 NUL이 없는 절대 경로여야 합니다

journal.cli.sol.skills.identity.root = { $path } 경로에서 루트 토큰을 만들 수 없습니다: { $detail }

journal.cli.sol.skills.identity.storage.directory.does.not.have.private.mode = 저장소 디렉터리의 모드가 { $mode } 값이 아닙니다

journal.cli.sol.skills.identity.storage.directory.is.not.owned.by.the.current.user = 이 컴퓨터 프로필에서는 이 설치를 사용할 수 없습니다.

journal.cli.sol.skills.identity.storage.file.does.not.have.private.mode = 저장소 파일의 모드가 { $mode } 값이 아닙니다

journal.cli.sol.skills.identity.storage.file.is.not.owned.by.the.current.user = 이 컴퓨터 프로필에서는 이 설치를 사용할 수 없습니다.

journal.cli.sol.skills.install.done = 설치함: { $agent } { $skill } -> { $path }

journal.cli.sol.skills.journal.absolute = 선택한 저널은 절대 경로여야 합니다

journal.cli.sol.skills.journal.resolved = 확인된 저널 경로가 절대 경로가 아닙니다

journal.cli.sol.skills.operation.error = 오류: { $operation } { $path }: { $detail }

journal.cli.sol.skills.owner.base = { $path } 경로를 홈 디렉터리로 사용할 수 없습니다: { $detail }

journal.cli.sol.skills.path.absolute = 경로는 절대 경로여야 합니다

journal.cli.sol.skills.path.ancestor.absent = { $path } 경로의 상위 디렉터리 중 존재하는 것을 찾지 못했습니다

journal.cli.sol.skills.path.canonical = 상위 디렉터리 { $path } 경로를 표준 경로로 변환하지 못했습니다: { $error }

journal.cli.sol.skills.path.inspect = 상위 디렉터리 { $path } 경로를 검사하지 못했습니다: { $error }

journal.cli.sol.skills.path.overlap = { $path } 경로가 보호된 저널과 겹칩니다

journal.cli.sol.skills.path.resolved.overlap = 확인된 상위 디렉터리 { $path } 경로가 보호된 저널과 겹칩니다

journal.cli.sol.skills.payload.failed = { $solstone }: 네이티브 스킬 페이로드 루트를 사용할 수 없습니다: { $detail }. { $solstone } 및 { $core } 항목을 다시 설치하세요.

journal.cli.sol.skills.payload.project = 오류: { $path }에 프로젝트 스킬이 있어야 합니다

journal.cli.sol.skills.payload.umbrella = 오류: { $skill_file }({ $path })에 함께 제공되는 상위 스킬이 있어야 합니다

journal.cli.sol.skills.project.agent = 오류: { $agent_flag } { $agent } 옵션은 { $project_flag } 옵션과 함께 사용할 수 없습니다. { $all_option } 또는 { $claude_option } 옵션을 사용하세요

journal.cli.sol.skills.project.agent.v2 = 오류: { $agent_flag } { $agent } 옵션은 { $project_flag } 옵션과 함께 사용할 수 없습니다. { $all_option }, { $claude_option } 또는 { $agents_option } 옵션을 사용하세요

journal.cli.sol.skills.project.missing = { $path }에 프로젝트 스킬이 있어야 합니다

journal.cli.sol.skills.publish.rollback = 스킬 반영 실패: { $error }. 복원 실패: { $restore }. 백업 경로: { $path }

journal.cli.sol.skills.registry.unknown = 설치 레지스트리를 알 수 없습니다

journal.cli.sol.skills.remove.directory = 디렉터리가 아닌 항목은 제거하지 않습니다

journal.cli.sol.skills.remove.done = 제거함: { $agent } { $skill } -> { $path }

journal.cli.sol.skills.remove.retired = 제거함: { $agent } { $skill } (사용 중단된 제품 스킬) -> { $path }

journal.cli.sol.skills.remove.stale = 제거함: { $agent } { $skill } (오래됨) -> { $path }

journal.cli.sol.skills.remove.symlink = 심볼릭 링크가 아닌 항목은 제거하지 않습니다

journal.cli.sol.skills.replace.done = 교체함: { $agent } { $skill } -> { $path }

journal.cli.sol.skills.skip.absent = 건너뜀: { $agent } { $skill } (제거할 것이 없음)

journal.cli.sol.skills.skip.all = AI 코딩 에이전트의 구성 디렉터리를 찾지 못해 스킬 등록을 건너뜁니다

journal.cli.sol.skills.skip.config = 건너뜀: { $agent } ({ $path }에 구성 디렉터리가 없음)

journal.cli.sol.skills.status.absent = { $agent } { $skill } 설치 안 됨

journal.cli.sol.skills.status.header = 에이전트   스킬                 상태

journal.cli.sol.skills.status.installed = { $agent } { $skill } 설치됨

journal.cli.sol.skills.subcommand.invalid = { $skill_command }: 오류: 알 수 없는 하위 명령 { $command_name }

journal.cli.sol.skills.subcommand.missing = { $skill_command }: 오류: 하위 명령이 없습니다

journal.cli.sol.skills.symlink.unsupported = 심볼릭 링크 만들기를 지원하지 않습니다

journal.cli.sol.skills.target.ineligible = 대상에 설치할 수 없습니다

journal.cli.sol.skills.target.parent = 대상에 상위 디렉터리가 없습니다

journal.cli.sol.skills.target.preserved = 대상 경로가 보호된 저널과 겹치거나 보존된 항목입니다

journal.cli.sol.skills.tree.directory = 스킬 트리에는 일반 디렉터리가 필요합니다

journal.cli.sol.skills.tree.linked = 사용자 스킬 트리에는 링크된 항목을 둘 수 없습니다

journal.cli.sol.skills.tree.reference = 함께 제공되는 스킬 참조에는 일반 { $skill_file } 파일이 있는 디렉터리가 필요합니다

journal.cli.sol.skills.tree.special = 사용자 스킬 트리에는 특수 항목을 둘 수 없습니다

journal.cli.sol.skills.usage = 사용법: { $syntax }

journal.cli.sol.skills.warning.existing = 경고: { $agent } { $skill } -> { $path } (대상에 있던 내용을 보존함)

journal.cli.sol.skills.warning.retired = 경고: { $agent } { $skill } -> { $path } (사용 중단된 { $retired_skill } 스킬과 일치하지 않음. { $path }에 있던 내용을 보존함)

journal.cli.sol.skills.warning.stale = 경고: { $agent } { $skill } -> { $path } (오래된 대상에 있던 내용을 보존함)

journal.cli.sol.skills.warnings = 경고:

journal.cli.sol.speakers.attribute.segment.accumulated.voiceprints = { $line_break }쌓인 성문:

journal.cli.sol.speakers.attribute.segment.by.method = { $line_break }방법별:

journal.cli.sol.speakers.attribute.segment.embeddings = { $quantity ->
   *[other] { $spacing_2 }{ $entity_id }: 임베딩 { $embeddings }개
}

journal.cli.sol.speakers.attribute.segment.resolved = 확인됨:  { $spacing_2 }{ $resolved }

journal.cli.sol.speakers.attribute.segment.sentences = 문장:      { $count }

journal.cli.sol.speakers.attribute.segment.unmatched = 일치 없음: { $count }

journal.cli.sol.speakers.attribute.segment.wrote = { $line_break }작성함: { $path }

journal.cli.sol.speakers.backfill.completed.count = 완료 개수:      { $spacing_11 }{ $count }

journal.cli.sol.speakers.backfill.elapsed.s = 경과:   { $spacing_19 }{ $elapsed }초

journal.cli.sol.speakers.backfill.error.count = 오류 개수:  { $spacing_15 }{ $count }

journal.cli.sol.speakers.backfill.errors.and.more = { $spacing_2 }... 외 { $count }개

journal.cli.sol.speakers.backfill.failure.detail = 실패 세부 정보:{ $spacing_12 }{ $detail }

journal.cli.sol.speakers.backfill.failure.stage = 실패 단계:    { $spacing_13 }{ $stage }

journal.cli.sol.speakers.backfill.last.seen.entities.seen = 확인한 개체:  { $spacing_12 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.pending.by.entity = { $line_break }개체별 대기:

journal.cli.sol.speakers.backfill.last.seen.rows.pending = 대기 행:     { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.rows.written = 쓴 행:       { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.last.seen.speaker.label.files.read = 읽은 화자 이름표 파일:    { $count }

journal.cli.sol.speakers.backfill.last.seen.voiceprint.rows.scanned = 검사한 성문 행:         { $spacing_2 }{ $count }

journal.cli.sol.speakers.backfill.note.backfill.operation.has.immutable = 참고: 채우기 작업 { $id }의 플래그는 변경할 수 없습니다.{ $line_break }호환되는 설정으로 이어서 하려면 다음을 시도하세요:{ $line_break }{ $spacing_2 }{ $command } { $option_operation_id } { $id } { $option_commit }{ $line_break }

journal.cli.sol.speakers.backfill.operation.id = 작업 ID:     { $spacing_14 }{ $op_id }

journal.cli.sol.speakers.backfill.pending.count = 대기 개수:    { $spacing_13 }{ $count }

journal.cli.sol.speakers.backfill.protected.skipped = 보호됨(건너뜀):     { $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.selected.for.backfill = 채우기 대상:          { $spacing_5 }{ $count }

journal.cli.sol.speakers.backfill.starting.speaker.attribution.backfill = 지난 화자 지정 채우기를 시작하는 중...

journal.cli.sol.speakers.backfill.status = 상태:  { $spacing_20 }{ $status }

journal.cli.sol.speakers.backfill.total.planned.count = 전체 계획 개수:     { $spacing_7 }{ $count }

journal.cli.sol.speakers.backfill.total.segments.scanned = 검사한 전체 구간:      { $spacing_4 }{ $count }

journal.cli.sol.speakers.bootstrap.bootstrapping.voiceprints.from.single.speaker = 화자가 한 명뿐인 구간에서 성문의 초기 구성을 만드는 중...

journal.cli.sol.speakers.bootstrap.stats.embeddings.saved = 저장한 임베딩: { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.duplicate = 건너뛴 임베딩(중복): { $count }

journal.cli.sol.speakers.bootstrap.stats.embeddings.skipped.owner = 건너뛴 임베딩(소유자): { $count }

journal.cli.sol.speakers.bootstrap.stats.entities.created = 만든 개체: { $count }

journal.cli.sol.speakers.bootstrap.stats.segments.scanned = 검사한 구간: { $count }

journal.cli.sol.speakers.bootstrap.stats.single.speaker.segments = 화자가 한 명뿐인 구간: { $count }

journal.cli.sol.speakers.bootstrap.stats.top.speakers.by.embedding.count = 임베딩 수가 가장 많은 화자:

journal.cli.sol.speakers.bootstrap.stats.unique.speakers = 서로 다른 화자: { $count }

journal.cli.sol.speakers.build.from.tags.guidance = 안내: { $guidance }

journal.cli.sol.speakers.build.from.tags.manual.tags = 직접 붙인 태그: { $tags }

journal.cli.sol.speakers.build.from.tags.next.step = 다음 단계: { $step }

journal.cli.sol.speakers.build.from.tags.observed = 확인된 값: { $observed }

journal.cli.sol.speakers.build.from.tags.owner.centroid.already.confirmed = 소유자 중심점이 이미 확인되었습니다.

journal.cli.sol.speakers.build.from.tags.owner.centroid.confirmed.from.manual = 직접 붙인 태그로 소유자 중심점을 확인했습니다(principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.build.from.tags.owner.manual.tags.are.not = 직접 붙인 소유자 태그가 준비되지 않았습니다.

journal.cli.sol.speakers.build.from.tags.reason = 이유: { $reason }

journal.cli.sol.speakers.build.from.tags.threshold = 기준값: { $threshold }

journal.cli.sol.speakers.confirm.owner.review.error.owner.voice.candidates.must = 오류: 소유자 목소리 후보는 브라우저에서 확인해야 합니다.{ $line_break }검토하고 확인할 곳: { $review_entry }

journal.cli.sol.speakers.correct.line.corrected = 수정함: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }: { $new_speaker }

journal.cli.sol.speakers.day.segments.showing.of.segments.limit = { $quantity ->
   *[other] 구간 { $total }개 중 { $shown }개 표시(최대 { $limit }개)
}

journal.cli.sol.speakers.discover.cluster.samples.across.segments = { $quantity ->
   *[other] { $segments_quantity ->
   *[other] { $spacing_2 }묶음 { $cluster }: 구간 { $segments }개에 걸친 샘플 { $samples }개
}
}

journal.cli.sol.speakers.discover.found.unknown.speaker.cluster.s = { $quantity ->
   *[other] 알 수 없는 화자 묶음 { $clusters }개를 찾았습니다:{ $line_break }
}

journal.cli.sol.speakers.discover.no.recurring.unknown.speakers.found = 되풀이해 나오는 알 수 없는 화자를 찾지 못했습니다.

journal.cli.sol.speakers.discover.sid = { $spacing_4 }- { $day }/{ $stream }/{ $segment } sid={ $sentence_id }: { $text }

journal.cli.sol.speakers.discovery.error.try.again = 다시 시도

journal.cli.sol.speakers.discovery.warnings.warning = 경고: { $reason_code }: { $message }

journal.cli.sol.speakers.discovery.warnings.warning.count = 경고: { $reason_code }: { $message } count={ $count }

journal.cli.sol.speakers.errors.errors = { $line_break }오류({ $count }):

journal.cli.sol.speakers.follow.backfill.backfill.in.progress.status.completed = 채우기 진행 중: 상태={ $status_kind }, 완료={ $completed }/{ $total }, 대기={ $pending }

journal.cli.sol.speakers.follow.backfill.backfill.not.completed.status.to = { $line_break }채우기가 완료되지 않았습니다(상태: { $status_kind }).{ $line_break }상태를 확인하려면:{ $line_break }{ $spacing_2 }{ $command_1 } { $operation_id }{ $line_break }이어서 하려면:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.follow.repair.start.repair.in.progress.segments.repaired = 복구 진행 중, 지금까지 복구한 구간: { $count }

journal.cli.sol.speakers.follow.repair.start.repair.running = 복구 실행 중: { $operation_id }

journal.cli.sol.speakers.identify.error.inspect.operations.with.solstone.call = 작업을 살펴보려면 다음 명령을 실행하세요: { $command }

journal.cli.sol.speakers.identify.error.inspect.this.operation.with.solstone = 이 작업을 살펴보려면 다음 명령을 실행하세요: { $command } { $operation_id }

journal.cli.sol.speakers.identify.error.retry.with.the.same.request = 같은 { $option_request_id } { $request_id } 옵션으로 다시 시도하세요.

journal.cli.sol.speakers.identify.name.required.usage = 사용법: { $command } { $syntax }{ $line_break }도움말을 보려면 '{ $help_command }' 명령을 실행하세요.{ $line_break }{ $box_left } 오류  { $box_top }{ $line_break }{ $box_edge } 잘못된 값: name 또는 { $entity_option } 값이 필요함  { $box_padding }{ $box_edge }{ $line_break }{ $box_bottom }{ $line_break }

journal.cli.sol.speakers.parse.stream.layout.option.error.invalid.value.for.stream = 오류: { $option_stream_layout } 값이 잘못되었습니다

journal.cli.sol.speakers.presence.candidate.meeting.unvoiced.screen.meeting.days.voice.no = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.meeting.voiced.screen.meeting.days.voice.yes = { $spacing_2 }{ $name } ({ $entity }): screen={ $first_count }, meeting_days={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.candidate.mention.unvoiced.setting.speakers.voice.no = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=no

journal.cli.sol.speakers.presence.candidate.mention.voiced.setting.speakers.voice.yes = { $spacing_2 }{ $name } ({ $entity }): setting={ $first_count }, speakers={ $second_count }, voice=yes

journal.cli.sol.speakers.presence.cluster.statements.segments.conversations = { $quantity ->
   *[other] { $segments_quantity ->
   *[other] { $conversations_quantity ->
   *[other] 묶음 { $cluster }: 발언 { $statements }개, 구간 { $segments }개, 대화 { $conversations }개
}
}
}

journal.cli.sol.speakers.presence.cluster.was.not.found.run = 묶음 { $cluster_id } 항목을 찾지 못했습니다.{ $line_break }올바른 묶음 ID를 얻으려면 '{ $command }' 명령을 실행하세요.{ $line_break }

journal.cli.sol.speakers.presence.co.presence = { $line_break }함께 있음:

journal.cli.sol.speakers.presence.evidence.complete = 근거: 빠진 것 없음

journal.cli.sol.speakers.presence.evidence.gap.s = { $quantity ->
   *[other] 근거: 빠진 곳 { $gaps }개
}

journal.cli.sol.speakers.presence.mentions = { $line_break }언급:

journal.cli.sol.speakers.presence.no.candidate.entities.found = 후보 개체를 찾지 못했습니다.

journal.cli.sol.speakers.propagate.applied.applied.statements.in.segments = { $quantity ->
   *[other] { $segment_count_quantity ->
   *[other] 적용함: 발언 { $statement_count }개(구간 { $segment_count }개)
}
}

journal.cli.sol.speakers.propagate.errors = { $line_break }오류:

journal.cli.sol.speakers.propagate.nothing.else.would.change = 그 밖에 변경될 것은 없습니다.

journal.cli.sol.speakers.propagate.reverse.with.solstone.call.commit = 되돌리려면 다음 명령을 실행하세요: { $command } { $operation } { $old_speaker } { $new_speaker } { $option_commit }

journal.cli.sol.speakers.propagate.would.change.would.change.statements.in.segments = { $quantity ->
   *[other] { $segment_count_quantity ->
   *[other] 변경 예정: 발언 { $statement_count }개(구간 { $segment_count }개)
}
}

journal.cli.sol.speakers.rebuild.owner.guidance = 안내: { $step }

journal.cli.sol.speakers.rebuild.owner.next.step = 다음 단계: { $next_step }

journal.cli.sol.speakers.rebuild.owner.override.applied.true = 재정의 적용됨: true

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuild.did.not = 다시 만든 소유자 중심점을 쓰지 않았습니다.

journal.cli.sol.speakers.rebuild.owner.owner.centroid.rebuilt.principal.cluster = 소유자 중심점을 다시 만들었습니다(principal: { $principal }, cluster_size: { $cluster_size })

journal.cli.sol.speakers.rebuild.owner.owner.centroid.unchanged.evidence.already = 소유자 중심점은 변경되지 않았습니다. 근거가 이미 일치합니다.

journal.cli.sol.speakers.reject.owner.error.version.is.required = 오류: { $option_version } 옵션이 필요합니다.

journal.cli.sol.speakers.repair.check.status.advice.to.check.status.solstone.call = { $line_break }상태를 확인하려면:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.dry.run.complete = 완료:    { $spacing_2 }{ $complete }

journal.cli.sol.speakers.repair.dry.run.entities.with.voiceprints.to.remove = { $line_break }제거할 성문이 있는 개체: { $entities }

journal.cli.sol.speakers.repair.dry.run.gaps.detected = { $line_break }발견된 빠진 곳({ $gaps }):

journal.cli.sol.speakers.repair.dry.run.mode.dry.run = 모드:{ $spacing_6 }시험 실행

journal.cli.sol.speakers.repair.dry.run.rows = { $quantity ->
   *[other] { $spacing_2 }- { $id } ({ $rows }행)
}

journal.cli.sol.speakers.repair.dry.run.segments.to.repair = { $line_break }복구할 구간: { $segments }

journal.cli.sol.speakers.repair.in.progress.status.advice = { $line_break }저널에서 복구가 아직 실행 중일 수 있습니다. 다른 복구를 시작하지 마세요.{ $line_break }상태를 확인하려면:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.repair.refused.run.again = 문제를 해결한 다음 복구를 다시 실행하세요.

journal.cli.sol.speakers.repair.starting.speaker.contamination.repair = 섞인 화자 복구를 시작하는 중...

journal.cli.sol.speakers.repair.status.clean = 정상: { $spacing_5 }{ $clean }

journal.cli.sol.speakers.repair.status.last.failure = 마지막 실패: { $stage } ({ $code })

journal.cli.sol.speakers.repair.status.left.older.transcript = { $quantity ->
   *[other] 그대로 둠: 누가 말했는지에 대한 내 답이 이전 전사문에 속한 구간 { $count }개
}

journal.cli.sol.speakers.repair.status.left.recording.unusable = { $quantity ->
   *[other] 그대로 둠: 파일을 사용할 수 없거나, 이름이 누구를 뜻하는지에 대한 이전 선택을 사용할 수 없는 구간 { $count }개
}

journal.cli.sol.speakers.repair.status.left.rerun = 복구를 다시 실행해도 이 항목들은 바뀌지 않습니다. 내 저널의 로그에 각 항목의 이름과 이유가 있습니다.

journal.cli.sol.speakers.repair.status.left.samples.unusable = { $quantity ->
   *[other] 그대로 둠: 복구 작업이 편집할 수 없는 성문 파일 { $count }개
}

journal.cli.sol.speakers.repair.status.segments.repaired = 복구한 구간: { $count }

journal.cli.sol.speakers.repair.status.status = 상태:  { $spacing_4 }{ $status }

journal.cli.sol.speakers.repair.stopped.advice.to.resume.solstone.call.speakers = { $line_break }이어서 하려면:{ $line_break }{ $spacing_2 }{ $command } { $operation_id }{ $line_break }

journal.cli.sol.speakers.report.only = 보고만 함 — 저장하려면 { $option_commit } 옵션을 전달하세요.{ $line_break }

journal.cli.sol.speakers.resolve.names.ambiguous = { $line_break }모호성({ $count }):

journal.cli.sol.speakers.resolve.names.auto.merged = { $line_break }자동으로 합침({ $count }):

journal.cli.sol.speakers.resolve.names.entities.with.voiceprints = 성문이 있는 개체: { $count }

journal.cli.sol.speakers.resolve.names.high.similarity.pairs = 유사도가 높은 쌍: { $count }

journal.cli.sol.speakers.resolve.names.kept.separate = { $line_break }합치지 않기로 선택해 건너뜀({ $count }):

journal.cli.sol.speakers.resolve.names.merging.name.variants.can.t = 이름 변형 합치기는 되돌릴 수 없습니다. { $option_commit } 옵션 없이 보고서를 검토한 다음, 소유자가 승인하면 { $option_commit } { $option_yes } 옵션을 붙여 다시 실행하세요.

journal.cli.sol.speakers.resolve.names.pairs.compared = 비교한 쌍: { $count }

journal.cli.sol.speakers.resolve.names.resolving.speaker.name.variants = 화자 이름 변형을 정리하는 중...

journal.cli.sol.speakers.seed.from.imports.seeding.voiceprints.from.import.segments = 가져온 구간으로 성문의 바탕을 만드는 중...

journal.cli.sol.speakers.seed.from.imports.segments.with.speakers = 화자가 있는 구간: { $count }

journal.cli.sol.speakers.seed.from.imports.speakers.by.embedding.count = 임베딩 수별 화자:

journal.cli.sol.speakers.seed.from.imports.unmatched.speakers = { $line_break }일치하지 않은 화자({ $count }):

journal.cli.sol.speakers.sentences.sentences.for = { $day }/{ $stream }/{ $segment }/{ $source } 문장:

journal.cli.sol.speakers.tag.owner.owner.sentence.already.tagged = 이미 태그가 붙은 소유자 문장: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.tagged.owner.sentence = 소유자 문장에 태그를 붙임: { $day }/{ $stream_layout }/{ $stream }/{ $segment } #{ $sentence_id }

journal.cli.sol.speakers.tag.owner.voice.saved.updating = 내 목소리를 저장했습니다. 지금 내 저널이 모든 달의 지난 대화에 이름표를 다시 붙이고 있습니다.

journal.cli.sol.speakers.tag.owner.voice.saved.waiting = 내 목소리를 저장했습니다. 지난 대화는 하루 안에 업데이트됩니다.

journal.cli.sol.speakers.tag.owner.voice.unsaved = 내 목소리가 아직 저장되지 않았습니다. 이유를 보려면 { $command } 명령을 실행하세요.

journal.cli.sol.speakers.wipe.couldn.t.erase.now.it = 지금 영구 삭제하지 못했습니다. 휴지통에서 대기합니다

journal.cli.sol.speakers.wipe.erase.needs.commit = { $option_erase } 옵션에는 { $option_commit } 옵션이 필요합니다

journal.cli.sol.speakers.wipe.erased.erased = 영구 삭제됨

journal.cli.sol.speakers.wipe.files.b = { $quantity ->
   *[other] { $label }: 파일 { $files }개({ $bytes } B)
}

journal.cli.sol.speakers.wipe.in.the.trash = 휴지통에 있음

journal.cli.sol.speakers.wipe.in.the.trash.erases = 휴지통에 있음. 영구 삭제 예정일: { $day }

journal.cli.sol.speakers.wipe.total.files.b = { $quantity ->
   *[other] 합계 { $spacing_14 }: 파일 { $files }개({ $bytes } B)
}

journal.cli.sol.unsupported = 지원하지 않는 네이티브 { $solstone_name } 명령입니다.

journal.cli.sol.update.argument.automatic.conflict = { $automatic_flag } 및 { $unattended_flag } 옵션은 { $json_flag } 옵션과만 함께 사용할 수 있습니다

journal.cli.sol.update.argument.automatic.missing = { $automatic_flag } 옵션에는 다음 값이 필요합니다: { $automatic_values }

journal.cli.sol.update.argument.automatic.value = { $automatic_flag } 옵션의 값은 '{ $value }' 대신 다음 중 하나여야 합니다: { $automatic_values }

journal.cli.sol.update.argument.lane.missing = { $lane_flag } 옵션에는 값이 필요합니다

journal.cli.sol.update.argument.lane.utf8 = { $lane_flag } 값은 올바른 { $encoding } 형식이어야 합니다

journal.cli.sol.update.argument.lane.value = 잘못된 릴리스 채널 '{ $lane }'. 다음 중에서 선택하세요: { $lane_values }

journal.cli.sol.update.argument.mode.conflict.v2 = { $check_flag }, { $hold_flag }, { $unhold_flag } 옵션 중 하나만 선택하세요

journal.cli.sol.update.argument.unknown = 인식할 수 없는 플래그: { $flag }

journal.cli.sol.update.argument.utf8 = 인수는 올바른 { $encoding } 형식이어야 합니다

journal.cli.sol.update.argument.version.conflict = { $version_flag } 옵션은 { $check_flag }, { $hold_flag } 또는 { $unhold_flag } 옵션과 함께 사용할 수 없습니다

journal.cli.sol.update.argument.version.format = 잘못된 버전 형식 '{ $version }'. { $version_format } 또는 { $revision_format } 형식이어야 합니다

journal.cli.sol.update.argument.version.missing = { $version_flag } 옵션에는 값이 필요합니다

journal.cli.sol.update.argument.version.numeric = 잘못된 버전 형식 '{ $version }'. 구성 요소는 숫자여야 합니다

journal.cli.sol.update.argument.version.revision = '{ $version }'의 플랫폼 리비전이 잘못되었습니다. 리비전은 숫자여야 합니다

journal.cli.sol.update.argument.version.utf8 = { $version_flag } 값은 올바른 { $encoding } 형식이어야 합니다

journal.cli.sol.update.argument.yes.conflict = { $yes_flag } 옵션은 { $check_flag }, { $hold_flag } 또는 { $unhold_flag } 옵션과 함께 사용할 수 없습니다

journal.cli.sol.update.automatic.choice = 선택을 저장하지 못했습니다.

journal.cli.sol.update.automatic.home = 데이터 디렉터리를 찾지 못했습니다.

journal.cli.sol.update.automatic.ineligible = 이 설치는 스스로 업데이트할 수 없습니다. 자동 업데이트는 { $install_url }에서 설치한 경우에 작동합니다.

journal.cli.sol.update.automatic.ineligible.generic = 이 설치는 스스로 업데이트할 수 없습니다.

journal.cli.sol.update.automatic.linux = { $automatic_command } 명령은 linux에서 작동합니다.

journal.cli.sol.update.automatic.mixed = { $brand }의 일부만 시스템 패키지로 설치한 경우 자동 업데이트를 사용할 수 없습니다. 업데이트하려면 { $update_command } 명령을 실행하세요.

journal.cli.sol.update.automatic.off = 자동 업데이트가 꺼져 있습니다. 업데이트하려면 { $update_command } 명령을 실행하세요.

journal.cli.sol.update.automatic.on = 자동 업데이트가 켜져 있습니다. 내 저널은 절대 스스로 다시 시작하지 않습니다. 새 버전은 다음에 저널이 다시 시작될 때부터 실행됩니다.

journal.cli.sol.update.automatic.package.add = 패키지로 설치되었습니다. 시스템의 업데이트 프로그램으로 업데이트를 받으려면 { $brand } 저장소를 추가하세요: { $package_url }

journal.cli.sol.update.automatic.prefix = 설치 디렉터리의 이름을 서비스 파일에 넣을 수 없습니다.

journal.cli.sol.update.automatic.run = { $result ->
    [up-to-date] 자동 업데이트: 최신 상태
    [installed] 자동 업데이트: 새 버전을 설치함
    [off] 자동 업데이트: 자동 업데이트가 꺼져 있음
    [paused] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨
    [held] 자동 업데이트: 업데이트가 보류됨
    [hold-unknown] 자동 업데이트: 업데이트 보류 상태를 읽을 수 없음
    [offline] 자동 업데이트: 업데이트 서비스에 연결하지 못함
    [metered] 자동 업데이트: 데이터 제한이 없는 연결을 기다리는 중
    [waiting-for-signed-installer] 자동 업데이트: 다음 릴리스를 기다리는 중
    [busy] 자동 업데이트: 다른 업데이트가 실행 중이었음
    [not-eligible] 자동 업데이트: 이 설치는 스스로 업데이트할 수 없음
    *[failed] 자동 업데이트: 업데이트하지 못함({ $code })
    }

journal.cli.sol.update.automatic.session = 일일 업데이트 확인을 설정하지 못했습니다. systemd 사용자 세션이 실행 중이 아닐 수 있습니다.

journal.cli.sol.update.automatic.status = { $choice ->
    [on] 자동 업데이트: 켜짐
    [off] 자동 업데이트: 꺼짐
    [unasked] 자동 업데이트: 켜지 않음
    *[paused] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨
    }

journal.cli.sol.update.automatic.status.checked = { $choice ->
    [on] 자동 업데이트: 켜짐 · 마지막 확인: { $date }
    [off] 자동 업데이트: 꺼짐 · 마지막 확인: { $date }
    [unasked] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date }
    *[paused] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date }
    }

journal.cli.sol.update.automatic.status.off.result = { $result ->
    [up-to-date] 자동 업데이트: 꺼짐 · 최신 상태
    [installed] 자동 업데이트: 꺼짐 · 새 버전을 설치함
    [off] 자동 업데이트: 꺼짐 · 자동 업데이트가 꺼져 있음
    [paused] 자동 업데이트: 꺼짐 · 두 번 시도했지만 되지 않아 중지됨
    [held] 자동 업데이트: 꺼짐 · 업데이트가 보류됨
    [hold-unknown] 자동 업데이트: 꺼짐 · 업데이트 보류 상태를 읽을 수 없음
    [offline] 자동 업데이트: 꺼짐 · 업데이트 서비스에 연결하지 못함
    [metered] 자동 업데이트: 꺼짐 · 데이터 제한이 없는 연결을 기다리는 중
    [waiting-for-signed-installer] 자동 업데이트: 꺼짐 · 다음 릴리스를 기다리는 중
    [busy] 자동 업데이트: 꺼짐 · 다른 업데이트가 실행 중이었음
    [not-eligible] 자동 업데이트: 꺼짐 · 이 설치는 스스로 업데이트할 수 없음
    *[failed] 자동 업데이트: 꺼짐 · 업데이트하지 못함({ $code })
    }

journal.cli.sol.update.automatic.status.off.result.checked = { $result ->
    [up-to-date] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 최신 상태
    [installed] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 새 버전을 설치함
    [off] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 자동 업데이트가 꺼져 있음
    [paused] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 두 번 시도했지만 되지 않아 중지됨
    [held] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 업데이트가 보류됨
    [hold-unknown] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 업데이트 보류 상태를 읽을 수 없음
    [offline] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 업데이트 서비스에 연결하지 못함
    [metered] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 데이터 제한이 없는 연결을 기다리는 중
    [waiting-for-signed-installer] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 다음 릴리스를 기다리는 중
    [busy] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 다른 업데이트가 실행 중이었음
    [not-eligible] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 이 설치는 스스로 업데이트할 수 없음
    *[failed] 자동 업데이트: 꺼짐 · 마지막 확인: { $date } · 업데이트하지 못함({ $code })
    }

journal.cli.sol.update.automatic.status.on.result = { $result ->
    [up-to-date] 자동 업데이트: 켜짐 · 최신 상태
    [installed] 자동 업데이트: 켜짐 · 새 버전을 설치함
    [off] 자동 업데이트: 켜짐 · 자동 업데이트가 꺼져 있음
    [paused] 자동 업데이트: 켜짐 · 두 번 시도했지만 되지 않아 중지됨
    [held] 자동 업데이트: 켜짐 · 업데이트가 보류됨
    [hold-unknown] 자동 업데이트: 켜짐 · 업데이트 보류 상태를 읽을 수 없음
    [offline] 자동 업데이트: 켜짐 · 업데이트 서비스에 연결하지 못함
    [metered] 자동 업데이트: 켜짐 · 데이터 제한이 없는 연결을 기다리는 중
    [waiting-for-signed-installer] 자동 업데이트: 켜짐 · 다음 릴리스를 기다리는 중
    [busy] 자동 업데이트: 켜짐 · 다른 업데이트가 실행 중이었음
    [not-eligible] 자동 업데이트: 켜짐 · 이 설치는 스스로 업데이트할 수 없음
    *[failed] 자동 업데이트: 켜짐 · 업데이트하지 못함({ $code })
    }

journal.cli.sol.update.automatic.status.on.result.checked = { $result ->
    [up-to-date] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 최신 상태
    [installed] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 새 버전을 설치함
    [off] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 자동 업데이트가 꺼져 있음
    [paused] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 두 번 시도했지만 되지 않아 중지됨
    [held] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 업데이트가 보류됨
    [hold-unknown] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 업데이트 보류 상태를 읽을 수 없음
    [offline] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 업데이트 서비스에 연결하지 못함
    [metered] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 데이터 제한이 없는 연결을 기다리는 중
    [waiting-for-signed-installer] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 다음 릴리스를 기다리는 중
    [busy] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 다른 업데이트가 실행 중이었음
    [not-eligible] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 이 설치는 스스로 업데이트할 수 없음
    *[failed] 자동 업데이트: 켜짐 · 마지막 확인: { $date } · 업데이트하지 못함({ $code })
    }

journal.cli.sol.update.automatic.status.paused.result = { $result ->
    [up-to-date] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 최신 상태
    [installed] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 새 버전을 설치함
    [off] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 자동 업데이트가 꺼져 있음
    [paused] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 두 번 시도했지만 되지 않아 중지됨
    [held] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 업데이트가 보류됨
    [hold-unknown] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 업데이트 보류 상태를 읽을 수 없음
    [offline] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 업데이트 서비스에 연결하지 못함
    [metered] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 데이터 제한이 없는 연결을 기다리는 중
    [waiting-for-signed-installer] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 다음 릴리스를 기다리는 중
    [busy] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 다른 업데이트가 실행 중이었음
    [not-eligible] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 이 설치는 스스로 업데이트할 수 없음
    *[failed] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 업데이트하지 못함({ $code })
    }

journal.cli.sol.update.automatic.status.paused.result.checked = { $result ->
    [up-to-date] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 최신 상태
    [installed] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 새 버전을 설치함
    [off] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 자동 업데이트가 꺼져 있음
    [paused] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 두 번 시도했지만 되지 않아 중지됨
    [held] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 업데이트가 보류됨
    [hold-unknown] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 업데이트 보류 상태를 읽을 수 없음
    [offline] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 업데이트 서비스에 연결하지 못함
    [metered] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 데이터 제한이 없는 연결을 기다리는 중
    [waiting-for-signed-installer] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 다음 릴리스를 기다리는 중
    [busy] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 다른 업데이트가 실행 중이었음
    [not-eligible] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 이 설치는 스스로 업데이트할 수 없음
    *[failed] 자동 업데이트: 두 번 시도했지만 되지 않아 중지됨 · 마지막 확인: { $date } · 업데이트하지 못함({ $code })
    }

journal.cli.sol.update.automatic.status.unasked.result = { $result ->
    [up-to-date] 자동 업데이트: 켜지 않음 · 최신 상태
    [installed] 자동 업데이트: 켜지 않음 · 새 버전을 설치함
    [off] 자동 업데이트: 켜지 않음 · 자동 업데이트가 꺼져 있음
    [paused] 자동 업데이트: 켜지 않음 · 두 번 시도했지만 되지 않아 중지됨
    [held] 자동 업데이트: 켜지 않음 · 업데이트가 보류됨
    [hold-unknown] 자동 업데이트: 켜지 않음 · 업데이트 보류 상태를 읽을 수 없음
    [offline] 자동 업데이트: 켜지 않음 · 업데이트 서비스에 연결하지 못함
    [metered] 자동 업데이트: 켜지 않음 · 데이터 제한이 없는 연결을 기다리는 중
    [waiting-for-signed-installer] 자동 업데이트: 켜지 않음 · 다음 릴리스를 기다리는 중
    [busy] 자동 업데이트: 켜지 않음 · 다른 업데이트가 실행 중이었음
    [not-eligible] 자동 업데이트: 켜지 않음 · 이 설치는 스스로 업데이트할 수 없음
    *[failed] 자동 업데이트: 켜지 않음 · 업데이트하지 못함({ $code })
    }

journal.cli.sol.update.automatic.status.unasked.result.checked = { $result ->
    [up-to-date] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 최신 상태
    [installed] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 새 버전을 설치함
    [off] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 자동 업데이트가 꺼져 있음
    [paused] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 두 번 시도했지만 되지 않아 중지됨
    [held] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 업데이트가 보류됨
    [hold-unknown] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 업데이트 보류 상태를 읽을 수 없음
    [offline] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 업데이트 서비스에 연결하지 못함
    [metered] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 데이터 제한이 없는 연결을 기다리는 중
    [waiting-for-signed-installer] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 다음 릴리스를 기다리는 중
    [busy] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 다른 업데이트가 실행 중이었음
    [not-eligible] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 이 설치는 스스로 업데이트할 수 없음
    *[failed] 자동 업데이트: 켜지 않음 · 마지막 확인: { $date } · 업데이트하지 못함({ $code })
    }

journal.cli.sol.update.catalogue.download = 릴리스 목록을 가져오지 못했습니다.

journal.cli.sol.update.catalogue.key = 이 빌드의 릴리스 키를 읽을 수 없습니다.

journal.cli.sol.update.catalogue.lane = 알 수 없는 릴리스 채널: { $lane }

journal.cli.sol.update.catalogue.latest = 최신 릴리스 표시의 형식이 잘못되었습니다.

journal.cli.sol.update.catalogue.pin = 릴리스 목록이 다른 릴리스 키를 가리킵니다.

journal.cli.sol.update.catalogue.release = 릴리스 목록이 요청한 릴리스와 일치하지 않습니다.

journal.cli.sol.update.catalogue.schema.bad.catalogue.revision = 릴리스 목록이 잘못되었습니다: 잘못된 목록 리비전.

journal.cli.sol.update.catalogue.schema.bad.desktop.version = 릴리스 목록이 잘못되었습니다: 잘못된 데스크톱 버전.

journal.cli.sol.update.catalogue.schema.bad.installer = 릴리스 목록이 잘못되었습니다: 잘못된 설치 프로그램.

journal.cli.sol.update.catalogue.schema.bad.version = 릴리스 목록이 잘못되었습니다: 잘못된 버전.

journal.cli.sol.update.catalogue.schema.installer.in.an.unsupported.schema = 릴리스 목록이 잘못되었습니다: 지원하지 않는 스키마의 설치 프로그램.

journal.cli.sol.update.catalogue.schema.key.id = 릴리스 목록이 잘못되었습니다: 키 ID.

journal.cli.sol.update.catalogue.schema.no.journal.version = 릴리스 목록이 잘못되었습니다: 저널 버전 없음.

journal.cli.sol.update.catalogue.schema.no.version = 릴리스 목록이 잘못되었습니다: 버전 없음.

journal.cli.sol.update.catalogue.schema.not.json = 릴리스 목록이 잘못되었습니다: JSON 아님.

journal.cli.sol.update.catalogue.schema.unsupported.protocol = 릴리스 목록이 잘못되었습니다: 지원하지 않는 프로토콜.

journal.cli.sol.update.catalogue.schema.unsupported.schema = 릴리스 목록이 잘못되었습니다: 지원하지 않는 스키마.

journal.cli.sol.update.catalogue.signature = 릴리스 목록이 서명 검증을 통과하지 못했습니다.

journal.cli.sol.update.catalogue.version = 요청한 플랫폼 버전이 잘못되었습니다.

journal.cli.sol.update.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }설치된 { $brand } 저널과 앱 업데이트.{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $check_option }{ $gap_6 }아무것도 변경하지 않고 사용 가능한 업데이트가 있는지 확인{ $line_break }{ $indent_2 }{ $json_option }{ $gap_7 }JSON 형식으로 출력{ $line_break }{ $indent_2 }{ $lane_option }{ $gap_7 }따를 릴리스 채널({ $lane_values }){ $line_break }{ $indent_2 }{ $version_option }{ $gap_4 }설치할 특정 대상 버전{ $line_break }{ $indent_2 }{ $hold_option }{ $gap_7 }이후 업데이트가 설치되지 않도록 업데이트 보류{ $line_break }{ $indent_2 }{ $unhold_option }{ $gap_5 }업데이트 보류 해제{ $line_break }{ $indent_2 }{ $yes_option }{ $gap_8 }무인 업데이트 질문을 모두 수락{ $line_break }{ $indent_2 }{ $automatic_option }{ $gap_2 }{ $automatic_values }: 내 저널이 하루에 한 번 스스로 업데이트할지 여부{ $line_break }{ $indent_2 }{ $help_option }{ $gap_7 }이 도움말 메시지 표시

journal.cli.sol.update.receipt.claimed.twice = 구성 요소 { $component } 항목이 디렉터리 설치와 패키지의 확인 기록 양쪽에 있습니다

journal.cli.sol.update.receipt.duplicate.roles = journal 구성 요소와 cli 구성 요소가 모두 기록에 있습니다

journal.cli.sol.update.receipt.incomplete = 설치 확인 기록이 불완전하거나 지원되지 않습니다. 원래 설치 프로그램으로 복구하세요.

journal.cli.sol.update.receipt.key.duplicate = 중복된 키 { $key }

journal.cli.sol.update.receipt.key.outside = 섹션 밖에 있는 키

journal.cli.sol.update.receipt.line.invalid = 형식이 잘못된 줄: { $line }

journal.cli.sol.update.receipt.line.pair = key=value 형식이 아님

journal.cli.sol.update.receipt.native.file = 네이티브 { $receipt_file } 항목이 일반 파일이 아닙니다

journal.cli.sol.update.receipt.native.malformed = 네이티브 { $receipt_file } 파일의 형식이 잘못되었습니다: { $detail }

journal.cli.sol.update.receipt.native.route = 네이티브 설치 확인 기록의 route 값은 tree여야 합니다

journal.cli.sol.update.receipt.native.schema = 네이티브 설치 확인 기록의 { $schema_field } 값은 1이어야 합니다

journal.cli.sol.update.receipt.native.version = 설치된 버전이 설치 확인 기록의 { $journal_field } 값과 일치하지 않습니다

journal.cli.sol.update.receipt.package.file = 패키지의 { $config_file } 항목이 일반 파일이 아닙니다

journal.cli.sol.update.receipt.package.malformed = 패키지의 { $config_file } 파일 형식이 잘못되었습니다: { $detail }

journal.cli.sol.update.receipt.section.duplicate = 중복된 섹션 [{ $section }]

journal.cli.sol.update.receipt.section.key.duplicate = [{ $section }] 섹션의 중복된 키 { $key }

journal.cli.sol.update.receipt.section.unclosed = 닫히지 않은 섹션 헤더

journal.cli.sol.update.receipt.section.unknown = { $config_file } 파일에 인식할 수 없는 섹션이 있습니다: { $section }

journal.cli.sol.update.receipt.unrecorded = 이 저널은 { $brand } 설치 프로그램 없이 패키지로 설치되어 { $update_command } 명령으로 아직 업데이트할 수 없습니다. { $install_command } 명령을 한 번 실행하세요. 이 명령이 설치된 파일을 서명된 릴리스와 대조하며, 그 뒤에는 { $update_command } 명령으로 업데이트됩니다.

journal.cli.sol.update.receipt.user.file = 사용자의 { $config_file } 항목이 일반 파일이 아닙니다

journal.cli.sol.update.receipt.user.malformed = 사용자의 { $config_file } 파일 형식이 잘못되었습니다: { $detail }

journal.cli.sol.update.report.available = 업데이트를 사용할 수 있습니다.

journal.cli.sol.update.report.available.package.add = 업데이트를 사용할 수 있습니다. 패키지로 설치되었습니다. 시스템의 업데이트 프로그램으로 업데이트를 받으려면 { $brand } 저장소를 추가하세요: { $package_url }

journal.cli.sol.update.report.available.package.configured = 업데이트를 사용할 수 있습니다. 패키지로 설치되었습니다. 업데이트는 시스템의 업데이트 프로그램을 통해 제공됩니다.

journal.cli.sol.update.report.catalogue.invalid = 선택한 릴리스 메타데이터가 잘못되었습니다.

journal.cli.sol.update.report.checkout = 이 사본은 소스 체크아웃입니다. 업데이트하려면 릴리스된 저널을 설치하세요.

journal.cli.sol.update.report.current = 내 저널이 최신 상태입니다.

journal.cli.sol.update.report.current.package.add = 내 저널이 최신 상태입니다. 패키지로 설치되었습니다. 시스템의 업데이트 프로그램으로 업데이트를 받으려면 { $brand } 저장소를 추가하세요: { $package_url }

journal.cli.sol.update.report.current.package.configured = 내 저널이 최신 상태입니다. 패키지로 설치되었습니다. 업데이트는 시스템의 업데이트 프로그램을 통해 제공됩니다.

journal.cli.sol.update.report.held = 업데이트가 보류되어 있습니다. 보류를 해제하려면 { $unhold_command } 명령을 실행하세요.

journal.cli.sol.update.report.hold.changed = 업데이트 보류 상태를 읽을 수 없습니다. 아무것도 변경하지 않았습니다.

journal.cli.sol.update.report.hold.off = 업데이트가 더 이상 보류되지 않습니다.

journal.cli.sol.update.report.hold.on = 업데이트가 보류되어 있습니다.

journal.cli.sol.update.report.hold.save = 업데이트 보류를 저장하지 못했습니다. 데이터 디렉터리의 권한을 확인하세요.

journal.cli.sol.update.report.hold.unreadable = 업데이트 보류 상태를 읽을 수 없습니다.

journal.cli.sol.update.report.install.directory = 설치 디렉터리를 확인하지 못했습니다.

journal.cli.sol.update.report.installer.arguments = 설치 프로그램의 인수가 잘못되었습니다.

journal.cli.sol.update.report.installer.failed = 설치하지 못했습니다. 원래 설치 프로그램으로 복구하세요.

journal.cli.sol.update.report.installer.fetch = 설치 프로그램을 가져오지 못했습니다.

journal.cli.sol.update.report.installer.run = 설치 프로그램을 실행하지 못했습니다.

journal.cli.sol.update.report.installer.tookover = 내 저널을 업데이트했습니다. 이제 저널은 지금 있는 위치에서 { $brand } 설치 프로그램으로 업데이트됩니다.

journal.cli.sol.update.report.installer.updated = 내 저널을 업데이트했습니다.

journal.cli.sol.update.report.linux = { $update_command } 명령은 linux에서 사용할 수 있습니다.

journal.cli.sol.update.report.mode = 이 모드는 업데이트가 아닙니다.

journal.cli.sol.update.report.owner.unknown = 이 { $brand } 사본이 어떻게 설치되었는지 확인하지 못했습니다. 설치할 때 사용한 설치 프로그램으로 업데이트하세요.

journal.cli.sol.update.report.unknown = 업데이트 상태를 알 수 없습니다.

journal.cli.sol.update.summary.failure = { $code }: { $message }

journal.cli.sol.update.summary.hold.held = 보류 상태: 보류됨

journal.cli.sol.update.summary.hold.unheld = 보류 상태: 보류되지 않음

journal.cli.sol.update.summary.hold.unknown = 보류 상태: 알 수 없음

journal.cli.sol.update.summary.journal = 저널: { $value }

journal.cli.sol.update.summary.lane = 릴리스 채널: { $value }

journal.cli.sol.update.summary.platform = 플랫폼: { $value }

journal.cli.sol.update.summary.route = 설치 방식: { $value }

journal.cli.sol.update.summary.target = 사용 가능: { $available } (저널 { $journal })

journal.cli.sol.usage = 사용법: { $syntax }

journal.cli.top.crashed.attempts = { $name } (시도: { $attempts }회)

journal.cli.top.crashed.crashed = { $name } (비정상 종료됨. 시도: { $attempts }회)

journal.cli.top.crashed.heading.attention = 확인이 필요한 서비스:

journal.cli.top.crashed.heading.crashed = 비정상 종료됨:

journal.cli.top.crashed.retrying = { $name } (재시도 중. 시도: { $attempts }회)

journal.cli.top.error.apply = 터미널 모드 적용 실패: { $detail }

journal.cli.top.error.journal.config = 저널 구성: { $detail }

journal.cli.top.error.screen = 터미널 화면 전환 실패: { $detail }

journal.cli.top.error.stdin.not.tty = stdin이 터미널이 아닙니다

journal.cli.top.error.stdout.not.tty = stdout이 터미널이 아닙니다

journal.cli.top.error.terminal = 터미널 오류: { $detail }

journal.cli.top.error.transport = 전송 오류: { $detail }

journal.cli.top.error.width = 터미널 너비 확인 실패: { $detail }

journal.cli.top.error.width.unavailable = 터미널 너비를 알 수 없습니다

journal.cli.top.footer.empty = q: 종료

journal.cli.top.footer.multi = ↑/↓: 이동  q: 종료

journal.cli.top.header.last.log = 마지막 로그

journal.cli.top.header.mb = MB

journal.cli.top.header.percent = %

journal.cli.top.header.pid = PID

journal.cli.top.header.runtime = 실행 시간

journal.cli.top.header.service = 서비스

journal.cli.top.header.task = 작업

journal.cli.top.header.uptime = 가동 시간

journal.cli.top.malformed.events = 형식이 잘못된 이벤트: { $count } ({ $reason })

journal.cli.top.observe.describe = 화면 분석

journal.cli.top.observe.idle = [활동 없음]

journal.cli.top.observe.idle.locked = [활동 없음] 잠김

journal.cli.top.observe.live.badge = [실시간]

journal.cli.top.observe.recent = 최근: { $segments }

journal.cli.top.observe.screencast = 화면 녹화 { $elapsed }

journal.cli.top.observe.tmux.badge = [TMUX]

journal.cli.top.observe.tmux.captures =
    { $quantity ->
       *[other] 화면 이미지 { $count }장
    }

journal.cli.top.observe.transcribe = 전사

journal.cli.top.observe.voice = 음성 { $hits }

journal.cli.top.queued = 대기열에 있음: { $commands }

journal.cli.top.reconnecting = (다시 연결하는 중)

journal.cli.top.section.observe = 수신

journal.cli.top.section.think = 생각

journal.cli.top.section.thinking.health = 생각 상태

journal.cli.top.task.status.failed = 실패

journal.cli.top.task.status.gone = 사라짐

journal.cli.top.task.status.ok = 정상

journal.cli.top.think.agents = { $total_quantity ->
   *[other] 실행 { $completed }/{ $total }회
}

journal.cli.top.think.last.failed = 실패 { $failed }회

journal.cli.top.think.last.prefix = 마지막: 성공 { $success }회

journal.cli.top.think.segments = 구간 { $completed }/{ $total }

journal.cli.top.thinking.checking = (확인 중)

journal.cli.top.thinking.unavailable = (상태를 확인할 수 없음)

journal.cli.top.title = solstone 활동 관리자

journal.cli.top.unknown = 알 수 없음

journal.cli.top.waiting.services = (서비스 대기 중)

journal.cli.top.waiting.status = (상태 대기 중)

journal.cli.top.waiting.think = (생각 대기 중)

journal.cli.backup.offload.restore.storage.elsewhere.days = { $days_quantity ->
   *[other] 내 저널이 { $days }개 날짜의 일부 녹음·녹화를 이전 저장소에 백업했습니다. 그 저장소를 그대로 두세요. 그 저장소로 다시 전환할 수 있으면 거기에서 이 녹음·녹화의 복원을 시도할 수 있습니다.
}

journal.cli.backup.offload.restore.storage.unknown.days = { $days_quantity ->
   *[other] { $days }개 날짜의 일부 녹음·녹화가 어느 백업에 있는지 내 저널이 알 수 없습니다. 어느 백업인지 확인할 때까지 이전 백업 저장소를 모두 그대로 두세요.
}

journal.cli.sol.import.host.guidance.v2 = `{ $auto } { $guidance }` 형식은 지원하지 않습니다. 대신 `{ $timestamp }` 옵션을 사용하세요.

journal.cli.sol.journal.retention.older = 실행 중인 내 저널이 이 명령보다 이전 버전이므로 아무것도 변경되지 않았습니다. 저널이 실행되는 컴퓨터에서 저널을 다시 시작한 다음 다시 시도하세요. 이 메시지가 다시 표시되면 그 컴퓨터에 설치된 버전도 이전 버전이므로, 거기서 { $brand }을 업데이트하고 저널을 한 번 더 다시 시작하세요.

journal.cli.sol.skills.setup.warning.fix = 그 자리에 { $brand } 스킬을 두려면 { $paths } 항목을 다른 곳으로 옮긴 다음 { $command } 명령을 실행하세요

journal.cli.sol.health.index.checking = 검색을 확인하는 중…

journal.cli.sol.health.backlog.checking = 아직 작업이 필요한 구간을 확인하는 중…

journal.cli.sol.health.index.refresh = 마지막 검색 확인 시작: { $age }. 다시 확인하는 중…

journal.cli.sol.health.backlog.refresh = 마지막 구간 확인 시작: { $age }. 다시 확인하는 중…

journal.cli.backup.destination.saved.unchecked = 백업 위치를 저장했지만, 내 저널이 그 위치를 확인하지 못했습니다. { $error }

journal.cli.backup.destination.concurrent = 확인하는 동안 백업이 켜져서 이 백업 위치를 저장하지 않았습니다. { $error }

journal.cli.sol.speakers.voice.code = 목소리 코드

journal.cli.sol.speakers.voice.empty = 이 목소리에 사용할 수 있는 샘플이 없습니다.

journal.cli.sol.speakers.voice.required = `solstone call speakers presence { $cluster_id }` 명령을 실행하세요. 그런 다음 `--lines-digest CODE` 옵션을 붙여 목소리에 이름을 지정하거나 목소리를 무시하는 명령을 다시 시도하세요.

journal.cli.sol.speakers.voice.changed = 이 목소리가 바뀌었습니다. `solstone call speakers presence { $cluster_id }` 명령을 다시 실행하세요.

journal.cli.signin.store.unavailable = 내 저널이 실행되는 컴퓨터에서 저널이 지금 키 저장소를 열 수 없습니다. 잠시 후에 다시 시도하세요.

journal.cli.signin.store.locked = 내 저널이 실행되는 컴퓨터의 키 모음이 잠겨 있습니다. 잠금을 해제하고 다시 시도하세요.

journal.cli.sol.skills.setup.warning.message = { $paths }에 이미 있던 항목을 그대로 두었습니다

journal.cli.sol.skills.status.conflict = { $agent } { $skill } 충돌

journal.cli.sol.skills.status.outdated = { $agent } { $skill } 이전 버전

journal.cli.sol.skills.warning.conflict = 경고: { $agent } { $skill } -> { $path } (기존 링크를 보존함. 대신 { $brand } 스킬을 두려면 { $path } 항목을 다른 곳으로 옮긴 다음 { $command } 명령을 실행하세요)

journal.cli.sol.skills.warning.uninstall.conflict = 경고: { $agent } { $skill } -> { $path } (다른 위치를 가리켜 그대로 둠)

journal.cli.sol.settings.region.help = { $flag } 옵션에 { $example } 같은 두 글자 ISO 국가 코드나 { $kosovo } 코드를 사용하세요. 내 저널이 있는 컴퓨터의 설정을 다시 따르려면 { $reset } 옵션을 사용하세요.

journal.cli.sol.settings.region.unconfirmed = 국가를 확인하지 못했습니다. { $command } 명령으로 확인하세요. 국가가 바뀌지 않았다면 내 저널을 업데이트한 다음 국가 변경만 다시 시도하세요.
