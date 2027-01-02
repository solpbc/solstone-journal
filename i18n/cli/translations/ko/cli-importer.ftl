journal.cli.doctor.backlog.backfill.consolidation.failed = 이전 내역의 개체 업데이트 실패: { $error }

journal.cli.doctor.backlog.backfill.consolidation.fix = 위 오류의 원인을 해결하고 { $path } 경로가 있으면 제거한 다음, 내 저널을 다시 시작해 재시도하세요

journal.cli.doctor.backlog.backfill.consolidation.unreadable = 이전 내역의 개체 업데이트 상태를 읽지 못했습니다: { $error }

journal.cli.doctor.backlog.band = { $recording_count ->
   *[other] 우선순위 그룹 { $band }: 구간 { $recordings }개 준비됨 / { $recordings_left }개 남음, 일일 결과물 { $output_count ->
       *[other] { $outputs }개
    } 준비됨 / { $outputs_left }개 남음, 활동 { $activity_count ->
       *[other] { $activities }개
    } 남음, 소유자 요청 { $request_count ->
       *[other] { $requests }건
    }, 권한 대기 중 { $permission }건, 전제 조건 대기 중 { $prerequisites }건
}

journal.cli.doctor.backlog.caught = 밀린 항목 없음

journal.cli.doctor.backlog.caught.capped = { $day_count ->
   *[other] 밀린 항목 없음. { $unit_count ->
       *[other] 한도에 도달한 일일 작업이
    } 있는 채로 완료된 날 { $days }일
}

journal.cli.doctor.backlog.change.recorded = { $name } 작업이 { $location }에 변경 사항을 남겼습니다. 그 날짜를 다시 처리하기 전에 남은 변경 사항을 해결하세요

journal.cli.doctor.backlog.change.started = { $name } 작업이 { $location }에서 변경을 시작했을 수 있지만 완료가 확인되지 않았습니다. 다시 처리하기 전에 진행 중인 변경을 해결하세요

journal.cli.doctor.backlog.checked = 최근 작업 확인됨

journal.cli.doctor.backlog.checked.capped = { $day_count ->
   *[other] 최근 작업 확인됨. { $unit_count ->
       *[other] 한도에 도달한 일일 작업이
    } 있는 채로 완료된 날 { $days }일
}

journal.cli.doctor.backlog.deferred = { $name } 작업이 { $location }에서 중지되었습니다. 현지 날짜가 바뀐 뒤의 실행에서 다시 시도할 수 있습니다

journal.cli.doctor.backlog.deferred.reason = { $name } 작업이 { $location }에서 중지되었습니다(이유: { $reason }). 현지 날짜가 바뀐 뒤의 실행에서 다시 시도할 수 있습니다

journal.cli.doctor.backlog.eligible = { $name } 작업이 { $location }에서 중지되었습니다. 조건이 맞는 다음 실행에서 다시 시도할 수 있습니다

journal.cli.doctor.backlog.eligible.reason = { $name } 작업이 { $location }에서 중지되었습니다(이유: { $reason }). 조건이 맞는 다음 실행에서 다시 시도할 수 있습니다

journal.cli.doctor.backlog.empty.date = 없음

journal.cli.doctor.backlog.exhausted = { $name } 작업이 자동 재시도 후에도 { $location }에서 중지되었습니다. { $command } 명령을 실행하세요

journal.cli.doctor.backlog.exhausted.reason = { $name } 작업이 자동 재시도 후에도 { $location }에서 중지되었습니다(이유: { $reason }). { $command } 명령을 실행하세요

journal.cli.doctor.backlog.hold.retry = { $day }: { $reason } (재시도할 작업: { $unit })

journal.cli.doctor.backlog.inventory.partial.current = { $quantity ->
   *[other] 총 { $total }일 중 { $inspected }일 점검함({ $oldest }~{ $newest }), { $as_of } 기준. { $bands }. 점검이 끝나지 않음. 따로 둠: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.current.clear = { $quantity ->
   *[other] 총 { $total }일 중 { $inspected }일 점검함({ $oldest }~{ $newest }), { $as_of } 기준. { $bands }. 점검이 끝나지 않음
}

journal.cli.doctor.backlog.inventory.partial.last = { $quantity ->
   *[other] 총 { $total }일 중 { $inspected }일 점검함({ $oldest }~{ $newest }), { $as_of } 기준. { $bands }. 점검이 끝나지 않음. 마지막으로 알려진 진행 상황. 따로 둠: { $holds }
}

journal.cli.doctor.backlog.inventory.partial.last.clear = { $quantity ->
   *[other] 총 { $total }일 중 { $inspected }일 점검함({ $oldest }~{ $newest }), { $as_of } 기준. { $bands }. 점검이 끝나지 않음. 마지막으로 알려진 진행 상황
}

journal.cli.doctor.backlog.inventory.whole.current = { $quantity ->
   *[other] 총 { $total }일 중 { $inspected }일 점검함({ $oldest }~{ $newest }), { $as_of } 기준. { $bands }. 저널 전체 점검. 따로 둠: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.current.clear = { $quantity ->
   *[other] 총 { $total }일 중 { $inspected }일 점검함({ $oldest }~{ $newest }), { $as_of } 기준. { $bands }. 저널 전체 점검
}

journal.cli.doctor.backlog.inventory.whole.last = { $quantity ->
   *[other] 총 { $total }일 중 { $inspected }일 점검함({ $oldest }~{ $newest }), { $as_of } 기준. { $bands }. 저널 전체 점검. 마지막으로 알려진 진행 상황. 따로 둠: { $holds }
}

journal.cli.doctor.backlog.inventory.whole.last.clear = { $quantity ->
   *[other] 총 { $total }일 중 { $inspected }일 점검함({ $oldest }~{ $newest }), { $as_of } 기준. { $bands }. 저널 전체 점검. 마지막으로 알려진 진행 상황
}

journal.cli.doctor.backlog.pending = 대기 중: { $days }

journal.cli.doctor.backlog.pending.counts = { $pending_count ->
   *[other] 대기 중 { $pending }일, 멈춤 { $stuck_count ->
       *[other] { $stuck }일
    }
}

journal.cli.doctor.backlog.pending.oldest = { $pending_count ->
   *[other] 대기 중 { $pending }일, 멈춤 { $stuck_count ->
       *[other] { $stuck }일
    }. 아직 끝나지 않은 가장 이른 날짜: { $day }
}

journal.cli.doctor.backlog.resolve = { $name } 작업이 { $location }에서 중지되었습니다. 지난 날짜를 다시 처리하기 전에 충돌을 해결하세요

journal.cli.doctor.backlog.resolve.reason = { $name } 작업이 { $location }에서 중지되었습니다(이유: { $reason }). 지난 날짜를 다시 처리하기 전에 충돌을 해결하세요

journal.cli.doctor.backlog.retry = { $name } 작업이 { $location }에서 중지되었습니다. { $command } 명령을 실행하세요

journal.cli.doctor.backlog.retry.reason = { $name } 작업이 { $location }에서 중지되었습니다(이유: { $reason }). { $command } 명령을 실행하세요

journal.cli.doctor.backlog.review.started = { $name } 작업이 { $location }에서 개체 검토 변경을 시작했을 수 있지만 완료가 확인되지 않았습니다. 다시 처리하기 전에 진행 중인 변경을 해결하세요

journal.cli.doctor.backlog.stuck = 멈춤: { $days }

journal.cli.doctor.backlog.unfinished = { $activity_count ->
   *[other] 처리가 끝난 날 { $day_count ->
       *[other] { $days }일
    }에서 활동 { $activities }개 처리를 마치지 못했습니다
}

journal.cli.doctor.backlog.unknown = 알 수 없음: { $days }

journal.cli.doctor.backlog.unknown.count = { $quantity ->
   *[other] 완전히 확인하지 못했습니다. 알 수 없는 날 { $days }일
}

journal.cli.doctor.backup.association = { $association ->
    [unbound] 설정과의 연결을 알 수 없음, 이력만 있음
    [unknown] 현재 설정과의 연결을 확인할 수 없음
    [superseded] 새 설정으로 대체된 이전 설정, 이력만 있음
    [current] 선택한 설정과 일치
   *[invalid] 저장된 설정 연결을 사용할 수 없음
}

journal.cli.doctor.backup.attempt.incomplete = { $outcome ->
    [success] 백업 켜짐. 가장 최근에 저장된 시도: 복사 성공({ $date }). 일부 파일이 복사되지 않음. { $history }. { $association }
    [incomplete] 백업 켜짐. 가장 최근에 저장된 시도: 복사 불완전({ $date }). 일부 파일이 복사되지 않음. { $history }. { $association }
   *[failed] 백업 켜짐. 가장 최근에 저장된 시도: 실패({ $date }). 일부 파일이 복사되지 않음. { $history }. { $association }
}

journal.cli.doctor.backup.attempt.locked = { $outcome ->
    [success] 백업 켜짐. 가장 최근에 저장된 시도: 복사 성공({ $date }). 저장소가 잠겨 있었음. { $history }. { $association }
    [incomplete] 백업 켜짐. 가장 최근에 저장된 시도: 복사 불완전({ $date }). 저장소가 잠겨 있었음. { $history }. { $association }
   *[failed] 백업 켜짐. 가장 최근에 저장된 시도: 실패({ $date }). 저장소가 잠겨 있었음. { $history }. { $association }
}

journal.cli.doctor.backup.attempt.ordinary = { $outcome ->
    [success] 백업 켜짐. 가장 최근에 저장된 시도: 복사 성공({ $date }). { $history }. { $association }
    [incomplete] 백업 켜짐. 가장 최근에 저장된 시도: 복사 불완전({ $date }). { $history }. { $association }
   *[failed] 백업 켜짐. 가장 최근에 저장된 시도: 실패({ $date }). { $history }. { $association }
}

journal.cli.doctor.backup.attempt.refused = { $outcome ->
    [success] 백업 켜짐. 가장 최근에 저장된 시도: 복사 성공({ $date }). 백업 키가 거부됨. { $history }. { $association }
    [incomplete] 백업 켜짐. 가장 최근에 저장된 시도: 복사 불완전({ $date }). 백업 키가 거부됨. { $history }. { $association }
   *[failed] 백업 켜짐. 가장 최근에 저장된 시도: 실패({ $date }). 백업 키가 거부됨. { $history }. { $association }
}

journal.cli.doctor.backup.attempt.timeout = { $outcome ->
    [success] 백업 켜짐. 가장 최근에 저장된 시도: 복사 성공({ $date }). 시간 초과. { $history }. { $association }
    [incomplete] 백업 켜짐. 가장 최근에 저장된 시도: 복사 불완전({ $date }). 시간 초과. { $history }. { $association }
   *[failed] 백업 켜짐. 가장 최근에 저장된 시도: 실패({ $date }). 시간 초과. { $history }. { $association }
}

journal.cli.doctor.backup.attempt.unknown = { $outcome ->
    [success] 백업 켜짐. 가장 최근에 저장된 시도: 복사 성공({ $date }). 원인을 알 수 없음. { $history }. { $association }
    [incomplete] 백업 켜짐. 가장 최근에 저장된 시도: 복사 불완전({ $date }). 원인을 알 수 없음. { $history }. { $association }
   *[failed] 백업 켜짐. 가장 최근에 저장된 시도: 실패({ $date }). 원인을 알 수 없음. { $history }. { $association }
}

journal.cli.doctor.backup.check.failed = { $found ->
    [damage] 백업 켜짐. 가장 최근에 저장된 표본 확인: 실패({ $date }). 손상 발견
    [refused] 백업 켜짐. 가장 최근에 저장된 표본 확인: 실패({ $date }). 백업 키가 거부됨
    [missing] 백업 켜짐. 가장 최근에 저장된 표본 확인: 실패({ $date }). 백업 위치에 백업 없음
   *[unrecorded] 백업 켜짐. 가장 최근에 저장된 표본 확인: 실패({ $date })
}

journal.cli.doctor.backup.check.failed.elsewhere = { $found ->
    [damage] 백업 켜짐. 가장 최근에 저장된 표본 확인: 실패({ $date }). 손상 발견. 새 설정으로 대체된 이전 설정이며, 백업으로 옮긴 미디어의 유일한 사본이 여기에 있었을 수 있음
    [refused] 백업 켜짐. 가장 최근에 저장된 표본 확인: 실패({ $date }). 백업 키가 거부됨. 새 설정으로 대체된 이전 설정이며, 백업으로 옮긴 미디어의 유일한 사본이 여기에 있었을 수 있음
   *[missing] 백업 켜짐. 가장 최근에 저장된 표본 확인: 실패({ $date }). 백업 위치에 백업 없음. 새 설정으로 대체된 이전 설정이며, 백업으로 옮긴 미디어의 유일한 사본이 여기에 있었을 수 있음
}

journal.cli.doctor.backup.date.unknown = 날짜를 알 수 없음

journal.cli.doctor.backup.history.incomplete.dated = { $quantity ->
   *[other] 마지막으로 성공한 사본(이전 이력): { $date }의 스냅샷 { $snapshot }, { $seconds }초 경과. 불완전한 사본으로 일부 파일이 복사되지 않음. 현재 데이터 범위와 검증 여부는 알 수 없음
}

journal.cli.doctor.backup.history.incomplete.undated = 마지막으로 성공한 사본(이전 이력): { $date }의 스냅샷 { $snapshot }, 경과 시간을 알 수 없음. 불완전한 사본으로 일부 파일이 복사되지 않음. 현재 데이터 범위와 검증 여부는 알 수 없음

journal.cli.doctor.backup.history.success.dated = { $quantity ->
   *[other] 마지막으로 성공한 사본(이전 이력): { $date }의 스냅샷 { $snapshot }, { $seconds }초 경과. 현재 데이터 범위와 검증 여부는 알 수 없음
}

journal.cli.doctor.backup.history.success.undated = 마지막으로 성공한 사본(이전 이력): { $date }의 스냅샷 { $snapshot }, 경과 시간을 알 수 없음. 현재 데이터 범위와 검증 여부는 알 수 없음

journal.cli.doctor.backup.history.unknown = 마지막으로 성공한 사본을 알 수 없음

journal.cli.doctor.backup.invalid.history = 백업 켜짐. 저장된 상태를 확인할 수 없음. { $history }

journal.cli.doctor.backup.paused.history = 소유자가 { $date }부터 백업을 일시 중지함. { $history }

journal.cli.doctor.backup.see.status = 오류를 보려면 `{ $command_status }` 명령을 실행하세요

journal.cli.doctor.backup.snapshot.unknown = 알 수 없음

journal.cli.doctor.backup.status.invalid.pause = 백업 상태를 확인할 수 없음: 잘못된 일시 중지 설정

journal.cli.doctor.backup.status.invalid.settings = 백업 상태를 확인할 수 없음: 잘못된 백업 설정

journal.cli.doctor.backup.status.invalid.switch = 백업 상태를 확인할 수 없음: 잘못된 켜기/끄기 설정

journal.cli.doctor.backup.status.no.attempt = 백업 켜짐. 저장된 시도 없음

journal.cli.doctor.backup.status.off = 백업 꺼짐

journal.cli.doctor.backup.status.taken.over = 백업 꺼짐. 내 저널의 다른 사본이 암호화 백업을 넘겨받음

journal.cli.doctor.backup.status.unavailable.journal = 백업 상태를 확인할 수 없음: 저널을 읽을 수 없음

journal.cli.doctor.backup.status.unavailable.settings = 백업 상태를 확인할 수 없음: 설정을 읽을 수 없음

journal.cli.doctor.backup.status.unconfigured = 백업이 구성되지 않음

journal.cli.doctor.brain.age.unknown = 알 수 없음

journal.cli.doctor.brain.no.component = 없음

journal.cli.doctor.brain.report = { $headline }; { $state_key }={ $state }; { $reason_key }={ $reason }; { $component_key }={ $component }; { $age_key }={ $age }

journal.cli.doctor.brain.unknown = 알 수 없음: 두뇌 상태를 확인할 수 없음

journal.cli.doctor.brain.unknown.reason = 알 수 없음: { $reason }

journal.cli.doctor.capture.health.active = { $rollup }. 내 저널에 추가한 적이 있는 모든 기기의 { $brand } 앱이 최신 상태입니다

journal.cli.doctor.capture.health.data.unavailable = { $rollup }. 기기 활동을 확인할 수 없음

journal.cli.doctor.capture.health.inspect = 각 기기를 살펴보려면 { $health_path } 페이지를 여세요

journal.cli.doctor.capture.health.no.senders = { $rollup }. { $brand } 앱이 아직 내 저널에 아무것도 추가하지 않았습니다

journal.cli.doctor.capture.health.quiet = { $rollup }. 저장된 업로드 거부 없음. 마지막 전달 시각은 기기에서 확인하세요

journal.cli.doctor.capture.health.registry.unavailable = { $rollup }. 기기 목록을 사용할 수 없음

journal.cli.doctor.capture.recent = { $client } 기기의 { $brand } 앱이 마지막으로 추가한 때: { $hours }시간 전

journal.cli.doctor.capture.recent.sources = { $quantity ->
   *[other] { $client } 기기의 { $brand } 앱이 마지막으로 추가한 때: { $hours }시간 전(확인이 필요한 소스: { $sources })
}

journal.cli.doctor.capture.rollup = { $rollup }. { $devices }

journal.cli.doctor.capture.sources = { $client } 기기의 { $brand } 앱이 다음 항목을 추가하는 데 문제가 있습니다: { $sources }

journal.cli.doctor.capture.trouble = { $client } 기기의 { $brand } 앱이 항목을 추가하는 데 문제가 있습니다

journal.cli.doctor.capture.trouble.sources = { $quantity ->
   *[other] { $client } 기기의 { $brand } 앱이 항목을 추가하는 데 문제가 있습니다(확인이 필요한 소스: { $sources })
}

journal.cli.doctor.client.binding.active = 활성 클라이언트 레코드={ $records }; 연결되지 않음=0; { $certificate_term } 바인딩이 기준입니다

journal.cli.doctor.client.delivery.stall.activity.unavailable = 기기 활동을 확인할 수 없음

journal.cli.doctor.client.delivery.stall.inspect = 거부된 업로드를 살펴보려면 { $health_path } 페이지를 여세요

journal.cli.doctor.client.delivery.stall.list.unavailable = 기기 목록을 사용할 수 없음

journal.cli.doctor.client.delivery.stall.no.senders = { $brand } 앱이 아직 내 저널에 아무것도 추가하지 않았습니다

journal.cli.doctor.client.delivery.stall.quiet = 저장된 업로드 거부 없음. 마지막 전달 시각은 기기에서 확인하세요

journal.cli.doctor.client.ingest.health.healthy = 수신에 실패한 기기 없음

journal.cli.doctor.client.ingest.health.rejection = { $device } 기기 수신 실패: { $reason }, { $since }부터 { $attempts }회

journal.cli.doctor.client.ingest.health.repair = 기기를 업데이트하거나 다시 시작한 다음, 올바른 업로드로 거부 상태가 사라지는지 확인하세요

journal.cli.doctor.client.transport.refusal.healthy = 지난 7일 동안 요청이 거부된 기기가 없습니다

journal.cli.doctor.client.transport.refusal.repair = 연결이 끊긴 것이 아니라 연결이 혼잡한 상태입니다. 계속 발생하면 신고하세요

journal.cli.doctor.clients.ledger.unavailable = 승인된 클라이언트 기록부를 사용할 수 없음: { $reason }

journal.cli.doctor.config.dir.readable.config.unwritable = 서비스 구성 디렉터리에 쓸 수 없습니다: { $path }

journal.cli.doctor.config.dir.readable.config.will.create = 홈 디렉터리에 쓸 수 있습니다. 설치할 때 { $path } 경로를 만듭니다

journal.cli.doctor.config.dir.readable.config.writable = 홈 디렉터리와 서비스 구성 디렉터리에 쓸 수 있습니다({ $path })

journal.cli.doctor.config.dir.readable.home.missing = 홈 디렉터리가 존재하지 않습니다: { $path }

journal.cli.doctor.config.dir.readable.home.unusable = 홈 디렉터리를 읽고 쓸 수 없습니다: { $path }

journal.cli.doctor.config.dir.readable.owner.unavailable = 홈 디렉터리를 찾지 못했습니다: { $error }

journal.cli.doctor.config.dir.readable.owner.windows = Windows 홈 디렉터리는 Windows에서만 읽을 수 있습니다

journal.cli.doctor.config.restore = { $config_file } 파일을 복구하거나 백업에서 복원하세요

journal.cli.doctor.context.failed = 진단 실행 환경을 확인하지 못했습니다: { $error }

journal.cli.doctor.default.stt.ready.backend = 구성된 백엔드는 { $backend } 백엔드입니다. parakeet 준비 상태는 해당하지 않습니다

journal.cli.doctor.default.stt.ready.download = { $coreml } parakeet 모델이 다운로드되지 않았습니다. 다음 명령으로 가져오세요: { $models_command }

journal.cli.doctor.default.stt.ready.other.model.ready = parakeet 모델이 { $path } 경로에 준비되어 있습니다

journal.cli.doctor.default.stt.ready.unsupported = 이 플랫폼에서는 parakeet 모델을 지원하지 않습니다

journal.cli.doctor.delivery.rejected = 저널이 { $client } 기기의 업로드를 거부했습니다

journal.cli.doctor.delivery.rejected.sources = { $quantity ->
   *[other] 저널이 { $client } 기기의 업로드를 거부했습니다(확인이 필요한 소스: { $sources })
}

journal.cli.doctor.device.day.listing.chronicle.error = 기기 스트림을 사용할 수 없음: chronicle 디렉터리를 읽을 수 없음: { $error }

journal.cli.doctor.device.day.listing.continuity.error = 기기 스트림을 사용할 수 없음: 스트림 연속성 정보를 읽을 수 없음: { $error }

journal.cli.doctor.device.day.listing.continuity.malformed = 기기 스트림을 사용할 수 없음: 스트림 연속성 정보를 읽을 수 없음: 연속성 레코드의 형식이 잘못되었거나 지원되지 않음

journal.cli.doctor.device.day.listing.fault = 날짜 { $day } 스트림 { $stream } 기기 { $device }: { $reason }

journal.cli.doctor.device.day.listing.readable = 저널이 연결된 모든 기기의 지난 { $days }일을 읽을 수 있습니다

journal.cli.doctor.device.day.listing.record.line = 기기 스트림을 사용할 수 없음: 스트림 레지스트리를 읽을 수 없음: 형식이 잘못된 스트림 레코드 { $record }: { $path } 파일의 { $line }번째 줄 데이터가 잘못되었습니다

journal.cli.doctor.device.day.listing.record.malformed = 기기 스트림을 사용할 수 없음: 스트림 레지스트리를 읽을 수 없음: 형식이 잘못된 스트림 레코드 { $record }: { $path } 파일의 데이터가 잘못되었습니다

journal.cli.doctor.device.day.listing.registry.error = 기기 스트림을 사용할 수 없음: 스트림 레지스트리를 읽을 수 없음: { $error }

journal.cli.doctor.device.day.listing.repair = 그 날짜를 동기화하는 기기는 저널이 그 날짜를 읽을 수 없다는 응답을 받습니다. 2026-09 수정 이전의 { $brand } 앱은 이를 오프라인으로 표시합니다. 이름이 표시된 스트림 디렉터리의 구간과 각 구간의 { $events_file } 파일을 살펴보세요

journal.cli.doctor.device.day.listing.streams.unbound = 연결된 기기 스트림 없음

journal.cli.doctor.device.refusal.count = { $quantity ->
   *[other] { $device } 기기의 요청이 거부되었습니다: { $reason }, { $attempts }회, 마지막 { $last_seen }
}

journal.cli.doctor.devices.absent = 등록된 기기 없음

journal.cli.doctor.devices.more = { $devices }{ $separator }외 { $extra }대

journal.cli.doctor.devices.unavailable = 기기 레코드를 사용할 수 없음: { $error }

journal.cli.doctor.disk.space.layout.unsupported = 확인된 설치 루트가 디렉터리 설치의 구조가 아닙니다

journal.cli.doctor.disk.space.package.install = 패키지 설치는 업데이트할 때 제자리에서 교체되므로 두 번째 사본이 필요하지 않습니다

journal.cli.doctor.disk.space.root.unresolved = 설치 bin 디렉터리에서 설치 루트를 확인하지 못했습니다: { $path }

journal.cli.doctor.disk.space.size.overflow = { $path } 경로의 설치 디렉터리 크기 계산에서 넘침이 발생했습니다

journal.cli.doctor.disk.space.size.unreadable = { $path } 경로의 설치 디렉터리 크기를 측정하지 못했습니다: { $error }

journal.cli.doctor.disk.space.space.available = { $path } 경로가 있는 파일 시스템의 남은 공간: { $free_gib } { $gib } (이 설치의 두 번째 사본과 여유 공간에 { $required_gib } { $gib } 필요)

journal.cli.doctor.disk.space.space.inspect = { $path } 경로의 남은 공간을 확인하지 못했습니다: { $error }

journal.cli.doctor.disk.space.space.low = { $path } 경로가 있는 파일 시스템의 남은 공간이 { $free_gib } { $gib }뿐입니다. 이 설치의 두 번째 사본과 여유 공간에는 { $required_gib } { $gib } 필요합니다

journal.cli.doctor.disk.space.space.unreadable = { $path } 경로의 남은 공간을 읽을 수 없습니다

journal.cli.doctor.durability.action.recovered = 조치가 필요하지 않습니다. 복구된 레코드는 원본 옆에 그대로 있으며 여기에 표시됩니다

journal.cli.doctor.durability.action.refused = 이 문제가 해결될 때까지 저널이 시작되지 않습니다. 컴퓨터를 다시 시작하면 해결되는지, 도움이 필요한지는 위의 각 줄에 나와 있습니다


journal.cli.doctor.durability.action.restored.v2 = 복원 과정에서 녹음·녹화 파일과 짝을 맞추지 못한 파일을 되돌려 놓거나 제거하려면 도움을 받으세요: { $support_link }


journal.cli.doctor.durability.action.unreadable = '확인하지 못함' 아래의 경로를 확인하세요. 복구된 레코드가 있으면 원본 옆에 그대로 있으며 여기에 표시됩니다

journal.cli.doctor.durability.admission.helper = { $finding ->
    [exited] 세대 { $generation } 진입 심사 { $admission }: 보조 프로그램 { $identity }, 종료됨
    [escalated] 세대 { $generation } 진입 심사 { $admission }: 보조 프로그램 { $identity }, 정리됨 (escalated: true)
    [retired] 세대 { $generation } 진입 심사 { $admission }: 보조 프로그램 { $identity }, 정리됨
    [unacknowledged] 세대 { $generation } 진입 심사 { $admission }: 보조 프로그램 { $identity }, 확인 응답 없음
    [spawn] 세대 { $generation } 진입 심사 { $admission }: 보조 프로그램 { $identity }, 실행 실패
    [unidentified] 세대 { $generation } 진입 심사 { $admission }: 보조 프로그램 { $identity }, 식별 정보를 확인하지 못함
    [rejected] 세대 { $generation } 진입 심사 { $admission }: 보조 프로그램 { $identity }, 거부 후 정리됨
   *[reused] 세대 { $generation } 진입 심사 { $admission }: 보조 프로그램 { $identity }, 다른 사용자가 PID를 다시 사용함
}

journal.cli.doctor.durability.admission.service = { $finding ->
    [exited] 세대 { $generation } 진입 심사 { $admission }: 서비스 { $identity }, 종료됨
    [escalated] 세대 { $generation } 진입 심사 { $admission }: 서비스 { $identity }, 정리됨 (escalated: true)
    [retired] 세대 { $generation } 진입 심사 { $admission }: 서비스 { $identity }, 정리됨
    [unacknowledged] 세대 { $generation } 진입 심사 { $admission }: 서비스 { $identity }, 확인 응답 없음
    [spawn] 세대 { $generation } 진입 심사 { $admission }: 서비스 { $identity }, 실행 실패
    [unidentified] 세대 { $generation } 진입 심사 { $admission }: 서비스 { $identity }, 식별 정보를 확인하지 못함
    [rejected] 세대 { $generation } 진입 심사 { $admission }: 서비스 { $identity }, 거부 후 정리됨
   *[reused] 세대 { $generation } 진입 심사 { $admission }: 서비스 { $identity }, 다른 사용자가 PID를 다시 사용함
}

journal.cli.doctor.durability.clean = 보고할 복구 기록이 없습니다

journal.cli.doctor.durability.clean.outstanding = { $quantity ->
   *[other] 보고할 복구 기록이 없습니다. 가장 최근 실행(세대 { $generation })에 아직 끝나지 않은 시작이 { $launches }건 있습니다
}

journal.cli.doctor.durability.closed = { $quantity ->
   *[other] 세대 { $generation } 실행은 세대 { $successor } 실행이 시작되면서 종료 처리되었습니다({ $time }). 진입 심사 { $total }건(이미 종료됨 { $exited }건, 저널이 중지함 { $retired }건, 통과하지 못함 { $never }건)
}

journal.cli.doctor.durability.closed.restarted = { $quantity ->
   *[other] 세대 { $generation } 실행은 세대 { $successor } 실행이 시작되면서 종료 처리되었습니다({ $time }). 진입 심사 { $total }건(이미 종료됨 { $exited }건, 저널이 중지함 { $retired }건, 통과하지 못함 { $never }건). 그 사이에 컴퓨터가 다시 시작되었습니다
}

journal.cli.doctor.durability.heading.aside = 따로 둔 내부 파일({ $count }개):

journal.cli.doctor.durability.heading.closed = 이후의 시작에서 종료 처리된 실행({ $count }회):

journal.cli.doctor.durability.heading.refused = 거부된 시작({ $count }회):

journal.cli.doctor.durability.heading.restored = 복원 과정에서 녹음·녹화 파일과 짝을 맞추지 못한 파일({ $count }개):

journal.cli.doctor.durability.heading.unreadable = 확인하지 못함({ $count }개):

journal.cli.doctor.durability.heading.unresolved = 정상적으로 중지되지 않은 실행({ $count }회):

journal.cli.doctor.durability.more = ... 외 { $count }개

journal.cli.doctor.durability.outstanding = { $quantity ->
   *[other] 가장 최근 실행(세대 { $generation })에 아직 끝나지 않은 시작이 { $launches }건 있습니다
}

journal.cli.doctor.durability.refusal.restart = 세대 { $generation }: 정리 과정에서 시작된 프로세스의 기록이 사라져 저널이 시작되지 않습니다. 컴퓨터를 다시 시작하면 해결됩니다

journal.cli.doctor.durability.refusal.support = 세대 { $generation }: 정리 과정에서 시작된 프로세스의 기록이 사라져 저널이 시작되지 않습니다. 저절로 해결되지 않으며 지원팀의 도움이 필요합니다

journal.cli.doctor.durability.unresolved = 세대 { $generation }: { $reason }

journal.cli.doctor.executable.directory = 실행 파일 디렉터리를 확인하지 못했습니다: { $path }

journal.cli.doctor.execution.error = 검사 실행 실패: { $kind }

journal.cli.doctor.execution.error.detail = 검사 실행 실패: { $kind }: { $error }

journal.cli.doctor.facet.fix = { $unrouted_quantity ->
   *[other] 해당 구간은 활동 목록에 없습니다. `{ $doctor_command }` 명령으로 패싯 선언을, `{ $logs_command }` 명령으로 최근 sense 실행을 확인하세요
}

journal.cli.doctor.facet.no.active = 가장 최근 날짜에 활동이 있는 구간이 없습니다

journal.cli.doctor.facet.routed = { $active_quantity ->
   *[other] { $since }부터 활동이 있는 구간 { $active }개 중 { $routed }개가 패싯에 정리됨
}

journal.cli.doctor.facet.unrouted = { $active_quantity ->
   *[other] { $since }부터 활동이 있는 구간 { $active }개 중 { $unrouted_quantity ->
       *[other] { $unrouted }개가
    } 어느 패싯에도 정리되지 않음
}

journal.cli.doctor.help = usage: { $syntax }{ $line_break }{ $line_break }{ $brand } 진단을 실행합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent }{ $help_option }{ $help_gap }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent }{ $verbose_option }{ $verbose_gap }모든 검사 결과 출력{ $line_break }{ $indent }{ $json_option }{ $json_gap }텍스트 대신 JSON 출력{ $line_break }{ $indent }{ $jsonl_option }{ $jsonl_gap }텍스트 대신 한 줄에 JSON 하나씩 이벤트 출력{ $line_break }{ $indent }{ $port_option }{ $port_gap }점검할 포트(기본값: { $port }){ $line_break }{ $indent }{ $readiness_option }{ $readiness_gap }초기 설정 준비 상태 검사 모음 실행{ $line_break }{ $line_break }'{ $command }' 명령을 사용할 수 없으면 이 체크아웃에서 네이티브 진단을 빌드하세요:{ $line_break }{ $build_command }

journal.cli.doctor.holds.partition = 보류된 파티션 { $partition }

journal.cli.doctor.holds.partition.stopped = 저널이 중지될 때 파티션 { $partition } 작업이 실행 중이었습니다. 저널은 다음에 시작할 때 해당 프로세스가 사라질 때까지 이 파티션을 보류합니다

journal.cli.doctor.holds.record.empty = 레코드 파일이 비어 있습니다

journal.cli.doctor.holds.record.filename = 범위 디렉터리에 잘못된 파티션 파일 이름이 있습니다. 저널은 여전히 이 파일을 작업 레코드로 읽습니다

journal.cli.doctor.holds.record.invalid = 레코드를 구문 분석할 수 없습니다: { $error }

journal.cli.doctor.holds.record.stray = 범위 디렉터리에 레코드가 아닌 항목이 있습니다

journal.cli.doctor.holds.record.unreadable = 레코드를 읽을 수 없습니다: { $error }

journal.cli.doctor.holds.remove = { $path } 경로를 제거하세요. 안에 아무것도 없습니다

journal.cli.doctor.holds.scope.unknown = 알 수 없는 범위 디렉터리 형식입니다. 저널은 여전히 여기에 저장된 모든 작업을 보류합니다

journal.cli.doctor.holds.scope.unreadable = 범위 디렉터리의 목록을 표시할 수 없습니다: { $error }

journal.cli.doctor.holds.stray = 작업 대기열의 처리 중 경로에 디렉터리가 아닌 항목이 섞여 있습니다

journal.cli.doctor.holds.unreadable = 처리 중 보류 디렉터리의 목록을 표시할 수 없습니다: { $error }

journal.cli.doctor.index.fix.checking = 검색이 이 문제를 직접 확인하고 있으며, 손상이 확인되면 다시 만듭니다. 자세한 내용을 보려면 { $command } 명령을 실행하세요

journal.cli.doctor.index.fix.deletions = 검색이 이 제거를 계속 다시 시도합니다. 자세한 내용을 보려면 { $command } 명령을 실행하세요

journal.cli.doctor.index.fix.errors = { $command } 명령을 실행하고 오류를 확인하세요

journal.cli.doctor.index.fix.failed.files = 검색이 매일 하는 확인 때 이 업데이트를 다시 시도합니다. 자세한 내용을 보려면 { $command } 명령을 실행하세요

journal.cli.doctor.index.fix.failed.work = 검색이 이 작업을 매시간 다시 시도합니다. 자세한 내용을 보려면 { $command } 명령을 실행하세요

journal.cli.doctor.index.fix.full = { $command } 명령을 실행하세요

journal.cli.doctor.index.fix.rebuild = 손상이 확인되면 검색이 내 저널에서 색인을 다시 만듭니다. 문제가 계속되면 { $command } 명령을 실행하세요

journal.cli.doctor.index.fix.reset = { $command } 명령을 실행하세요

journal.cli.doctor.index.fix.upgrade = { $brand } 버전을 최신으로 업데이트하세요

journal.cli.doctor.index.fix.warnings = { $command } 명령을 실행하고 경고를 확인하세요

journal.cli.doctor.journal.absent = 로컬 저널 없음

journal.cli.doctor.journal.caught.up.backlog.unavailable = 완전히 확인하지 못했습니다. 밀린 작업 읽기 실패: { $error }

journal.cli.doctor.journal.caught.up.chronicle.entry.unavailable = 완전히 확인하지 못했습니다. chronicle 항목을 읽지 못했습니다: { $error }

journal.cli.doctor.journal.caught.up.chronicle.unavailable = 완전히 확인하지 못했습니다. chronicle 디렉터리를 읽지 못했습니다: { $error }

journal.cli.doctor.journal.caught.up.configs.unavailable = 완전히 확인하지 못했습니다. 일일 구성을 읽지 못했습니다: { $error }

journal.cli.doctor.journal.caught.up.coverage.unavailable = { $day } 날짜의 일일 작업 범위를 확인하지 못했습니다: { $error }

journal.cli.doctor.journal.caught.up.definitions.unavailable = 완전히 확인하지 못했습니다. 일일 처리 정의를 찾지 못했습니다: { $error }

journal.cli.doctor.journal.caught.up.facets.day.unavailable = 완전히 확인하지 못했습니다. { $day } 날짜의 활성 패싯을 확인하지 못했습니다: { $error }

journal.cli.doctor.journal.caught.up.facets.unavailable = 완전히 확인하지 못했습니다. 패싯을 읽지 못했습니다: { $error }

journal.cli.doctor.journal.caught.up.inspect = 대기 중인 작업과 지출 확인 요청이 있는지 보려면 상태를 여세요. 지난 날짜를 다시 처리하면 오늘 다음으로 우선 처리됩니다

journal.cli.doctor.journal.caught.up.inventory.fix = 대기 중인 작업과 다음 단계를 보려면 상태를 여세요

journal.cli.doctor.journal.caught.up.inventory.unavailable = 저널 전체 점검을 사용할 수 없음: { $error }

journal.cli.doctor.journal.caught.up.inventory.waiting = 저널 전체 점검 결과가 아직 보고되지 않았습니다

journal.cli.doctor.journal.caught.up.outside.backlog = 최근 밀린 작업 범위 밖의 일일 작업, 날짜: { $day }

journal.cli.doctor.journal.caught.up.repair = { $doctor_command } 명령을 다시 실행하세요. 문제가 계속되면 내 저널의 로그를 확인하세요

journal.cli.doctor.journal.caught.up.unit.identity = { $day } 날짜의 { $file_name } 일일 작업 파일을 읽지 못했습니다: 레코드 식별 정보가 경로와 일치하지 않음

journal.cli.doctor.journal.caught.up.unit.invalid = 완전히 확인하지 못했습니다. { $day } 날짜의 일일 작업 파일 { $file_name } 형식이 잘못되었습니다: { $source }

journal.cli.doctor.journal.caught.up.unit.unreadable = 완전히 확인하지 못했습니다. { $day } 날짜의 { $file_name } 일일 작업 파일을 읽을 수 없습니다: { $source }

journal.cli.doctor.journal.caught.up.unit.version = { $day } 날짜의 { $file_name } 일일 작업 파일을 읽지 못했습니다: 지원하지 않는 레코드 버전 { $version }

journal.cli.doctor.journal.caught.up.units.entry.unavailable = 완전히 확인하지 못했습니다. { $day } 날짜의 일일 작업 항목을 읽지 못했습니다: { $error }

journal.cli.doctor.journal.caught.up.units.unavailable = 완전히 확인하지 못했습니다. { $day } 날짜의 일일 작업 디렉터리를 읽지 못했습니다: { $error }

journal.cli.doctor.journal.dir.writable.move = { $path } 경로를 옮기거나 제거한 다음 다시 실행하세요

journal.cli.doctor.journal.disk.space.available = 내 저널이 있는 드라이브의 남은 공간: { $free } ({ $path }, { $floor } 미만이면 경고)

journal.cli.doctor.journal.disk.space.low = 내 저널이 있는 드라이브의 남은 공간이 { $free }뿐입니다({ $path }, { $used }% 사용 중, { $floor } 미만이면 경고)

journal.cli.doctor.journal.disk.space.low.fix = 내 저널이 있는 드라이브의 공간을 확보하세요

journal.cli.doctor.journal.disk.space.unknown = 내 저널이 있는 드라이브의 남은 공간을 확인하지 못했습니다({ $path })

journal.cli.doctor.journal.disk.space.unknown.error = 내 저널이 있는 드라이브의 남은 공간을 확인하지 못했습니다({ $path }): { $error }

journal.cli.doctor.journal.disk.space.unknown.fix = { $path } 경로에 접근할 수 있는지 확인하고, 그 드라이브에서 남은 공간을 직접 확인하세요

journal.cli.doctor.journal.dir.writable.not.directory = 저널 경로가 있지만 디렉터리가 아닙니다: { $path }

journal.cli.doctor.journal.dir.writable.parent.unwritable = 저널 디렉터리가 없습니다. 존재하는 가장 가까운 상위 디렉터리에 쓸 수 없습니다: { $path }

journal.cli.doctor.journal.dir.writable.parent.writable = 저널 디렉터리가 없습니다. 상위 디렉터리 { $path } 경로에 쓸 수 있습니다

journal.cli.doctor.journal.dir.writable.unwritable = 저널 디렉터리에 쓸 수 없음: { $path }

journal.cli.doctor.journal.dir.writable.writable = 저널 디렉터리에 쓸 수 있음: { $path }

journal.cli.doctor.journal.sources.readable.healthy = 마지막 스캔에서 읽을 수 없는 날짜가 발견되지 않았습니다

journal.cli.doctor.journal.sources.readable.inspect.folders = 위에 이름이 표시된 날짜 폴더를 확인하세요. 달력 날짜가 아닌 이름은 저널이 처리할 수 있는 날짜가 아닙니다

journal.cli.doctor.journal.sources.readable.repair.files = 위에 이름이 표시된 파일을 복구한 다음, 표시된 날짜 중 이미 끝난 날짜마다 { $reprocess_command } 명령을 실행하세요

journal.cli.doctor.journal.sources.readable.reprocess = 표시된 날짜 중 이미 끝난 날짜마다 { $reprocess_command } 명령을 실행하세요

journal.cli.doctor.journal.sources.readable.stats.invalid = 확인하지 못했습니다. 통계를 읽을 수 없습니다

journal.cli.doctor.journal.sources.readable.stats.missing = 확인하지 못했습니다. 읽을 통계가 없습니다

journal.cli.doctor.journal.sources.readable.stats.predates = 확인하지 못했습니다. 통계가 이 버전 이전의 것입니다

journal.cli.doctor.launchd.stale.plist.absent = launchd plist 없음

journal.cli.doctor.launchd.stale.plist.arguments.missing = plist에 { $plist_argument } 값이 없습니다

journal.cli.doctor.launchd.stale.plist.invalid = plist를 구문 분석하지 못했습니다: { $plist_error }: { $error }

journal.cli.doctor.launchd.stale.plist.repair.managed = { $uninstall_command } 명령을 실행해 이 오래된 plist를 제거한 다음 저널 앱을 여세요

journal.cli.doctor.launchd.stale.plist.repair.manual = { $path } 파일을 살펴보고, 무엇이 만들었는지 확실하지 않으면 그대로 두세요. { $uninstall_command } 명령은 예상 형식과 일치하는 일반 XML plist만 제거합니다

journal.cli.doctor.launchd.stale.plist.target.exists = launchd plist 대상이 존재합니다({ $path })

journal.cli.doctor.launchd.stale.plist.target.missing = plist가 없는 실행 파일을 가리킵니다: { $path }

journal.cli.doctor.local.bin.solstone.reachable.file.invalid = { $path } 경로가 파일이 아닙니다

journal.cli.doctor.local.bin.solstone.reachable.file.missing = { $path } 파일이 없습니다

journal.cli.doctor.local.bin.solstone.reachable.path.absent = { $path_variable } 환경 변수의 경로에 { $brand } 명령이 없습니다

journal.cli.doctor.local.bin.solstone.reachable.path.mismatch = { $path_variable } 환경 변수의 { $brand } 명령이 { $resolved } 경로로 확인되었습니다. 예상 경로: { $expected }

journal.cli.doctor.local.bin.solstone.reachable.path.ready = { $path_variable } 환경 변수의 경로에 { $wrapper_path } 파일이 있습니다: { $path }

journal.cli.doctor.local.bin.solstone.reachable.path.repair = { $path_variable } 환경 변수에서 { $bin_dir } 경로를 더 앞에 두거나, { $setup_command } 명령을 실행해 관리되는 래퍼가 다시 올바른 위치를 가리키게 하세요

journal.cli.doctor.local.bin.solstone.reachable.symlink.ready = { $wrapper_path } 심볼릭 링크가 { $path_variable } 환경 변수의 { $brand } 명령을 가리킵니다: { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.path.priority = { $path_variable } 환경 변수에서 { $install_dir } 경로를 { $other_dir } 경로보다 앞에 두세요

journal.cli.doctor.local.bin.solstone.reachable.windows.ready = { $path_variable } 환경 변수의 경로에 { $brand } 명령이 있습니다: { $path }

journal.cli.doctor.local.bin.solstone.reachable.windows.repair = { $executable } 파일을 복원하려면 저널을 다시 설치하세요

journal.cli.doctor.local.bin.solstone.reachable.windows.terminal = 새 터미널 창을 열고 다시 시도하세요. { $brand } 명령을 여전히 찾을 수 없으면 저널을 다시 설치하세요

journal.cli.doctor.local.bin.solstone.reachable.wrapper.install = { $setup_command } 명령을 실행해 관리되는 { $brand } 래퍼를 설치하세요

journal.cli.doctor.orphan.pdf.found = { $quantity ->
   *[other] 읽을 수 있는 문서 텍스트가 없는 PDF 원본 { $count }개: { $paths }
}

journal.cli.doctor.orphan.segment.pdf.chronicle.unavailable = chronicle 디렉터리를 사용할 수 없음

journal.cli.doctor.orphan.segment.pdf.clear = 모든 PDF 원본에 읽을 수 있는 문서 텍스트가 있습니다

journal.cli.doctor.orphan.segment.pdf.repair = PDF 원본 옆에 읽을 수 있는 { $transcript_file } 파일을 추가한 다음 { $doctor_command } 명령을 다시 실행하세요

journal.cli.doctor.package.executable.parent = 실행 파일에 상위 디렉터리가 없습니다

journal.cli.doctor.package.layout = 실행 파일 디렉터리 { $directory }에서 패키지에 포함된 처리 모듈 루트를 찾지 못했습니다{ $newline }확인한 상위 디렉터리 { $ancestor }{ $newline }site-packages 후보: { $site }{ $newline }체크아웃 후보({ $pyproject } + { $git_dir }): { $checkout }{ $newline }레이아웃 공유 기준점 { $bundle }, { $layout }, { $template }: { $install }{ $newline }Apple 번들 { $journal_payload } 후보: { $embedded }

journal.cli.doctor.package.missing = 설치 루트 { $root }에 { $path } 디렉터리가 없습니다

journal.cli.doctor.package.none = 없음

journal.cli.doctor.package.target = { $newline }Cargo 대상 디렉터리 { $target } 경로가 체크아웃 밖에 있습니다. 여기서 빌드한 바이너리는 페이로드를 찾을 수 없으므로 { $target_env } 경로를 체크아웃 안에 두세요

journal.cli.doctor.package.unavailable = 실행 파일 디렉터리 { $directory }에서 패키지에 포함된 처리 모듈 루트를 찾지 못했습니다

journal.cli.doctor.parakeet.coreml.configured = parakeet 확인 실패: 설치된 캐시 경로와 구성된 경로가 일치하지 않습니다(설치됨: { $installed }, 구성됨: { $configured })

journal.cli.doctor.parakeet.coreml.digest = parakeet 확인 실패: { $file } 파일의 자산 다이제스트 불일치: 예상 { $expected }, 실제 { $found }

journal.cli.doctor.parakeet.coreml.failed = parakeet 확인 실패: { $error }

journal.cli.doctor.parakeet.coreml.missing = parakeet 확인 실패: 자산 없음: { $file }

journal.cli.doctor.parakeet.coreml.missing.error = parakeet 확인 실패: 자산 없음: { $file }: { $error }

journal.cli.doctor.parakeet.coreml.sentinel = parakeet 확인 실패: { $path } 경로의 센티널이 준비되지 않았습니다

journal.cli.doctor.parakeet.coreml.size = parakeet 확인 실패: { $file } 파일의 자산 크기 불일치: 예상 { $expected }, 실제 { $found }

journal.cli.doctor.parakeet.coreml.unreadable = parakeet 확인 실패: { $file } 파일을 읽지 못했습니다: { $error }

journal.cli.doctor.parakeet.cpp.executable = { $parakeet_cpp } 확인 실패: { $path } 경로의 { $name } 파일을 실행할 수 없습니다

journal.cli.doctor.parakeet.cpp.missing = { $parakeet_cpp } 확인 실패: { $path } 경로에 { $name } 파일이 없습니다

journal.cli.doctor.parakeet.cpp.model = { $parakeet_cpp } 확인 실패: { $path } 경로에 모델이 없습니다

journal.cli.doctor.parakeet.cpp.pin = { $parakeet_cpp } 고정값에 { $key } 항목이 없습니다

journal.cli.doctor.parakeet.cpp.platform = { $os }/{ $arch } 환경에서는 { $parakeet_cpp } 백엔드를 지원하지 않습니다

journal.cli.doctor.parakeet.cpp.stt.ready.backend.not.selected = 구성된 백엔드는 { $backend_name } 백엔드가 아닙니다. 이 검사는 해당하지 않습니다

journal.cli.doctor.parakeet.cpp.stt.ready.binary.unavailable = { $backend_name } 바이너리를 시작할 수 없습니다

journal.cli.doctor.parakeet.cpp.stt.ready.install = { $backend_name } 백엔드가 준비되지 않았습니다. { $provider_command } 명령으로 음성 인식 모델을 다운로드하거나, 함께 제공되는 보조 프로그램이 없으면 저널을 다시 설치하세요

journal.cli.doctor.parakeet.cpp.stt.ready.online = { $backend_name } 준비됨(보조 프로그램과 모델이 서명된 패키지와 일치하고, 보조 프로그램에 연결할 수 있음)

journal.cli.doctor.parakeet.cpp.stt.ready.ready = { $backend_name } 준비됨(함께 제공되는 보조 프로그램이 있고, 모델이 설치되어 있으며, 보조 프로그램에 연결할 수 있음)

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.install = { $runtime_file } 파일을 제공하는 시스템 { $openmp } 런타임을 설치한 다음 { $doctor_command } 명령을 다시 실행하세요

journal.cli.doctor.parakeet.cpp.stt.ready.runtime.unavailable = { $backend_name } 백엔드를 시작할 수 없습니다: { $openmp } 런타임을 사용할 수 없음({ $runtime_file })

journal.cli.doctor.parakeet.cpp.stt.ready.unsupported = { $backend_name } 백엔드는 linux와 windows에서만 지원됩니다

journal.cli.doctor.parakeet.helper.missing = { $parakeet } 보조 프로그램에 연결할 수 없음: 내 저널은 실행 중이지만 보조 프로그램은 실행 중이 아닙니다

journal.cli.doctor.parakeet.helper.offline = { $parakeet } 보조 프로그램에 연결할 수 없음: 내 저널이 실행 중이 아닙니다

journal.cli.doctor.parakeet.helper.phase = { $parakeet } 보조 프로그램에 연결할 수 없음: 내 저널이 보고한 보조 프로그램 상태: { $phase }

journal.cli.doctor.parakeet.helper.phase.checking = { $parakeet } 보조 프로그램에 연결할 수 없음: 내 저널이 보고한 보조 프로그램 상태: 확인 중

journal.cli.doctor.parakeet.helper.start = { $parakeet } 보조 프로그램에 연결할 수 없습니다. 내 저널을 시작하세요: { $start_command }

journal.cli.doctor.parakeet.helper.status.unreachable = { $cause ->
    [absent] { $parakeet } 보조 프로그램에 연결할 수 없음: 연결을 기다리는 프로세스가 없음
    [unknown] { $parakeet } 보조 프로그램에 연결할 수 없음: 연결을 기다리는 프로세스가 있는지 알 수 없음
    [runtime] { $parakeet } 보조 프로그램에 연결할 수 없음: 응답이 없음
    [timeout] { $parakeet } 보조 프로그램에 연결할 수 없음: 응답이 너무 오래 걸림
   *[transport] { $parakeet } 보조 프로그램에 연결할 수 없음: 연결이 끊어짐
}

journal.cli.doctor.parakeet.helper.unreachable = { $parakeet } 보조 프로그램에 연결할 수 없음: { $error }

journal.cli.doctor.parakeet.reinstall = 저널을 다시 설치하세요

journal.cli.doctor.path.repair = { $path } 경로의 소유권/권한을 바로잡으세요

journal.cli.doctor.platform.unsupported = { $platform } 플랫폼에서는 지원되지 않습니다

journal.cli.doctor.progress.check = { $seconds }초 { $name } 확인 중

journal.cli.doctor.progress.hash = { $seconds }초 { $member } 검증 중: { $total } { $megabytes } 중 { $hashed }

journal.cli.doctor.search.log.finished = 마지막으로 완료된 검색 확인을 읽지 못했습니다: { $error }

journal.cli.doctor.search.log.unavailable = 검색 색인 상태를 확인할 수 없음: { $error }

journal.cli.doctor.search.log.work = 검색 작업 목록을 읽지 못했습니다: { $error }

journal.cli.doctor.sense.dispatch.capped.reason = 마지막으로 처리기 동기화가 성공한 이후 Sense 작업 전달 오류 99건 이상. 가장 최근 이유: { $reason }

journal.cli.doctor.sense.dispatch.capped.unknown = 마지막으로 처리기 동기화가 성공한 이후 Sense 작업 전달 오류 99건 이상. 가장 최근 이유를 확인할 수 없음

journal.cli.doctor.sense.dispatch.clear = 마지막으로 처리기 동기화가 성공한 이후 Sense 작업 전달 오류 없음

journal.cli.doctor.sense.dispatch.count.invalid = Sense 상태가 불완전합니다: 0 이상의 올바른 작업 전달 오류 수가 없습니다

journal.cli.doctor.sense.dispatch.count.out.of.range = Sense 상태가 불완전합니다: 작업 전달 오류 수가 지원 범위를 벗어났습니다

journal.cli.doctor.sense.dispatch.errors.reason = { $quantity ->
   *[other] 마지막으로 처리기 동기화가 성공한 이후 Sense 작업 전달 오류 { $count }건. 가장 최근 이유: { $reason }
}

journal.cli.doctor.sense.dispatch.errors.unknown = { $quantity ->
   *[other] 마지막으로 처리기 동기화가 성공한 이후 Sense 작업 전달 오류 { $count }건. 가장 최근 이유를 확인할 수 없음
}

journal.cli.doctor.sense.dispatch.unreachable = { $cause ->
    [absent] Sense 작업 전달 상태를 확인하지 못했습니다: 연결을 기다리는 프로세스가 없음
    [unknown] Sense 작업 전달 상태를 확인하지 못했습니다: 연결을 기다리는 프로세스가 있는지 알 수 없음
    [runtime] Sense 작업 전달 상태를 확인하지 못했습니다: 응답이 없음
    [timeout] Sense 작업 전달 상태를 확인하지 못했습니다: 응답이 너무 오래 걸림
   *[transport] Sense 작업 전달 상태를 확인하지 못했습니다: 연결이 끊어짐
}

journal.cli.doctor.service.absent = 로컬 저널 서비스 없음

journal.cli.doctor.service.conflict.warning = 내 저널을 변경하기 전에 macos 슈퍼바이저 충돌 경고를 해결하세요

journal.cli.doctor.service.crash.list = 비정상 종료 반복: { $services }

journal.cli.doctor.service.identity.repair = { $setup_command } 명령을 실행해 서비스를 다시 설치하세요

journal.cli.doctor.service.identity.repair.force = 이 설치에서 { $setup_command } 명령을 실행해 서비스를 새로 고치세요

journal.cli.doctor.service.identity.target.absent = 서비스 유닛의 형식이 잘못되었습니다: { $path } 파일에 실행 대상이 없습니다

journal.cli.doctor.service.identity.target.current = 서비스 대상이 현재 설치와 일치합니다: { $raw } -> { $path }

journal.cli.doctor.service.identity.target.mismatch = 서비스 대상 불일치: { $raw } 대상이 { $resolved } 경로로 확인됨, 예상 { $expected }

journal.cli.doctor.service.identity.windows.current = 서비스 대상이 현재 설치와 일치합니다: { $command }

journal.cli.doctor.service.identity.windows.mismatch = 서비스 대상 불일치: { $mismatch }

journal.cli.doctor.service.registration.unreadable = 저널의 서비스 등록을 읽지 못했습니다: { $reason }

journal.cli.doctor.service.restart.attempts = { $quantity ->
   *[other] { $name } (다시 시작 시도 { $attempts }회)
}

journal.cli.doctor.service.running.logs = { $logs_command } 명령을 실행하세요

journal.cli.doctor.service.running.pid.invalid = 점검용 하위 프로세스의 PID가 프로세스 그룹 ID 범위에 맞지 않습니다

journal.cli.doctor.service.running.registration.no.reader = 서비스 등록을 읽을 프로그램이 없습니다

journal.cli.doctor.service.running.restart = { $restart_command } 명령을 실행하세요. 문제가 계속되면 { $logs_command } 명령을 실행하세요

journal.cli.doctor.service.running.running = 저널 서비스가 실행 중입니다

journal.cli.doctor.service.running.start = { $start_command } 명령을 실행하세요

journal.cli.doctor.service.running.stopped = 서비스가 설치되어 있지만 실행 중이 아닙니다

journal.cli.doctor.service.running.unit.failed = 저널 서비스 유닛이 실패 상태입니다

journal.cli.doctor.service.running.unreachable = { $cause ->
    [absent] 상태를 가져오지 못했습니다. 연결을 기다리는 프로세스가 없습니다
    [unknown] 상태를 가져오지 못했습니다. 연결을 기다리는 프로세스가 있는지 알 수 없습니다
    [runtime] 상태를 가져오지 못했습니다. 응답이 없습니다
    [timeout] 상태를 가져오지 못했습니다. 응답이 너무 오래 걸렸습니다
   *[transport] 상태를 가져오지 못했습니다. 연결이 끊어졌습니다
}

journal.cli.doctor.skill.state.checkout.required = 라우터 스킬 상태는 소스 체크아웃에서만 확인할 수 있습니다

journal.cli.doctor.skill.state.directories.missing = 라우터 스킬 디렉터리를 사용할 수 없습니다

journal.cli.doctor.skill.state.install = { $skills_command } 명령을 실행하세요

journal.cli.doctor.skill.state.link.foreign = { $skill } 스킬이 다른 위치를 가리킵니다: { $path }

journal.cli.doctor.skill.state.link.missing = { $path } 경로에 { $skill } 스킬이 없습니다

journal.cli.doctor.skill.state.link.stale = { $path } 경로에 오래된 라우터 스킬 링크가 있습니다

journal.cli.doctor.skill.state.links.ready = 라우터 스킬 { $brand }, journal 항목이 설치되어 있으며 최신 상태입니다

journal.cli.doctor.source.default = 기본값

journal.cli.doctor.sources.days.more = { $days } 외 { $more }일

journal.cli.doctor.sources.fold.failed = { $quantity ->
   *[other] 처리가 끝나지 않은 날 { $count }일({ $days })
}

journal.cli.doctor.sources.statistics.refresh = { $command } 명령을 실행하세요. 문제가 계속되면 내 저널의 로그를 확인하세요

journal.cli.doctor.sources.statistics.stale = 확인하지 못했습니다. 통계가 { $hours }시간 전의 것입니다

journal.cli.doctor.sources.unreadable = { $quantity ->
   *[other] 스캔하지 못한 날 { $count }일({ $days })
}

journal.cli.doctor.sources.unreadable.cause = { $quantity ->
   *[other] 스캔하지 못한 날 { $count }일({ $days }): { $day }: { $cause }
}

journal.cli.doctor.sources.unreadable.undated = { $quantity ->
   *[other] 스캔하지 못한 날 { $count }일({ $days }): 그날: { $cause }
}

journal.cli.doctor.speakers.installation.app = { $speakers_name } 설치가 불완전합니다({ $detail }). 복구 방법: 저널 앱을 다시 설치하세요.

journal.cli.doctor.speakers.installation.journal = { $speakers_name } 설치가 불완전합니다({ $detail }). 복구 방법: 저널을 다시 설치하세요.

journal.cli.doctor.speakers.ready = { $command } 설치 준비됨

journal.cli.doctor.speakers.reinstall.app = 저널 앱을 다시 설치하세요

journal.cli.doctor.speakers.unavailable = { $command } 설치를 사용할 수 없음

journal.cli.doctor.status.error = 오류

journal.cli.doctor.status.fail = 실패

journal.cli.doctor.status.ok = 정상

journal.cli.doctor.status.skip = 건너뜀

journal.cli.doctor.status.warn = 경고

journal.cli.doctor.storage.inspection.log = 저장 공간의 비공개 상태: { $error }

journal.cli.doctor.storage.privacy.choice = 이 컴퓨터의 다른 계정이 내 저널을 읽을 수 있는 상태일 수 있습니다. 이 드라이브에서는 저널 폴더를 비공개로 만들지 못했습니다. 이 드라이브에 그대로 두거나, 폴더를 비공개로 유지하는 드라이브로 옮길 수 있습니다. 이 드라이브에 그대로 두려면 내 저널의 상태 페이지에서 그렇게 선택하세요.

journal.cli.doctor.summary = { $total_quantity ->
   *[other] 진단: 검사 { $total }건, 실패 { $failed }건, 경고 { $warning_quantity ->
       *[other] { $warnings }건
    }, 건너뜀 { $skipped }건, 오류 { $error_quantity ->
       *[other] { $errors }건
    }
}

journal.cli.doctor.supervisor.conflict.clear = macOS 슈퍼바이저 충돌 없음(네이티브 검사: 다른 실행 프로그램만 스캔, 경쟁하는 KeepAlive 실행 프로그램 없음)

journal.cli.doctor.supervisor.conflict.repair = { $quantity ->
   *[other] { $app_path } 경로를 대상으로 하는 다른 실행 프로그램을 제거하세요: { $commands }. 그런 다음 { $doctor_command } 명령을 다시 실행하세요
}

journal.cli.doctor.supervisor.conflict.report = { $quantity ->
   *[other] macOS 슈퍼바이저 충돌: 다른 { $keep_alive } 실행 프로그램 { $count }개가 { $app_path } 경로를 대상으로 합니다
}

journal.cli.doctor.supervisor.conflict.resolve = { $quantity ->
   *[other] 먼저 macOS 슈퍼바이저 충돌을 해결하세요. { $app_path } 경로를 대상으로 하는 다른 실행 프로그램을 제거하세요: { $commands }. 그런 다음 { $doctor_command } 명령을 다시 실행하세요
}

journal.cli.doctor.supervisor.conflict.unsupported = windows에서는 지원되지 않습니다

journal.cli.doctor.sync.directory.required = 플랫 디렉터리 하위 항목이 디렉터리가 아닙니다: { $path }

journal.cli.doctor.sync.entry.changed = 확인하는 동안 항목이 변경되었습니다: { $reason }

journal.cli.doctor.sync.entry.invalid = 잘못된 플랫 디렉터리 항목 { $entry }: { $reason }

journal.cli.doctor.sync.entry.replaced = 검사하는 동안 변경되었거나 사라짐

journal.cli.doctor.sync.entry.unsafe = 설치: 확인 필요{ $newline }내 저널에 안전하게 확인할 수 없는 항목이 있습니다.{ $newline }세부 정보에 이름이 표시된 항목을 내 저널의 `{ $sync_folder }` 폴더 밖으로 옮긴 다음 다시 시도하세요.{ $newline }{ $newline }세부 정보:{ $newline }경로: { $path }{ $newline }유형: { $entry_type }{ $newline }이유: { $reason }

journal.cli.doctor.sync.entry.unsafe.bytes = 설치: 확인 필요{ $newline }내 저널에 안전하게 확인할 수 없는 항목이 있습니다.{ $newline }세부 정보에 이름이 표시된 항목을 내 저널의 `{ $sync_folder }` 폴더 밖으로 옮긴 다음 다시 시도하세요.{ $newline }{ $newline }세부 정보:{ $newline }경로: { $path }{ $newline }유형: { $entry_type }{ $newline }이유: { $reason }{ $newline }이름 바이트: { $bytes }

journal.cli.doctor.sync.entry.vanished = 목록을 만드는 동안 플랫 디렉터리 항목이 사라졌습니다: { $path }

journal.cli.doctor.sync.file.required = 플랫 디렉터리 항목이 일반 파일이 아닙니다: { $path }

journal.cli.doctor.sync.folder.full = 설치: 확인 필요{ $newline }내 저널에 항목이 너무 많아 안전하게 확인할 수 없습니다.{ $newline }내 저널의 `{ $sync_folder }` 폴더에 있는 항목을 검토하세요. 항목이 256개 이하로 남을 때까지, 거기에 속하지 않는다고 확실히 아는 항목만 옮긴 다음 다시 시도하세요.{ $newline }{ $newline }세부 정보:{ $newline }폴더: { $folder }{ $newline }발견된 항목: 256개 초과{ $newline }확인하는 최대 개수: 256

journal.cli.doctor.sync.folder.unsafe = 설치: 확인 필요{ $newline }내 저널의 일부를 안전하게 확인할 수 없습니다.{ $newline }세부 정보에 표시된 경로를 확인하세요. 다시 시도하려면 이 경로가 내 저널 안에 있고 직접 열 수 있는 보통 폴더여야 합니다.{ $newline }{ $newline }세부 정보:{ $newline }경로: { $path }{ $newline }이유: { $reason }

journal.cli.doctor.sync.heartbeat = 설치: 확인 필요{ $newline }다른 실행의 최근 하트비트가 있습니다.{ $newline }잠시 기다린 다음 다시 시도하세요.

journal.cli.doctor.sync.identity.changed = 플랫 디렉터리 식별 정보가 변경되었습니다: { $path }

journal.cli.doctor.sync.io = { $path } 경로에서 { $operation } 작업 실패: { $reason }

journal.cli.doctor.sync.kind.blockdevice = 블록 장치

journal.cli.doctor.sync.kind.characterdevice = 문자 장치

journal.cli.doctor.sync.kind.directory = 디렉터리

journal.cli.doctor.sync.kind.fifo = 명명된 파이프

journal.cli.doctor.sync.kind.other = 기타 파일 시스템 개체

journal.cli.doctor.sync.kind.regularfile = 일반 파일

journal.cli.doctor.sync.kind.socket = Unix 소켓

journal.cli.doctor.sync.kind.symlink = 심볼릭 링크

journal.cli.doctor.sync.local = 이 컴퓨터만 ({ $host })

journal.cli.doctor.sync.path.invalid = 잘못된 플랫 디렉터리 경로 { $path }: { $reason }

journal.cli.doctor.sync.peer.legacy = 이 컴퓨터만 ({ $host }){ $newline }  마지막 다른 쓰기 프로세스: { $writer } (이전 방식의 컴퓨터 { $prefix }...)

journal.cli.doctor.sync.peer.unknown = 이 컴퓨터만 ({ $host }){ $newline }  마지막 다른 쓰기 프로세스: { $writer } (확인되지 않은 하트비트)

journal.cli.doctor.sync.peer.writer = 이 컴퓨터만 ({ $host }){ $newline }  마지막 다른 쓰기 프로세스: { $writer } (쓰기 프로세스 { $prefix }... 실행 { $run })

journal.cli.doctor.sync.reason.disappeared = 확인하는 동안 항목이 사라짐

journal.cli.doctor.sync.reason.nonregular = 일반 파일이 아님({ $kind })

journal.cli.doctor.sync.reason.oversized = 일반 파일의 크기는 { $size }바이트이며 제한은 { $limit }바이트입니다

journal.cli.doctor.sync.reason.read = 확인한 파일을 읽지 못함

journal.cli.doctor.sync.size = 너무 커서 확인할 수 없음: { $path } ({ $kind }) 크기가 { $size }바이트로 제한 { $limit }바이트를 넘습니다

journal.cli.doctor.sync.symlink = 플랫 디렉터리 하위 항목이 심볼릭 링크입니다: { $path }

journal.cli.doctor.sync.unsupported = 설치: 확인 필요{ $newline }이 플랫폼에서는 동기화 다시 스캔 기능을 사용할 수 없습니다.

journal.cli.doctor.sync.unverifiable = 설치: 확인 필요{ $newline }시작 상태를 확인하지 못했습니다.{ $newline }잠시 기다린 다음 다시 시도하세요.

journal.cli.doctor.sync.waiting = 설치: 대기 중{ $newline }다른 실행의 최근 하트비트가 발견되었습니다.{ $newline }{ $brand } 앱이 그 활동이 계속되는지 확인하면서 기다리고 있습니다. 잠시 후 다시 확인합니다.

journal.cli.doctor.task.pace.about.cap = 작업이 오래 실행되고 있습니다. 한도를 넘으면 자동으로 중지됩니다. 문제가 계속되지 않으면 조치할 필요가 없습니다

journal.cli.doctor.task.pace.healthy = 작업이 제때 진행 중

journal.cli.doctor.task.pace.retry.wait = 생각 작업이 여러 번 실패했습니다. 다시 시도하기 전에 내 저널이 몇 분 동안 기다리고 있습니다.

journal.cli.doctor.task.pace.status.unavailable = 슈퍼바이저 상태를 확인할 수 없음

journal.cli.doctor.task.queue.holds.absent = 처리 중이거나 보류된 작업 파티션 레코드가 없습니다

journal.cli.doctor.task.queue.holds.clear = 모든 작업 파티션 레코드에 문제가 없습니다

journal.cli.doctor.tasks.duration = { $task } (한도 { $limit }초 중 { $seconds }초)

journal.cli.doctor.tasks.long = 오래 실행 중: { $tasks }

journal.cli.doctor.transcription.unretryable = { $quantity ->
   *[other] 저널이 스스로 다시 시도하지 않을 녹음 파일 { $count }개({ $handler_key }: { $handler }, { $reason_key }: { $reason_code }): { $identities }
}

journal.cli.doctor.unretryable.transcribe.input.clear = 저널이 스스로 다시 시도하지 않을 녹음 파일 0개(handler: { $handler }, { $reason_key }: { $reason_code })

journal.cli.doctor.unretryable.transcribe.input.days.unreadable = chronicle 날짜를 읽지 못했습니다: { $error }

journal.cli.doctor.unretryable.transcribe.input.directory.unreadable = 구간 디렉터리 { $path } 경로를 읽을 수 없습니다: { $error }

journal.cli.doctor.unretryable.transcribe.input.entry.unreadable = { $path } 경로의 구간 항목을 읽을 수 없습니다: { $error }

journal.cli.doctor.unretryable.transcribe.input.handler.missing = { $path } 파일의 처리 레코드에 handler 필드가 없습니다

journal.cli.doctor.unretryable.transcribe.input.identity.invalid = { $path } 경로의 구간 식별 정보가 잘못되었습니다: { $error }

journal.cli.doctor.unretryable.transcribe.input.open = { $path } 파일을 열 수 없습니다: { $error }

journal.cli.doctor.unretryable.transcribe.input.read = { $path } 파일을 읽을 수 없습니다: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.encoding = { $path } 파일의 첫 번째 행이 올바른 UTF-8 형식이 아닙니다: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.json = { $path } 파일의 첫 번째 행이 올바른 JSON 형식이 아닙니다: { $error }

journal.cli.doctor.unretryable.transcribe.input.row.large = { $path } 파일의 첫 번째 행이 바이트 제한을 초과합니다

journal.cli.doctor.unretryable.transcribe.input.row.unavailable = { $path } 파일의 첫 번째 행을 확인할 수 없거나 바이트 제한을 초과합니다

journal.cli.doctor.unretryable.transcribe.input.scan.failed = 저널이 스스로 다시 시도하지 않을 녹음 파일이 몇 개인지 확인하지 못했습니다({ $reason })

journal.cli.doctor.unretryable.transcribe.input.segments.unreadable = { $day } 날짜의 구간 목록을 만들지 못했습니다: { $error }

journal.cli.doctor.usage.argument = usage: { $syntax }{ $line_break }{ $command }: 오류: 예기치 않은 인수

journal.cli.doctor.usage.formats = usage: { $syntax }{ $line_break }{ $command }: 오류: { $json_flag } 및 { $jsonl_flag } 플래그는 함께 사용할 수 없습니다

journal.cli.doctor.usage.port = usage: { $syntax }{ $line_break }{ $command }: 오류: { $port_flag } 플래그에는 정수가 필요합니다

journal.cli.doctor.vad.contract = { $vad } 보조 프로그램이 실행되었지만 stdin이 닫혔을 때의 사용법 규약을 보고하지 않았습니다(종료 코드 { $exit_code }): { $stderr }

journal.cli.doctor.vad.executable = { $vad } 보조 프로그램을 위한 현재 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.doctor.vad.layout = { $vad } 보조 프로그램을 찾는 위치가 실행 중인 서명된 앱 페이로드 밖에 있습니다

journal.cli.doctor.vad.loader = { $vad } 보조 프로그램이 { $library } 라이브러리를 불러오지 못했습니다

journal.cli.doctor.vad.missing = { $vad } 보조 프로그램 바이너리가 없습니다: { $path }

journal.cli.doctor.vad.parent = 현재 실행 파일에 { $vad } 보조 프로그램을 찾을 상위 디렉터리가 없습니다

journal.cli.doctor.vad.probe.log = { $vad } 보조 프로그램 점검 실패: { $error }

journal.cli.doctor.vad.ready = { $vad } 보조 프로그램을 실행할 수 있음(stdin이 닫혔을 때의 사용법 규약)

journal.cli.doctor.vad.repair.install = 저널을 다시 설치한 다음 { $doctor_command } 명령을 다시 실행하세요

journal.cli.doctor.vad.repair.install.app = 저널 앱을 다시 설치한 다음 { $doctor_command } 명령을 다시 실행하세요

journal.cli.doctor.vad.repair.restart = 저널을 다시 시작한 다음 { $doctor_command } 명령을 다시 실행하세요. 여전히 시간이 초과되면 저널을 다시 설치하세요

journal.cli.doctor.vad.repair.restart.app = 저널 앱을 다시 시작한 다음 { $doctor_command } 명령을 다시 실행하세요. 여전히 시간이 초과되면 저널 앱을 다시 설치하세요

journal.cli.doctor.vad.spawn = { $vad } 보조 프로그램을 실행하지 못했습니다: { $cause }

journal.cli.doctor.vad.timeout = { $vad } 보조 프로그램이 { $timeout } 안에 종료되지 않았습니다

journal.cli.doctor.vad.unresolved = { $vad } 보조 프로그램의 경로를 확인하지 못했습니다: { $cause }

journal.cli.doctor.windows.onnx.helper = { $onnx } 보조 프로그램이 서명된 앱 페이로드에 선언된 파일이 아닙니다

journal.cli.doctor.windows.onnx.member = 서명된 { $onnx } 앱 페이로드가 { $member } 파일을 거부합니다: { $error }

journal.cli.doctor.windows.onnx.platform = { $windows } { $onnx } 패키지 검증에는 { $windows } 런타임이 필요합니다

journal.cli.doctor.windows.onnx.verification = 서명된 { $onnx } 앱 페이로드를 검증하지 못했습니다: { $error }

journal.cli.doctor.windows.parakeet.executable = 실행 중인 저널 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.doctor.windows.parakeet.layout = 실행 중인 저널 실행 파일이 패키지 bin 디렉터리에 없습니다: { $path }

journal.cli.doctor.windows.parakeet.member = 서명된 { $parakeet_name } 앱 페이로드가 { $member } 파일을 거부합니다: { $error }

journal.cli.doctor.windows.parakeet.parent = 실행 중인 저널 실행 파일에 상위 디렉터리가 없습니다: { $path }

journal.cli.doctor.windows.parakeet.platform = Windows { $parakeet_name } 패키지 검증에는 Windows 런타임이 필요합니다

journal.cli.doctor.windows.parakeet.root = 패키지 bin 디렉터리에 패키지 루트가 없습니다: { $path }

journal.cli.doctor.windows.parakeet.verification = 서명된 { $parakeet_name } 앱 페이로드를 검증하지 못했습니다: { $error }

journal.cli.importer.arg.archive.conflict.commands = 인식할 수 없는 인수: 서로 충돌하는 오디오 보관함 명령

journal.cli.importer.arg.archive.conflict.flags = 인식할 수 없는 인수: 서로 충돌하는 오디오 보관함 플래그

journal.cli.importer.arg.archive.identity.scope = --archive-identity 플래그는 --audio-archive 플래그와 함께만 사용할 수 있습니다

journal.cli.importer.arg.archive.identity.sha256 = --archive-identity 값은 SHA-256 식별 정보여야 합니다

journal.cli.importer.arg.error = solstone journal importer: 오류: { $detail }

journal.cli.importer.arg.expected.one = 인수 { $argument }: 인수 하나가 필요합니다

journal.cli.importer.arg.facet.scope = --facet 플래그는 오디오 또는 텍스트 파일 하나를 가져오거나 신체 데이터를 가져올 때만 사용할 수 있습니다

journal.cli.importer.arg.invalid.int = 인수 { $flag }: 잘못된 정수 값: '{ $value }'

journal.cli.importer.arg.media.required = 다음 인수가 필요합니다: media

journal.cli.importer.arg.offset.limit.scope = 인식할 수 없는 인수: --offset/--limit 플래그는 --audio-archive-members 플래그와 함께만 사용할 수 있습니다

journal.cli.importer.arg.resume.scope = 인식할 수 없는 인수: --resume 플래그는 --audio-archive 플래그와 함께만 사용할 수 있습니다

journal.cli.importer.arg.source.zone.scope = 인식할 수 없는 인수: --source-zone 플래그는 --audio-archive 플래그와 함께만 사용할 수 있습니다

journal.cli.importer.arg.unrecognized = 인식할 수 없는 인수: { $arguments }

journal.cli.importer.arg.usage = usage: solstone journal importer [-h] [options] media [timestamp]

journal.cli.importer.audio.archive.admitted.line1 = 보관 폴더 { $run_id }: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.changed = 미리보기 이후 보관 폴더가 변경되었습니다. 다시 미리 확인하세요

journal.cli.importer.audio.archive.complete.line2 = { $parts } 저장함, { $tiles }. 처리 대기 중 { $pending }개, 처리됨 { $processed }개, 사용할 수 없음 { $unavailable }개, 거부됨 { $rejected }개

journal.cli.importer.audio.archive.complete.run = { $operation ->
    [new] 새 오디오 보관함 실행: { $run_id }
    [resume] 오디오 보관함 실행 재개함: { $run_id }
   *[unchanged] 오디오 보관함 실행, 더 저장할 것 없음: { $run_id }
}

journal.cli.importer.audio.archive.dry.run.resume = 심사를 통과한 실행을 살펴보려면 --audio-archive-status 플래그를 사용하세요

journal.cli.importer.audio.archive.failed = 오디오 보관함 가져오기 실패: { $error }

journal.cli.importer.audio.archive.folder.needs.zone = 폴더에는 --source-zone 플래그가 필요합니다

journal.cli.importer.audio.archive.left.out.count = { $reason }: { $count }

journal.cli.importer.audio.archive.left.out.header = 제외됨:

journal.cli.importer.audio.archive.left.out.inline = 제외됨: { $counts }

journal.cli.importer.audio.archive.left.out.reason = { $reason ->
    [source_rejected] 파일을 사용할 수 없음
    [unreadable] 파일을 읽을 수 없음
    [unsupported] 손상되었거나 이 가져오기에서 사용할 수 없는 종류의 파일
    [changed] 처음 읽은 뒤 파일이 변경됨
    [bad_duration] 녹음 파일이 비어 있음
    [unsettled_time] 시작 시각을 알 수 없음
    [nonexistent_local_time] 시계 조정으로 건너뛴 시작 시각
    [conflicting_evidence] 시작 시각이 서로 일치하지 않음
    [interval_conflict] 다른 녹음 파일과 겹침
    [held_by_existing_run] 이미 다른 실행에 있음
    [duplicate_member] 같은 녹음 파일이 이미 이 실행에 있음
    [published_tile] 그 시간에 이미 저장된 것이 있음
   *[other] 다른 이유
}

journal.cli.importer.audio.archive.members.failed = 오디오 보관함 파일 목록 표시 실패: { $error }

journal.cli.importer.audio.archive.members.included = 포함됨

journal.cli.importer.audio.archive.members.row = { $name } ({ $bytes }바이트, { $duration } ms): { $state }

journal.cli.importer.audio.archive.members.summary = 오디오 보관함 파일: run_id={ $run_id } offset={ $offset } count={ $count }

journal.cli.importer.audio.archive.preview.line1 = 오디오 보관함 미리보기: { $members }, { $source_bytes }, { $days }, { $tiles }

journal.cli.importer.audio.archive.progress.saved = { $total }개 중 { $saved }개 저장함({ $tiles })

journal.cli.importer.audio.archive.span.line = 기간: { $span }

journal.cli.importer.audio.archive.span.none = 없음

journal.cli.importer.audio.archive.span.range = { $first }~{ $last }

journal.cli.importer.audio.archive.status.failed = 오디오 보관함 상태 확인 실패: { $error }

journal.cli.importer.audio.archive.status.summary = 오디오 보관함 상태: run_id={ $run_id } total_parts={ $total_parts } saved_parts={ $saved_parts } saved_tiles={ $saved_tiles } pending_processing={ $pending } processed_parts={ $processed } unavailable_parts={ $unavailable } rejected_parts={ $rejected } save_complete={ $save_complete }

journal.cli.importer.audio.archive.zone.changed = 미리보기 이후 시간대가 변경되었습니다. 다시 미리 확인하세요

journal.cli.importer.audio.complete = 일반 오디오 가져오기 완료: { $outcome }

journal.cli.importer.audio.dropped.notice = 이 녹음 파일의 일부를 가져오지 못했습니다. 녹음 파일에서의 위치: { $ranges }. 다른 부분은 내 저널에 있으며, 파일을 다시 가져오면 그 부분이 한 번 더 추가됩니다.

journal.cli.importer.audio.dropped.range = { $start }~{ $end }

journal.cli.importer.audio.failed = 오디오 가져오기 실패: { $error }

journal.cli.importer.audio.manifest.failed = 가져온 오디오를 내 저널에 저장했지만 이 파일을 가져온 것으로 표시하지 못했습니다. 따라서 다시 가져오면 한 번 더 추가됩니다: { $error }

journal.cli.importer.audio.processing.failed = 오디오 가져오기 처리 실패: { $segments }

journal.cli.importer.audio.processing.stalled = 가져오기 도구가 기다리기를 멈췄을 때 아직 오디오 가져오기를 처리하고 있었습니다: { $segments }

journal.cli.importer.audio.runtime.failed = 오디오 가져오기 런타임 실패: { $error }

journal.cli.importer.backends.header = 동기화할 수 있는 백엔드:

journal.cli.importer.blog.by = 작성자: { $value }

journal.cli.importer.blog.choose = 선택…

journal.cli.importer.blog.clock = 시계를 뒤로 돌려 같은 시각이 두 번 있었던 때의 항목에는 어느 쪽 시각을 사용하시겠습니까?

journal.cli.importer.blog.comments = 댓글을 작성자와 함께 포함

journal.cli.importer.blog.conflict = 이 버전의 { $value } 항목도 내 저널에 추가하시겠습니까?

journal.cli.importer.blog.current.mood = 저장된 기분: { $value }

journal.cli.importer.blog.current.music = 음악: { $value }

journal.cli.importer.blog.description = 예전 블로그의 게시물과 댓글을 내 저널로 가져오기

journal.cli.importer.blog.dreamwidth = Dreamwidth

journal.cli.importer.blog.earlier = 첫 번째 시각

journal.cli.importer.blog.future = 날짜가 미래인 항목

journal.cli.importer.blog.kept = 내 저널이 블로그 내보내기 파일의 사본을 보관했습니다

journal.cli.importer.blog.later = 두 번째 시각

journal.cli.importer.blog.links = 링크로 남긴 미디어 참조: { $value }

journal.cli.importer.blog.livejournal = LiveJournal

journal.cli.importer.blog.missingdate = 사용할 수 있는 날짜가 없는 항목

journal.cli.importer.blog.missingid = ID가 없는 항목

journal.cli.importer.blog.name = 이 블로그의 이름(이 블로그의 다른 내보내기 파일에도 같은 이름을 사용하세요)

journal.cli.importer.blog.no = 아니요

journal.cli.importer.blog.on = { $value } 게시물에 단 답글

journal.cli.importer.blog.originals = 첨부된 미디어의 사본 보관

journal.cli.importer.blog.orphans = 이 내보내기 파일에 해당 게시물이 없는 답글: { $value }

journal.cli.importer.blog.other = 다른 블로그 사이트

journal.cli.importer.blog.partial = 위에 나열된 항목 없이 계속하시겠습니까?

journal.cli.importer.blog.platform = 이 블로그는 어디에 있던 것입니까?

journal.cli.importer.blog.reply = 답글

journal.cli.importer.blog.revised = 이 항목의 다른 버전

journal.cli.importer.blog.revision = 이 버전 추가

journal.cli.importer.blog.skip = 이 버전 건너뛰기

journal.cli.importer.blog.skipped = 건너뛴 항목: { $value }

journal.cli.importer.blog.undated = 답글 날짜를 알 수 없어 게시물 날짜에 표시됨

journal.cli.importer.blog.unplacedmedia = 해당 게시물이 없는 미디어

journal.cli.importer.blog.untitled = 제목 없는 게시물

journal.cli.importer.blog.yes = 예

journal.cli.importer.blog.zone = 블로그에서 사용한 시간대

journal.cli.importer.body.apple.already.ran = 이 가져오기는 이미 실행되었으므로 아무것도 가져오지 않았습니다. Apple Health 카드에서 새로 시작하세요.

journal.cli.importer.body.apple.card.only = --import-id 플래그는 카드에서 Apple Health 내보내기 파일을 저장할 때만 사용하므로 아무것도 가져오지 않았습니다.

journal.cli.importer.body.apple.preview.intro = Apple Health 내보내기 파일로 보입니다. 저장하면 다음 내용을 읽습니다: { $head }, { $tail }.

journal.cli.importer.body.apple.preview.moves = { $quantity ->
   *[other] 예라고 답하면 이미 다른 패싯에 있는 항목을 최대 { $count }개 옮길 수 있습니다.
}

journal.cli.importer.body.apple.preview.span = 기간은 { $first }부터 { $last }까지입니다. { $workouts }, 수면 단계를 합쳐 구성한 { $nights }, { $mindful }, { $readings }, { $daily }, { $logged }.

journal.cli.importer.body.apple.reads.daily = 걸음 수와 거리 같은 일일 합계

journal.cli.importer.body.apple.reads.logged = 음식과 증상처럼 직접 입력한 항목

journal.cli.importer.body.apple.reads.mindful = 마음 챙기기 시간

journal.cli.importer.body.apple.reads.readings = 심박수와 기타 측정값

journal.cli.importer.body.apple.reads.sleep = 수면

journal.cli.importer.body.apple.reads.workouts = 운동

journal.cli.importer.body.apple.unknown.import = --import-id 값에 해당하는 가져오기가 없으므로 아무것도 가져오지 않았습니다.

journal.cli.importer.body.apple.whole = Apple Health 가져오기는 항상 내보내기 파일 전체를 읽으므로 --date-from, --date-to 또는 --force 플래그를 사용할 수 없습니다. 아무것도 저장하지 않았습니다. 이 플래그 없이 다시 실행하세요.

journal.cli.importer.body.apple.wrong.export = 그 가져오기에는 이 내보내기 파일이 없으므로 아무것도 가져오지 않았습니다.

journal.cli.importer.body.days.hidden = { $quantity ->
   *[other] 내보내기 파일에서 신체 데이터 { $count }일 치가 숨겨져 있었으므로 이 저널에서도 숨겨집니다.
}

journal.cli.importer.body.facet.ask.existing = 운동, 수면과 기타 신체 데이터를 { $facet } 패싯에 정리하시겠습니까?

journal.cli.importer.body.facet.ask.make.body = 운동, 수면 및 기타 신체 데이터를 위한 신체 패싯을 만드시겠습니까?

journal.cli.importer.body.facet.ask.unmute = 신체 패싯이 일시 중지되어 있습니다. 운동, 수면 및 기타 신체 데이터를 위해 다시 켜시겠습니까?

journal.cli.importer.body.facet.moves.body = { $quantity ->
   *[other] 예라고 답하면 활동 화면에 이미 있는 항목을 { $from }에서 최대 { $count }개 옮길 수 있습니다.
}

journal.cli.importer.body.facet.moves.strava = { $quantity ->
   *[other] 예라고 답하면 이미 정리된 운동 { $count }회를 { $from }에서 옮깁니다.
}

journal.cli.importer.body.facet.no.means.body = 아니요라고 답하면 새 운동과 수면이 활동 화면에 표시되지 않으며, 일부 패싯만 볼 수 있는 에이전트는 이를 볼 수 없습니다. 검색과 신체 화면에는 계속 표시됩니다.

journal.cli.importer.body.facet.no.means.strava = 아니요라고 답하면 새 운동이 활동 화면에 표시되지 않고, 운동에서 사람이나 사물을 찾아내지 않으며, 일부 패싯만 볼 수 있는 에이전트는 이를 볼 수 없습니다. 검색과 신체 화면에는 계속 표시됩니다.

journal.cli.importer.body.facet.prompt.yn = { $question } [y/n]

journal.cli.importer.body.facet.save.failed = 답변을 저장하지 못했습니다: { $error }

journal.cli.importer.body.oura.bad.date = { $flag } 플래그에는 2026-01-31 같은 날짜를 입력해야 하는데 { $text } 값은 날짜가 아닙니다. 아무것도 읽지 않았습니다.

journal.cli.importer.body.oura.date.to.needs.from = --date-to 플래그는 --date-from 플래그와 함께 사용해야 합니다. 아무것도 읽지 않았습니다.

journal.cli.importer.body.oura.range.future = 그 범위는 오늘을 넘어가며, Oura에는 아직 그 기간의 데이터가 없습니다. 아무것도 읽지 않았습니다.

journal.cli.importer.body.oura.window.conflict = --window-days 플래그나 날짜 중 하나만 사용하세요. 아무것도 읽지 않았습니다.

journal.cli.importer.body.oura.window.zero = --window-days 값은 1일 이상이어야 합니다. 아무것도 읽지 않았습니다.

journal.cli.importer.body.zones.hours = { $quantity ->
   *[other] { $source } 데이터 { $count }시간분이 잘못된 시각에 표시될 수 있습니다. 이 저널에 있는 { $source } 데이터의 시간대와 다른 시간대로 저장되었기 때문입니다.
}

journal.cli.importer.body.zones.under.hour = 1시간 미만의 { $source } 데이터가 잘못된 시각에 표시될 수 있습니다. 이 저널에 있는 { $source } 데이터의 시간대와 다른 시간대로 저장되었기 때문입니다.

journal.cli.importer.connect.available = 연결할 수 있는 백엔드: oura, plaud

journal.cli.importer.connect.oura.both.required = Oura에는 클라이언트 ID와 클라이언트 보안 비밀번호가 모두 필요하므로 아무것도 저장하지 않았습니다.

journal.cli.importer.connect.oura.done = Oura가 연결되었으며, 연결 정보는 이 저널의 설정에 저장되었습니다.

journal.cli.importer.connect.oura.scopes = 요청한 권한: { $scopes }

journal.cli.importer.connect.unknown.backend = 알 수 없는 연결 백엔드: { $backend }

journal.cli.importer.count.attendee = { $quantity ->
   *[other] 고유 참석자 { $count }명
}

journal.cli.importer.count.calendar.event = { $quantity ->
   *[other] 캘린더 일정 { $count }개
}

journal.cli.importer.count.conversation = { $quantity ->
   *[other] 대화 { $count }개
}

journal.cli.importer.count.daily.total = { $quantity ->
   *[other] 일일 합계 { $count }개
}

journal.cli.importer.count.day = { $quantity ->
   *[other] { $count }일
}

journal.cli.importer.count.entity = { $quantity ->
   *[other] 개체 { $count }개
}

journal.cli.importer.count.event = { $quantity ->
   *[other] 일정 { $count }개
}

journal.cli.importer.count.facet = { $quantity ->
   *[other] 패싯 { $count }개
}

journal.cli.importer.count.logged.entry = { $quantity ->
   *[other] 직접 입력한 항목 { $count }개
}

journal.cli.importer.count.member = { $quantity ->
   *[other] 파일 { $count }개
}

journal.cli.importer.count.message = { $quantity ->
   *[other] 메시지 { $count }개
}

journal.cli.importer.count.mindful.session = { $quantity ->
   *[other] 마음 챙기기 세션 { $count }회
}

journal.cli.importer.count.night = { $quantity ->
   *[other] 수면 { $count }일
}

journal.cli.importer.count.part = { $quantity ->
   *[other] 부분 { $count }개
}

journal.cli.importer.count.pdf.document = { $quantity ->
   *[other] 문서 { $count }개
}

journal.cli.importer.count.reading = { $quantity ->
   *[other] 측정값 { $count }개
}

journal.cli.importer.count.recording = { $quantity ->
   *[other] 녹음 파일 { $count }개
}

journal.cli.importer.count.segment = { $quantity ->
   *[other] 구간 { $count }개
}

journal.cli.importer.count.source.byte = { $quantity ->
   *[other] 원본 { $count }바이트
}

journal.cli.importer.count.tile = { $quantity ->
   *[other] 오디오 조각 { $count }개
}

journal.cli.importer.count.total.page = { $quantity ->
   *[other] 총 { $count }페이지
}

journal.cli.importer.count.warning = { $quantity ->
   *[other] 경고 { $count }건
}

journal.cli.importer.count.workout = { $quantity ->
   *[other] 운동 { $count }회
}

journal.cli.importer.desktop.exe.no.parent = 현재 실행 파일에 상위 디렉터리가 없습니다

journal.cli.importer.desktop.missing.sibling = 함께 있어야 할 실행 파일이 없습니다: { $path }

journal.cli.importer.embedded.body.refusal = Apple Health 내보내기 파일과 Oura 데이터는 컴퓨터에 있는 저널이 가져오므로 아무것도 가져오지 않았습니다.

journal.cli.importer.error.apple.inspect = Apple Health 내보내기 파일을 검사하지 못했습니다. 올바른 내보내기 파일로 다시 시도하세요

journal.cli.importer.error.facet.not.unmuted = "{ $facet }" 패싯은 일시 중지되지 않은 내 패싯 목록에 없으므로 아무것도 가져오지 않았습니다. 일시 중지되지 않은 내 패싯: { $enabled }

journal.cli.importer.error.facet.scope = --facet 플래그는 오디오 파일, 일반 텍스트 파일 또는 신체 데이터 가져오기에만 적용되므로 아무것도 가져오지 않았습니다. 이 항목은 플래그 없이 가져오세요

journal.cli.importer.error.facets.unreadable = 패싯을 읽지 못했으므로 아무것도 가져오지 않았습니다: { $error }

journal.cli.importer.error.no.facet.conflict = 인수 --no-facet: --facet 인수와 함께 사용할 수 없습니다

journal.cli.importer.error.no.facet.scope = --no-facet 플래그는 신체 데이터 가져오기에만 적용되므로 아무것도 가져오지 않았습니다. 이 항목은 플래그 없이 가져오세요

journal.cli.importer.error.preview.failed = 가져오기를 미리 확인하지 못했습니다: { $error }

journal.cli.importer.error.stopped = 가져오기가 중지되었습니다

journal.cli.importer.error.timestamp.format = 타임스탬프는 YYYYMMDD_HHMMSS 형식이어야 합니다

journal.cli.importer.error.timestamp.format.offset = 타임스탬프는 YYYYMMDD_HHMMSS 형식이거나 2025-11-02T01:30:00-07:00처럼 오프셋이 있는 날짜와 시각이어야 합니다

journal.cli.importer.error.unknown.source = 알 수 없는 가져오기 도구 소스: { $source }

journal.cli.importer.error.zone.changed.preview = 미리보기 이후 시간대가 변경되었습니다. 가져오기 전에 다시 미리 확인하세요

journal.cli.importer.facebook.added = 추가한 항목: { $value }

journal.cli.importer.facebook.album = Facebook에 추가한 사진

journal.cli.importer.facebook.albumpicturesadded = 앨범에만 있어 Facebook에 추가한 날짜에 포함한 사진: { $value }

journal.cli.importer.facebook.albumpicturesleft = 앨범 사진 중 어느 것이 게시물에도 있는지 내 저널이 구분하지 못해 제외한 사진: { $value }

journal.cli.importer.facebook.already = 전에 이미 가져온 항목: { $value }

journal.cli.importer.facebook.archived = 보관된 Facebook 게시물

journal.cli.importer.facebook.chatpicturesadded = 채팅에 포함한 사진: { $value }

journal.cli.importer.facebook.chatpicturesheld = 사진 자체나 그 메시지를 전에 가져온 적이 있어 추가하지 않은 채팅 사진: { $value }

journal.cli.importer.facebook.chatpicturesleft = 어느 채팅이나 메시지의 사진인지 내 저널이 확실히 알 수 없어 제외한 채팅 사진: { $value }

journal.cli.importer.facebook.chatpicturesover = 채팅에서 5분마다 20장까지만 가져올 수 있어 제외한 사진: { $value }

journal.cli.importer.facebook.chats = 가져오지 않은 Messenger 채팅: { $value }

journal.cli.importer.facebook.comment = Facebook 댓글

journal.cli.importer.facebook.dated = 직접 지정한 날짜: { $value }

journal.cli.importer.facebook.description = Facebook 내보내기 파일에서 게시물, 댓글, 이벤트와 Messenger 채팅 가져오기

journal.cli.importer.facebook.edited = 처음 가져온 뒤 수정되었지만 그대로 둔 항목: { $value }

journal.cli.importer.facebook.event = Facebook 이벤트

journal.cli.importer.facebook.friend = 새 Facebook 친구

journal.cli.importer.facebook.going = 참석한다고 응답함

journal.cli.importer.facebook.group = 그룹: { $value }

journal.cli.importer.facebook.groupcomment = Facebook 그룹 댓글

journal.cli.importer.facebook.groupjoin = Facebook 그룹에 가입함

journal.cli.importer.facebook.grouppost = Facebook 그룹 게시물

journal.cli.importer.facebook.held = 이미 가져온 채팅입니까, 아니면 이 내보내기 파일의 다른 채팅입니까? { $value }

journal.cli.importer.facebook.heldchoose = 답하지 않음, 제외

journal.cli.importer.facebook.heldlater = 지금은 제외했지만 더 물어볼 채팅: { $value }. 답하려면 이 내보내기 파일을 다시 가져오세요.

journal.cli.importer.facebook.heldseparate = 아니요, 별개의 채팅입니다

journal.cli.importer.facebook.heldthat = 예, { $value } 채팅과 같습니다

journal.cli.importer.facebook.heldwaiting = 답할 때까지 제외한 채팅: { $value }

journal.cli.importer.facebook.hosted = 내가 주최한 이벤트

journal.cli.importer.facebook.html = 이 내보내기 파일은 HTML 형식입니다. 정보를 다시 내보내면서 형식으로 JSON을 선택하세요.

journal.cli.importer.facebook.inalbum = 앨범: { $value }

journal.cli.importer.facebook.media = 가져오지 않은 사진, 동영상과 소리 파일: { $value }

journal.cli.importer.facebook.mediaonly = 이 ZIP에는 사진과 동영상만 있습니다. 가져오기 화면에서 게시물이나 채팅이 있는 ZIP으로 시작한 다음, 가져오기를 시작하기 전에 이 ZIP을 추가하세요.

journal.cli.importer.facebook.messages = 추가할 메시지: { $value }

journal.cli.importer.facebook.messagesadded = 추가한 메시지: { $value }

journal.cli.importer.facebook.messagesalready = 전에 이미 가져온 메시지: { $value }

journal.cli.importer.facebook.messagesedited = 처음 가져온 뒤 수정되었지만 그대로 둔 메시지: { $value }

journal.cli.importer.facebook.messagesundated = 사용할 수 있는 날짜가 없어 제외한 메시지: { $value }

journal.cli.importer.facebook.newchats = 추가할 메시지가 있는 Messenger 채팅: { $value }

journal.cli.importer.facebook.nothing = 이 내보내기 파일에는 가져올 게시물, 댓글, 이벤트나 채팅이 없습니다.

journal.cli.importer.facebook.notyours = 내가 쓴 적이 없어 제외한 채팅: { $value }

journal.cli.importer.facebook.otherpage = 다른 페이지나 프로필의 Facebook 게시물

journal.cli.importer.facebook.otherpeople = 내 타임라인에 다른 사람이 써서 제외한 게시물: { $value }

journal.cli.importer.facebook.partial = 읽지 못한 파일 없이 계속

journal.cli.importer.facebook.picturechoice = 게시물과 앨범의 사진

journal.cli.importer.facebook.picturechoicechats = 이 내보내기 파일의 사진

journal.cli.importer.facebook.pictures = 가져오지 않은 사진과 동영상: { $value }

journal.cli.importer.facebook.picturesadded = 게시물에 포함한 사진: { $value }

journal.cli.importer.facebook.pictureselsewhere = 찾지 못했지만 이 내보내기의 다른 ZIP에 있을 수 있는 사진: { $value }

journal.cli.importer.facebook.picturesheld = 게시물을 전에 가져온 적이 있어 추가하지 않은 사진: { $value }

journal.cli.importer.facebook.picturesinchats = 게시물, 앨범과 가져오는 채팅에서 작은 사진 사본 가져오기

journal.cli.importer.facebook.picturesmissing = 찾지 못해 제외한 사진: { $value }

journal.cli.importer.facebook.picturesnone = 제외

journal.cli.importer.facebook.picturesnoroom = 내 저널이 실행되는 컴퓨터에 이 사진을 저장할 여유 공간이 부족합니다. 공간을 확보하거나 사진을 제외하세요.

journal.cli.importer.facebook.picturesonposts = 게시물과 앨범에서 작은 사진 사본 가져오기

journal.cli.importer.facebook.picturesover = 게시물에서 5분마다 20장까지만 가져올 수 있어 제외한 사진: { $value }

journal.cli.importer.facebook.picturesposts = 작은 사본 가져오기

journal.cli.importer.facebook.picturesunusable = 너무 크거나, 움직이는 이미지이거나, 읽을 수 없어 제외한 사진: { $value }

journal.cli.importer.facebook.place = 장소: { $value }

journal.cli.importer.facebook.post = Facebook 게시물

journal.cli.importer.facebook.reach = Messenger 채팅을 얼마나 이전까지 가져올지

journal.cli.importer.facebook.reachall = 전체

journal.cli.importer.facebook.reachchoose = 얼마나 이전까지 가져올지 선택

journal.cli.importer.facebook.reachfive = 지난 5년

journal.cli.importer.facebook.reachnone = 채팅 가져오지 않기

journal.cli.importer.facebook.reachone = 지난 1년

journal.cli.importer.facebook.reachthree = 지난 3년

journal.cli.importer.facebook.reaction = Facebook 반응

journal.cli.importer.facebook.reel = Facebook 릴스

journal.cli.importer.facebook.several = 이 ZIP에는 Facebook 내보내기가 2개 이상 있습니다. 내보내기마다 별도의 ZIP으로 가져오세요.

journal.cli.importer.facebook.small = 반응, 새 친구와 가입한 그룹 포함

journal.cli.importer.facebook.smallfound = 제외한 반응, 새 친구와 가입한 그룹: { $value }

journal.cli.importer.facebook.span = 이 내보내기 파일의 날짜: { $value }

journal.cli.importer.facebook.story = Facebook 스토리

journal.cli.importer.facebook.trash = Facebook 휴지통에 있어 제외한 게시물: { $value }

journal.cli.importer.facebook.twoyou = 내 이름을 가진 사람이 두 명 있어 제외한 채팅: { $value }

journal.cli.importer.facebook.undated = 사용할 수 있는 날짜가 없어 제외한 항목: { $value }

journal.cli.importer.facebook.unnamed = 이름 없는 채팅

journal.cli.importer.facebook.unreadable = 다음 파일을 읽지 못했습니다: { $value }

journal.cli.importer.facebook.unrecognized = 저널이 아직 읽을 수 없어 제외한 항목: { $value }

journal.cli.importer.facebook.unsent = 전송이 취소되어 제외한 메시지: { $value }

journal.cli.importer.facebook.upcoming = 아직 열리지 않아 제외한 이벤트: { $value }. 추가하려면 나중에 받은 내보내기 파일을 가져오세요.

journal.cli.importer.facebook.who = 이 채팅에서 어느 것이 내 이름입니까?

journal.cli.importer.facebook.whochoose = 내 이름 선택

journal.cli.importer.facebook.whosure = { $value } (모든 채팅에 있음)

journal.cli.importer.facebook.with = 태그된 사람: { $value }

journal.cli.importer.facebook.wordless = 사진이나 스티커처럼 글이 없어 제외한 메시지: { $value }

journal.cli.importer.facebook.yourname = 이 채팅의 내 이름: { $value }

journal.cli.importer.force.day.notice = 안내: 이 파일의 날짜: { $fresh }, 이전 가져오기에서 사용한 날짜: { $stored }. 이번 --force 가져오기에서는 { $planned } 날짜를 사용합니다. 기존 구간은 옮기지 않습니다.

journal.cli.importer.force.pdf.day.notice = 안내: 이 파일 이름의 날짜: { $fresh }, 이전 가져오기에서 사용한 날짜: { $stored }. PDF 자체의 날짜에 따라 다른 날이 선택될 수 있습니다. 날짜를 지정하려면 --timestamp 플래그를 사용하세요. 기존 구간은 옮기지 않습니다.

journal.cli.importer.generic.text.complete = 일반 텍스트 가져오기 완료: segments={ $segments }

journal.cli.importer.generic.text.untimed.line1 = 이 파일에서 발언 시각을 찾지 못해, 가져오기 시작 시각에 구간 하나로 추가했습니다. 각 줄은 쓰인 그대로입니다.

journal.cli.importer.generic.text.untimed.line2 = 저널이 아직 읽지 못하는 방식으로 시각이 표시된 전사문이 있다면 추가를 요청하세요: { $url }

journal.cli.importer.help.opt.archive.members = { $indent }오디오 보관함 실행의 파일 목록 표시(--offset 및 --limit 플래그와 함께 사용)

journal.cli.importer.help.opt.archive.status = { $indent }오디오 보관함 실행의 간단한 상태 출력

journal.cli.importer.help.opt.audio.archive.line1 = { $indent }--audio-archive PATH  Ogg Opus 녹음 파일 폴더 또는 JSON 매니페스트 가져오기

journal.cli.importer.help.opt.audio.archive.line2 = { $indent }폴더: Limitless 파일 이름과 --source-zone 플래그가 필요합니다.

journal.cli.importer.help.opt.audio.archive.line3 = { $indent }매니페스트: { $example }

journal.cli.importer.help.opt.audio.archive.line4 = { $indent }또는 파일의 시각에 local_civil 및 source_zone 필드를 사용하세요.

journal.cli.importer.help.opt.audio.archive.line5 = { $indent }경로는 절대 경로이거나 매니페스트를 기준으로 한 상대 경로입니다.

journal.cli.importer.help.opt.audio.archive.line6 = { $indent }매니페스트에 명시한 시각이 파일 이름보다 우선합니다.

journal.cli.importer.help.opt.audio.archive.line7 = { $indent }단일 스트림 모노/스테레오 Ogg Opus를 지원합니다. 다른 컨테이너는 제외됩니다.

journal.cli.importer.help.opt.audio.archive.line8 = { $indent }저장하기 전에 크기를 표시합니다. --dry-run 플래그를 사용하면 아무것도 저장하지 않습니다.

journal.cli.importer.help.opt.auto = { $indent }--auto                감지된 타임스탬프 사용

journal.cli.importer.help.opt.backends = { $indent }--backends            동기화할 수 있는 가져오기 도구 백엔드 목록 표시

journal.cli.importer.help.opt.confirm.body = { $indent }--confirm-body-save   이번 실행에서 민감한 신체 데이터 가져오기 결과를 저장해도 됨을 확인

journal.cli.importer.help.opt.debug = { $indent }-d, --debug            디버그 로깅 활성화

journal.cli.importer.help.opt.deterministic.line1 = { $indent }--deterministic-only  파일에서 날짜를 읽을 수 없으면 건너뜀(종료 코드 0)

journal.cli.importer.help.opt.deterministic.line2 = { $indent }(실패로 처리하지 않음)

journal.cli.importer.help.opt.dry.run = { $indent }--dry-run             저널에 쓰지 않고 가져올 내용 표시

journal.cli.importer.help.opt.facet.line1 = { $indent }--facet FACET         이 오디오 파일, 텍스트 파일 또는 신체 데이터 가져오기를 FACET 패싯에 정리

journal.cli.importer.help.opt.facet.line2 = { $indent }(저널이 선택하는 대신, 일시 중지되지 않은 내 패싯 중 하나를 지정)

journal.cli.importer.help.opt.facet.line3 = { $indent }(신체 데이터 가져오기의 경우: 기억된 패싯 또는 없음)

journal.cli.importer.help.opt.force = { $indent }--force               다시 가져오기. 녹음 파일의 이전 구간이 남으므로 두 번 보관됩니다. 신체 데이터 소스는 별도의 가져오기를 만듭니다

journal.cli.importer.help.opt.help = { $indent }-h, --help            이 도움말 메시지를 표시하고 종료

journal.cli.importer.help.opt.json.line1 = { $indent }--json                결과를 JSON으로 출력. 보관 폴더를 저장할 때는 진행 상황 객체와

journal.cli.importer.help.opt.json.line2 = { $indent }최종 결과를 한 줄에 JSON 객체 하나씩 출력합니다.

journal.cli.importer.help.opt.limit = { $indent }--limit LIMIT         목록에 표시할 최대 파일 수(기본값 100, 최대 1000)

journal.cli.importer.help.opt.list.importers = { $indent }--list-importers      사용할 수 있는 파일 가져오기 도구 목록 표시

journal.cli.importer.help.opt.no.facet.line1 = { $indent }--no-facet            기억된 기본값과 관계없이 이 신체 데이터 가져오기를

journal.cli.importer.help.opt.no.facet.line2 = { $indent }어느 패싯에도 정리하지 않음

journal.cli.importer.help.opt.offset = { $indent }--offset OFFSET       파일 목록의 시작 오프셋

journal.cli.importer.help.opt.resume = { $indent }--resume IMPORT_ID    오디오 보관함의 고정된 계획에서 저장되지 않은 부분 채우기

journal.cli.importer.help.opt.save = { $indent }--save                --sync 플래그와 함께 사용: 새 파일을 다운로드하고 가져오기(기본값은 시험 실행)

journal.cli.importer.help.opt.source = { $indent }--source SOURCE       분류된 형식(ics, 채팅 내보내기 파일, 이미지, PDF)에 필요

journal.cli.importer.help.opt.source.zone = { $indent }--source-zone IANA    폴더로 된 오디오 보관함 또는 현지 시각의 시간대(예: America/New_York)

journal.cli.importer.help.opt.timestamp = { $indent }일반 .txt/.md 파일에는 이 플래그를 사용하거나, --auto 플래그로 감지된 타임스탬프를 사용하세요(--timestamp YYYYMMDD_HHMMSS 또는 2025-11-02T01:30:00-07:00처럼 오프셋이 있는 날짜와 시각)

journal.cli.importer.help.opt.verbose = { $indent }-v, --verbose         자세한 출력 활성화

journal.cli.importer.help.options.header = 옵션:

journal.cli.importer.help.positional.header = 위치 인수:

journal.cli.importer.help.positional.media = { $indent }media                 오디오 또는 텍스트 파일 경로

journal.cli.importer.help.summary = 미디어 파일을 저널로 가져오기

journal.cli.importer.help.usage = usage: solstone journal importer [-h] [--timestamp TIMESTAMP] [--facet FACET] [--no-facet]

journal.cli.importer.instagram.archived = 보관된 Instagram 게시물

journal.cli.importer.instagram.chats = 제외한 Instagram 채팅: { $value }

journal.cli.importer.instagram.comment = Instagram 댓글

journal.cli.importer.instagram.left = 이 내보내기에서 열지 않은 기타 파일: { $value }

journal.cli.importer.instagram.mediaonly = JSON 형식의 Instagram 활동이 있는 ZIP을 선택하세요.

journal.cli.importer.instagram.newchats = 추가할 메시지가 있는 Instagram 채팅: { $value }

journal.cli.importer.instagram.nothing = Instagram 게시물, 스토리, 릴스, 댓글이나 채팅을 찾지 못했습니다. JSON 형식의 Instagram 활동이 있는 ZIP을 선택하세요.

journal.cli.importer.instagram.omitted = 반응이나 스티커처럼 메시지에서 제외한 부분: { $value }

journal.cli.importer.instagram.picturechoice = 게시물과 스토리의 사진

journal.cli.importer.instagram.picturesinchats = 게시물, 스토리와 가져오는 채팅에서 작은 사진 사본 가져오기

journal.cli.importer.instagram.picturesonposts = 게시물과 스토리에서 작은 사진 사본 가져오기

journal.cli.importer.instagram.post = Instagram 게시물

journal.cli.importer.instagram.reach = Instagram 채팅을 얼마나 이전까지 가져올지

journal.cli.importer.instagram.reaction = Instagram 좋아요

journal.cli.importer.instagram.reel = Instagram 릴스

journal.cli.importer.instagram.several = 이 ZIP에는 Instagram 내보내기가 2개 이상 있습니다. 한 번에 하나만 선택하세요.

journal.cli.importer.instagram.small = 좋아요 포함

journal.cli.importer.instagram.smallfound = 제외한 좋아요: { $value }

journal.cli.importer.instagram.story = Instagram 스토리

journal.cli.importer.instagram.videos = 게시물, 스토리와 릴스에서 제외한 동영상과 오디오: { $value }

journal.cli.importer.keep.added = 추가한 메모와 항목: { $value }

journal.cli.importer.keep.additional = 이 메모에서 찾은 기타 세부 정보: { $value }

journal.cli.importer.keep.already = 이미 내 저널에 있는 메모: { $value }

journal.cli.importer.keep.archived = 보관된 메모 포함

journal.cli.importer.keep.calendar = 캘린더를 가져오려면 캘린더 가져오기를 선택하세요.

journal.cli.importer.keep.description = Google 테이크아웃 ZIP에서 Google Keep 메모 가져오기

journal.cli.importer.keep.keep.attachments = 첨부 파일의 사본 보관

journal.cli.importer.keep.labels = 이 내보내기 파일의 라벨: { $value }

journal.cli.importer.keep.match = 저널이 { $value } 메모를 어떻게 추가하게 하시겠습니까?

journal.cli.importer.keep.media.failed = { $value } 파일을 읽지 못했습니다. 업로드한 파일은 계속 사용할 수 있습니다.

journal.cli.importer.keep.missing = 다음 파일을 가져오지 못했습니다: { $value }

journal.cli.importer.keep.no = 아니요

journal.cli.importer.keep.other = 이 가져오기에서 제외한 다른 폴더: { $value }

journal.cli.importer.keep.partial = 사용할 수 있는 메모와 첨부 파일로 계속

journal.cli.importer.keep.pending = 이전 가져오기가 아직 마무리되고 있습니다. 끝나면 다시 시도하세요.

journal.cli.importer.keep.product = Google Keep 포함

journal.cli.importer.keep.retained = 보관한 첨부 파일 원본: { $value }

journal.cli.importer.keep.retention = 이 선택은 이 가져오기에 포함된 메모의 첨부 파일에 적용됩니다. 저널은 ZIP의 다른 파일을 제외합니다.

journal.cli.importer.keep.revision.of = { $value } 메모의 수정본으로 추가

journal.cli.importer.keep.separate = 별도의 메모로 추가

journal.cli.importer.keep.stale = 가져오기가 변경되었습니다. 시작하기 전에 다시 검토하세요.

journal.cli.importer.keep.trash = 휴지통의 메모 포함

journal.cli.importer.keep.untitled = 제목 없는 메모

journal.cli.importer.keep.yes = 예

journal.cli.importer.linkedin.added = 추가한 항목: { $value }

journal.cli.importer.linkedin.already = 전에 이미 가져온 항목: { $value }

journal.cli.importer.linkedin.article = LinkedIn 글

journal.cli.importer.linkedin.articleundated = 내보내기 파일에 이 글이 게시된 때가 나와 있지 않습니다

journal.cli.importer.linkedin.badrows = 읽지 못해 제외한 항목: { $value }

journal.cli.importer.linkedin.basic = 이 내보내기 파일에는 게시물, 댓글이나 반응이 없습니다. 더 큰 데이터 압축 파일을 요청했다면 LinkedIn이 최대 이틀 뒤에 두 번째 이메일로 보냅니다. 그 ZIP도 가져오면 새 항목만 추가됩니다.

journal.cli.importer.linkedin.career = 내 LinkedIn 프로필

journal.cli.importer.linkedin.careernote = { $value } 기준으로 프로필에 있던 내용이며, 그날 일어난 일이 아닙니다

journal.cli.importer.linkedin.chats = 가져오지 않은 LinkedIn 채팅: { $value }

journal.cli.importer.linkedin.comment = LinkedIn 댓글

journal.cli.importer.linkedin.companyfollow = LinkedIn 회사 팔로우

journal.cli.importer.linkedin.connectedwith = LinkedIn에서 { $value } 님과 1촌 맺음

journal.cli.importer.linkedin.connections = 새 LinkedIn 1촌: { $value }

journal.cli.importer.linkedin.course = 수료한 LinkedIn Learning 강의

journal.cli.importer.linkedin.description = LinkedIn 내보내기 파일에서 게시물, 댓글, 1촌, 이벤트와 메시지 가져오기

journal.cli.importer.linkedin.drafts = 제외한 글 초안: { $value }

journal.cli.importer.linkedin.edited = 처음 가져온 뒤 수정되었지만 그대로 둔 항목: { $value }

journal.cli.importer.linkedin.endorsementgiven = 내가 한 LinkedIn 보유기술 추천

journal.cli.importer.linkedin.endorsementreceived = 내가 받은 LinkedIn 보유기술 추천

journal.cli.importer.linkedin.event = LinkedIn 이벤트

journal.cli.importer.linkedin.eventnote = 내 LinkedIn 이벤트 목록에 있습니다. 내보내기 파일에는 참석했는지 나와 있지 않습니다.

journal.cli.importer.linkedin.facts = 사람 페이지에 1촌을 맺은 때와, 내보내기 파일에 있는 경우 LinkedIn에 나온 직업 표시

journal.cli.importer.linkedin.jobapplication = LinkedIn 입사 지원

journal.cli.importer.linkedin.jobs = 지원하거나 저장한 채용공고 포함

journal.cli.importer.linkedin.jobsfound = 제외한 채용공고(지원하거나 저장함): { $value }

journal.cli.importer.linkedin.left = 이 내보내기에서 열지 않은 기타 파일: { $value }

journal.cli.importer.linkedin.listedthen = { $day } 기준 LinkedIn에 나온 정보: { $value }

journal.cli.importer.linkedin.matched = 내 저널에서 1촌과 성명이 같은 사람: { $value }. 내 저널에 있는 사람이 바뀌면 이 값도 바뀝니다.

journal.cli.importer.linkedin.media = 함께 있던 사진이나 동영상은 가져오지 않았습니다

journal.cli.importer.linkedin.memberfollow = LinkedIn 팔로우

journal.cli.importer.linkedin.messagedrafts = 제외한 메시지 초안: { $value }

journal.cli.importer.linkedin.messagesadded = 추가한 메시지: { $value }

journal.cli.importer.linkedin.namelessnotes = 내보내기 파일에 어느 채팅의 것인지 나와 있지 않아 제외한 초대 메시지: { $value }

journal.cli.importer.linkedin.newchats = 추가할 메시지가 있는 LinkedIn 채팅: { $value }

journal.cli.importer.linkedin.nothing = LinkedIn의 더 큰 데이터 압축 파일이 아닌 것 같습니다. 그 파일을 요청한 다음 받은 ZIP을 가져오세요.

journal.cli.importer.linkedin.partial = 읽지 못한 파일 없이 계속

journal.cli.importer.linkedin.post = LinkedIn 게시물

journal.cli.importer.linkedin.reach = LinkedIn 메시지를 얼마나 이전까지 가져올지

journal.cli.importer.linkedin.reaction = LinkedIn 반응

journal.cli.importer.linkedin.reactioncelebrate = 반응: 축하

journal.cli.importer.linkedin.reactioncurious = 반응: 궁금함

journal.cli.importer.linkedin.reactionfunny = 반응: 재미있음

journal.cli.importer.linkedin.reactioninsightful = 반응: 유익함

journal.cli.importer.linkedin.reactionlike = 반응: 좋아요

journal.cli.importer.linkedin.reactionlove = 반응: 최고

journal.cli.importer.linkedin.reactionsupport = 반응: 응원

journal.cli.importer.linkedin.receivedfrom = { $value } 님이 나에 대해 쓴 글:

journal.cli.importer.linkedin.recommendationgiven = 내가 쓴 LinkedIn 추천서

journal.cli.importer.linkedin.recommendationreceived = 나에 대한 LinkedIn 추천서

journal.cli.importer.linkedin.repost = LinkedIn 퍼가기

journal.cli.importer.linkedin.savedjob = 저장한 LinkedIn 채용공고

journal.cli.importer.linkedin.sectioncertification = 자격증

journal.cli.importer.linkedin.sectioneducation = 학력

journal.cli.importer.linkedin.sectionheadline = 헤드라인

journal.cli.importer.linkedin.sectionposition = 경력

journal.cli.importer.linkedin.sectionproject = 프로젝트

journal.cli.importer.linkedin.sectionpublication = 출판물

journal.cli.importer.linkedin.sectionskill = 보유기술

journal.cli.importer.linkedin.sectionsummary = 요약

journal.cli.importer.linkedin.several = 이 ZIP에는 LinkedIn 내보내기가 2개 이상 있습니다. 내보내기마다 별도의 ZIP으로 가져오세요.

journal.cli.importer.linkedin.small = 반응, 투표, 팔로우, 보유기술 추천과 수료한 강의 포함

journal.cli.importer.linkedin.smallfound = 제외한 반응, 투표, 팔로우, 보유기술 추천과 수료한 강의: { $value }

journal.cli.importer.linkedin.span = 이 내보내기 파일의 날짜: { $value }

journal.cli.importer.linkedin.twoyou = 내 프로필일 수 있는 프로필이 두 개 있어 제외한 채팅: { $value }

journal.cli.importer.linkedin.undated = 사용할 수 있는 날짜가 없어 제외한 항목: { $value }

journal.cli.importer.linkedin.unfollowed = 이후 팔로우 취소함

journal.cli.importer.linkedin.unnamed = 내보내기 파일에 이름이 없어 제외한 1촌: { $value }

journal.cli.importer.linkedin.unplaced = 시각을 신뢰할 수 없어 제외한 게시물, 댓글, 반응, 투표와 퍼가기: { $value }

journal.cli.importer.linkedin.unplacedmessages = 내보내기 파일에 어느 채팅의 것인지 나와 있지 않아 제외한 메시지: { $value }

journal.cli.importer.linkedin.unreadable = 다음 파일을 읽지 못했습니다: { $value }

journal.cli.importer.linkedin.upcoming = 아직 열리지 않아 제외한 이벤트: { $value }. 추가하려면 나중에 받은 내보내기 파일을 가져오세요.

journal.cli.importer.linkedin.vote = LinkedIn 투표 참여

journal.cli.importer.list.desc.apple.health = 저널에 쓰지 않고 Apple Health export.xml 데이터 미리보기

journal.cli.importer.list.desc.apple.journal = Apple 일기 내보내기 파일의 항목

journal.cli.importer.list.desc.chatgpt = ChatGPT 내보내기 파일에서 대화 가져오기

journal.cli.importer.list.desc.claude = Claude 채팅 내보내기 파일에서 대화 가져오기

journal.cli.importer.list.desc.day.one = { $slot1 } { $slot2 } 내보내기 파일의 항목과 첨부 파일

journal.cli.importer.list.desc.daylio = { $slot1 } { $slot2 } 내보내기 파일의 기분, 활동과 메모

journal.cli.importer.list.desc.document = 작업자 기반 텍스트 및 래스터 추출로 문서 가져오기

journal.cli.importer.list.desc.evernote = Evernote 내보내기 파일의 메모

journal.cli.importer.list.desc.gemini = Google 테이크아웃의 Gemini 또는 Bard 내보내기 파일에서 대화 가져오기

journal.cli.importer.list.desc.ics = ICS 캘린더 파일 또는 Google Calendar 내보내기 ZIP에서 일정 가져오기

journal.cli.importer.list.desc.image = 이미지 하나를 가져와 비전 모델로 내용 설명

journal.cli.importer.list.desc.journal.archive = 내보낸 저널 압축 파일을 현재 저널에 합치기

journal.cli.importer.list.desc.oura = Oura API v2 JSON 문서 미리보기(합성 테스트 데이터. 저장 경로는 이후의 조건부 단계)

journal.cli.importer.list.desc.strava = Strava 다운로드 파일의 운동(activities.csv 파일만 읽음)

journal.cli.importer.list.header = 파일 가져오기 도구:

journal.cli.importer.mem.absent = 메모에 링크되어 있지만 ZIP에 없는 파일: { $value }

journal.cli.importer.mem.added = 추가한 메모: { $value }

journal.cli.importer.mem.already = 이미 내 저널에 있는 메모: { $value }

journal.cli.importer.mem.collections = 컬렉션: { $value }

journal.cli.importer.mem.description = Mem 내보내기 파일에서 메모와 사진 가져오기

journal.cli.importer.mem.files = 제외한 기타 파일: { $value }

journal.cli.importer.mem.incomplete = Mem이 이 내보내기 파일에 모든 것을 포함하지 못했습니다. ZIP에 export-report.md 파일이 있으면 빠진 항목이 거기에 나와 있습니다.

journal.cli.importer.mem.linked = 링크된 파일 { $value }에서:

journal.cli.importer.mem.nothing = 컴퓨터로 내보낼 때 Mem이 만드는 ZIP이 아닌 것 같습니다. Mem에서 새 내보내기를 시작하고 "My Computer"를 선택한 다음, 그 ZIP을 그대로 가져오세요.

journal.cli.importer.mem.recordings = 제외한 오디오 녹음 및 동영상 녹화 파일: { $value }

journal.cli.importer.mem.span = 이 메모의 날짜: { $value }

journal.cli.importer.mem.texts = 링크한 메모가 없어 제외한 텍스트 파일: { $value }

journal.cli.importer.mem.undated = 사용할 수 있는 날짜가 없어 제외한 메모: { $value }

journal.cli.importer.mem.unread = 읽지 못해 제외한 메모: { $value }

journal.cli.importer.mem.untitled = 제목 없는 메모

journal.cli.importer.notes.folder.retired = 메모 폴더 가져오기는 없어졌습니다. Obsidian 보관함은 보관함이 있는 컴퓨터의 solstone 앱에서 켜면 내 저널로 들어옵니다

journal.cli.importer.oura.app.needed = 이 저널은 아직 Oura에 등록한 앱에 연결되어 있지 않습니다. 앱을 등록한 다음 터미널에서 `solstone journal importer --connect oura` 명령을 실행하고 클라이언트 ID와 클라이언트 보안 비밀번호를 붙여넣으세요. 방법: { $how }

journal.cli.importer.oura.app.prompt.client.id = 클라이언트 ID:

journal.cli.importer.oura.app.prompt.client.secret = 클라이언트 보안 비밀번호:

journal.cli.importer.oura.app.prompt.intro = 이 저널은 아직 Oura에 등록한 앱에 연결되어 있지 않습니다. 앱을 연결하려면:

journal.cli.importer.oura.app.prompt.note = 이 정보는 이 저널의 설정에 보관되며 Oura에 연결하는 데만 사용됩니다. Oura가 승인할 때까지 아무것도 저장되지 않습니다. 방법: { $how }

journal.cli.importer.oura.app.prompt.step1 = { $indent }1. https://developer.ouraring.com 사이트에서 로그인하고 앱을 만드세요

journal.cli.importer.oura.app.prompt.step2 = { $indent }2. 리디렉션 URI로 http://localhost:8765/callback 주소를 추가하세요

journal.cli.importer.oura.app.prompt.step3 = { $indent }3. 앱의 클라이언트 ID와 클라이언트 보안 비밀번호를 아래에 붙여넣으세요

journal.cli.importer.oura.connect.failed.browser = 여기에서 브라우저를 열지 못했습니다. 원격 세션이 아니라 저널이 있는 컴퓨터에서 실행하세요.

journal.cli.importer.oura.connect.failed.callback = Oura 로그인은 이 컴퓨터의 포트 8765로 돌아오는데, 다른 프로그램이 이 포트를 사용하고 있습니다. 그 프로그램을 닫고 다시 실행하세요.

journal.cli.importer.oura.connect.failed.declined = Oura가 연결되지 않아 아무것도 저장하지 않았습니다.

journal.cli.importer.oura.connect.failed.exchange = Oura가 연결을 수락하지 않아 아무것도 저장하지 않았습니다. Oura의 앱 페이지에서 클라이언트 보안 비밀번호를 확인한 다음 다시 실행하세요.

journal.cli.importer.oura.connect.failed.timeout = Oura 로그인이 5분 안에 완료되지 않아 아무것도 저장하지 않았습니다. 다시 시도하려면 한 번 더 실행하세요.

journal.cli.importer.plaud.begin.invalid.redirect = 잘못된 Plaud 콜백 리디렉션 URI

journal.cli.importer.plaud.begin.loopback.bind = 로컬 콜백 수신기를 바인딩하지 못했습니다

journal.cli.importer.plaud.begin.random.failed = 로그인 식별자를 생성하지 못했습니다

journal.cli.importer.plaud.connect.detail.busy = 다른 로그인 또는 동기화가 이미 실행 중입니다

journal.cli.importer.plaud.connect.detail.callback.invalid = 로그인 주소가 잘못되었습니다

journal.cli.importer.plaud.connect.detail.cancelled = 로그인이 취소되었습니다

journal.cli.importer.plaud.connect.detail.denied = 로그인이 승인되지 않았습니다

journal.cli.importer.plaud.connect.detail.exchange.failed = 로그인을 완료하지 못했습니다

journal.cli.importer.plaud.connect.detail.expired = 로그인 시도 시간이 초과되었습니다

journal.cli.importer.plaud.connect.detail.storage = 이 저널에 로그인 정보를 저장하지 못했습니다

journal.cli.importer.plaud.connect.done = { $provider } 연결이 완료되었으며, 로그인 정보는 이 저널에 저장되었습니다.

journal.cli.importer.plaud.connect.done.account = { $provider } 서비스에 { $account } 계정으로 연결되었으며, 로그인 정보는 이 저널에 저장되었습니다.

journal.cli.importer.plaud.connect.failed = { $provider } 서비스에 연결하지 못했습니다: { $detail }

journal.cli.importer.plaud.connect.next = 지금 녹음 파일을 가져오려면 { $command } 명령을 실행하고, 매시간 동기화하려면 설정에서 켜세요.

journal.cli.importer.plaud.connect.open = { $provider } 로그인을 하려면 이 링크를 여세요:

journal.cli.importer.plaud.connect.retry.url = { $provider } 로그인 주소가 아닙니다. 브라우저 주소 표시줄의 전체 주소를 붙여넣거나 브라우저에서 완료하세요.

journal.cli.importer.plaud.connect.waiting = { $provider } 로그인이 완료되기를 기다리고 있습니다. 브라우저가 다른 기기에 있으면 브라우저 주소 표시줄의 최종 주소를 붙여넣고 Enter 키를 누르세요:

journal.cli.importer.plaud.failure.audio.not.ready = 오디오 다운로드 링크가 아직 준비되지 않았습니다. 다음 동기화 때 다시 시도합니다

journal.cli.importer.plaud.failure.catalogue = 목록 요청 실패

journal.cli.importer.plaud.failure.download = 다운로드 실패

journal.cli.importer.plaud.failure.manifest = 가져오기 대조 실패

journal.cli.importer.plaud.failure.pipeline = 가져오기 실패

journal.cli.importer.plaud.failure.temporary.url = 다운로드 URL을 받지 못했습니다

journal.cli.importer.plaud.failure.token.refused = 로그인이 만료되었거나 철회되었습니다. 설정에서 다시 로그인하세요

journal.cli.importer.plaud.preview.complete = Plaud 동기화 미리보기 완료: files={ $files }

journal.cli.importer.plaud.sync.busy = 내 저널이 이미 { $provider } 상태를 확인하고 있습니다. 끝나면 다시 시도하세요.

journal.cli.importer.plaud.sync.missing.credential = Plaud 자격 증명이 구성되지 않았습니다

journal.cli.importer.plaud.sync.operation = Plaud { $detail }

journal.cli.importer.plaud.sync.state.failed = Plaud 동기화 상태 처리 실패: { $message }

journal.cli.importer.preview.chatgpt = ChatGPT 내보내기 파일의 { $messages }

journal.cli.importer.preview.claude = Claude 채팅 내보내기 파일의 { $messages }

journal.cli.importer.preview.document.counts = { $documents }, { $pages }

journal.cli.importer.preview.document.none = 문서를 찾을 수 없습니다

journal.cli.importer.preview.document.unreadable = { $documents }, { $pages }. 읽을 수 없음 { $unreadable }개({ $failures })

journal.cli.importer.preview.gemini = Gemini 내보내기 파일의 { $messages }

journal.cli.importer.preview.ics.counts = { $events }, { $attendees }

journal.cli.importer.preview.ics.no.events = ICS 데이터에서 일정을 찾을 수 없습니다

journal.cli.importer.preview.ics.none = ICS 데이터를 찾을 수 없습니다

journal.cli.importer.preview.image.one = 이미지 1장({ $format }, { $width }×{ $height })

journal.cli.importer.registry.archive.error.and.record.failed = { $source } 가져오기 실패: { $error }. 시도를 저장하지 못했습니다: { $record_error }

journal.cli.importer.registry.archive.missing.facts = { $source } 가져오기 실패: { $attempt } 시도의 정보가 없습니다

journal.cli.importer.registry.archive.missing.provenance = { $source } 가져오기 실패: { $attempt } 시도의 출처 정보가 없습니다

journal.cli.importer.registry.archive.record.attempt.failed = { $source } 가져오기 실패: 시도를 저장하지 못했습니다: { $error }

journal.cli.importer.registry.archive.record.completed.failed = { $source } 가져오기 실패: 완료된 시도를 저장하지 못했습니다: { $error }

journal.cli.importer.registry.archive.record.merge.failed = { $source } 가져오기 실패: 합치기 결과를 저장하지 못했습니다: { $error }

journal.cli.importer.registry.attempt.superseded = { $source } 가져오기 실패: { $import_id }:{ $generation } 시도가 새 시도로 대체되었습니다

journal.cli.importer.registry.evernote.attachments.failed = Evernote 가져오기에 실패했습니다. { $error }

journal.cli.importer.registry.found.nothing = { $source } 가져오기 실패: 가져올 항목을 찾지 못했습니다

journal.cli.importer.registry.gemini.folder.unreadable = Gemini 가져오기에 실패했습니다. 저장된 내보내기 폴더를 읽지 못했습니다.

journal.cli.importer.registry.originals.choice.unreadable = 원본 보관 선택을 읽지 못했습니다. 다시 시도하려면 가져오기를 다시 여세요.

journal.cli.importer.registry.originals.cleanup.failed = 내 저널에 저장했습니다. 남은 사본을 제거하지 못했습니다.

journal.cli.importer.registry.originals.keep.failed = 원본의 사본을 보관하지 못했습니다. 다시 시도하세요.

journal.cli.importer.registry.preview.failed = 가져오기 미리보기 실패: { $error }

journal.cli.importer.registry.strava.discard.failed = 준비된 Strava 다운로드 파일을 제거하지 못했습니다: { $error }

journal.cli.importer.registry.strava.filing.failed = { $source } 가져오기 실패: 운동을 정리하지 못했습니다: { $error }

journal.cli.importer.registry.strava.release.failed = 잘못된 시각에 놓인 운동을 제거하지 못했습니다

journal.cli.importer.registry.summary.image = 이미지 1장 가져옴

journal.cli.importer.registry.summary.pdf = { $documents } 가져옴

journal.cli.importer.registry.unconfirmed = { $source } 가져오기를 내 저널에 저장했지만, 항목을 검색할 준비가 되었는지 확인하지 못했습니다. 다시 실행하세요

journal.cli.importer.size.listed.moves = { $quantity ->
   *[other] 활동 화면에 이미 있는 운동 { $count }회를 { $from }에서 이 가져오기의 패싯으로 옮기게 됩니다
}

journal.cli.importer.size.recordings.across = { $days }에 걸친 { $recordings }

journal.cli.importer.size.skipped = { $count }개 건너뜀

journal.cli.importer.skipped.already = 가져오기 건너뜀: 이 파일은 이미 가져왔습니다. 다시 가져오려면 --force 플래그를 사용하세요

journal.cli.importer.skipped.confirm.date = 가져오기 건너뜀: 파일의 날짜를 확인해야 합니다. --timestamp 또는 --auto 플래그로 다시 실행하세요

journal.cli.importer.skipped.no.date = 가져오기 건너뜀: 파일에서 날짜를 읽지 못했습니다. --timestamp YYYYMMDD_HHMMSS 플래그로 날짜를 지정하세요

journal.cli.importer.source.archive.already.present = { $source } 가져오기에서 아무것도 합치지 않았습니다: 압축 파일의 내용이 이미 있습니다

journal.cli.importer.source.archive.complete = { $source } 가져오기 완료: segments_copied={ $segments_copied } imports_copied={ $imports_copied } entities_created={ $entities_created } entities_merged={ $entities_merged } facets_created={ $facets_created } facets_merged={ $facets_merged }

journal.cli.importer.source.archive.incomplete = { $source } 가져오기 미완료: { $detail }

journal.cli.importer.source.complete = { $source } 가져오기 완료: entries_written={ $entries } files_created={ $files } errors={ $errors } summary={ $summary }

journal.cli.importer.source.failed = { $source } 가져오기 실패: { $detail }

journal.cli.importer.source.preview = { $source } 미리보기: date_range={ $start }..{ $end } items={ $items } entities={ $entities } summary={ $summary }

journal.cli.importer.summary.archive = 저널 내보내기 파일: { $days }, { $entities }, { $facets } ({ $warnings })

journal.cli.importer.summary.conversations = { $days }에 걸친 { $conversations }에서 { $messages } 가져옴

journal.cli.importer.summary.document = { $documents } 가져옴: { $days }, { $segments }

journal.cli.importer.summary.ics.base = { $days }에 걸친 { $events } 가져옴

journal.cli.importer.summary.ics.over.limit = ; 가져오기 한 번에 표시하는 날짜 { $limit }개를 넘어 해당 날짜에 표시되지 않은 일정 { $count }개

journal.cli.importer.summary.ics.reason.invalid = 읽을 수 없음 { $count }개

journal.cli.importer.summary.ics.reason.no.change = 변경 시각 없음 { $count }개

journal.cli.importer.summary.ics.reason.unknown.zone = 알 수 없는 시간대 { $count }개

journal.cli.importer.summary.ics.skipped = ; 해당 날짜에 표시되지 않은 일정 { $skipped }개({ $reasons })

journal.cli.importer.summary.ics.truncated.series = { $quantity ->
   *[other] ; 마지막 날짜 { $limit }개만 표시된 반복 일정 { $count }개
}

journal.cli.importer.summary.ics.unexpandable.series = { $quantity ->
   *[other] ; 첫 날짜만 표시된 반복 일정 { $count }개
}

journal.cli.importer.summary.image.none = 읽을 수 있는 이미지를 찾지 못했습니다

journal.cli.importer.sync.available = 사용할 수 있는 백엔드: { $backends }

journal.cli.importer.sync.complete = { $backend } 동기화 완료: saved={ $saved } errors={ $errors }

journal.cli.importer.sync.unknown.backend = 알 수 없는 동기화 백엔드: { $backend }

journal.cli.importer.telegram.actions = 누군가 그룹에 참여했다는 알림처럼 제외한 Telegram 안내: { $value }

journal.cli.importer.telegram.edits = 같은 메시지의 문구가 서로 다르면 내 저널이 두 버전을 모두 보관합니다.

journal.cli.importer.telegram.extra = 내 저널이 인식하지 못한 기타 세부 정보: { $value }

journal.cli.importer.telegram.format = Telegram Desktop에서 채팅을 JSON으로 내보내세요. result.json 파일을 선택하거나, 사진을 포함하려면 내보내기 폴더를 ZIP으로 압축해 그 ZIP을 선택하세요.

journal.cli.importer.telegram.limits = Telegram은 비밀 채팅을 제외합니다. 일부 그룹과 채널에는 내 메시지만 있을 수 있습니다.

journal.cli.importer.telegram.local = 시간대가 없어 내 저널의 시간대로 날짜를 정한 메시지: { $value }

journal.cli.importer.telegram.loose = 사진을 포함하려면 result.json 파일이 있는 폴더를 ZIP으로 압축해 그 ZIP을 선택하세요.

journal.cli.importer.telegram.media = 제외한 동영상, 음성 메시지, 스티커와 기타 파일: { $value }

journal.cli.importer.telegram.missingowner = 이 파일에는 본인으로 선택할 수 있는 보낸 사람이 없습니다. 계정 정보를 포함해 채팅을 내보내 보세요.

journal.cli.importer.telegram.omitted = 선택에 따라 제외한 사진: { $value }

journal.cli.importer.telegram.oneside = 파일에 내 메시지만 있는 그룹과 채널: { $value }

journal.cli.importer.telegram.other = 제외한 다른 섹션과 파일: { $value }

journal.cli.importer.telegram.outside = 가져오는 기간 밖의 메시지: { $value }

journal.cli.importer.telegram.pictures = 이 채팅에서 작은 사진 사본 가져오기

journal.cli.importer.telegram.reach = Telegram 채팅을 얼마나 이전까지 가져올지

journal.cli.importer.telegram.reactions = 반응이 텍스트에 표시되지 않을 메시지: { $value }

journal.cli.importer.telegram.unread = 내 저널이 읽지 못한 채팅 또는 메시지: { $value }

journal.cli.importer.telegram.unwritten = 이 파일이나 이전 가져오기에 내가 보낸 메시지가 없어 제외한 채팅: { $value }

journal.cli.importer.text.failed = 텍스트 가져오기 실패: { $error }

journal.cli.importer.text.unconfirmed = 텍스트 가져오기를 내 저널에 저장했지만, 항목을 검색할 준비가 되었는지 확인하지 못했습니다. 다시 실행하세요

journal.cli.importer.tiktok.activity = 추가할 댓글과 링크: { $value }

journal.cli.importer.tiktok.chats = 제외한 TikTok 채팅: { $value }

journal.cli.importer.tiktok.comment = 내 댓글

journal.cli.importer.tiktok.favorites = 즐겨찾기 링크 가져오기: { $value }

journal.cli.importer.tiktok.fields = 내 저널이 제외한 필드: { $value }

journal.cli.importer.tiktok.files = 사진과 동영상이 있으면 이를 포함해 제외한 기타 파일: { $value }

journal.cli.importer.tiktok.json = TikTok의 JSON 파일 또는 그 파일이 있는 ZIP을 선택하세요. 텍스트 파일을 받았다면 TikTok에 데이터를 다시 요청하고 JSON을 선택하세요.

journal.cli.importer.tiktok.liked = 좋아요 표시한 동영상

journal.cli.importer.tiktok.likes = 좋아요 표시한 동영상의 링크 가져오기: { $value }

journal.cli.importer.tiktok.newchats = 추가할 메시지가 있는 TikTok 채팅: { $value }

journal.cli.importer.tiktok.outside = 오늘 이후라서 제외한 항목: { $value }

journal.cli.importer.tiktok.post = 게시한 동영상

journal.cli.importer.tiktok.reach = TikTok 채팅을 얼마나 이전까지 가져올지

journal.cli.importer.tiktok.saved = 즐겨찾기

journal.cli.importer.tiktok.sections = 내 저널이 제외한 섹션: { $value }

journal.cli.importer.tiktok.several = 이 ZIP에는 TikTok 내보내기가 2개 이상 있습니다. 한 번에 JSON 파일 하나만 선택하세요.

journal.cli.importer.tiktok.unreadable = 내 저널이 읽지 못한 항목: { $value }

journal.cli.importer.tiktok.watch = 시청 기록 가져오기: { $value }

journal.cli.importer.tiktok.watched = 시청한 동영상

journal.cli.importer.tiktok.zone = 일부 시각에 시간대가 없습니다. 내 저널은 그런 시각을 UTC로 처리하므로 일부 항목은 다른 날에 들어갈 수 있습니다.

journal.cli.importer.timestamp.confirm = 감지된 타임스탬프 { $timestamp }. --timestamp { $timestamp } 또는 --auto 플래그로 다시 실행하세요

journal.cli.importer.whatsapp.dates = 이 채팅에서 날짜는 어떤 형식으로 쓰여 있습니까?

journal.cli.importer.whatsapp.held = 이 채팅을 전에 내 저널로 가져온 적이 있습니까? { $value }

journal.cli.importer.whatsapp.invalid = WhatsApp에서 텍스트 파일로 내보낸 채팅 하나 또는 채팅이 하나 있는 ZIP을 선택하세요.

journal.cli.importer.whatsapp.legacy = 텍스트로 가져온 채팅과 같은 채팅입니까? 그렇다면 일치하는 메시지는 원래 보낸 시각 없이 지금 위치에 그대로 남습니다.

journal.cli.importer.whatsapp.mixed = 일부 날짜는 일이 먼저 나오고, 일부는 월이 먼저 나옵니다. 모든 날짜에 적용할 순서를 하나 선택하세요. 날짜가 그 순서에 맞지 않는 메시지는 제외됩니다.

journal.cli.importer.whatsapp.notices = 제외한 채팅 안내: { $value }

journal.cli.importer.whatsapp.omitted = 내보내기 파일에 미디어가 없는 메시지: { $value }

journal.cli.importer.whatsapp.partial = 이 파일에 있는 메시지만 가져올 수 있습니다. 이전 메시지는 없을 수 있습니다.

journal.cli.importer.whatsapp.photos = 이 채팅에 포함한 사진: { $value }

journal.cli.importer.whatsapp.skipped = 선택한 기간 밖이거나 오늘 이후인 메시지: { $value }

journal.cli.importer.whatsapp.untimed = 원래 보낸 시각 없이 이미 내 저널에 있는 메시지: { $value }

journal.cli.importer.whatsapp.who = 이 채팅에서 어느 것이 내 이름입니까?

journal.cli.importer.whatsapp.zone = 이 파일에는 시간대가 없습니다. 내 저널은 { $value } 시간대를 사용합니다.

journal.cli.setup.after.logout.keeps.running = 로그아웃한 뒤에도 내 저널은 계속 실행되며, 이 컴퓨터가 시작될 때 함께 시작됩니다. 이를 위해 초기 설정에서 이 컴퓨터 계정의 lingering 설정을 켰으므로, solstone 앱을 포함한 다른 백그라운드 서비스도 계속 실행됩니다. lingering 설정을 끄려면: { $command }

journal.cli.setup.after.logout.stops = 이 컴퓨터에서 로그아웃하면 내 저널이 중지되며, 다시 시작한 뒤에는 로그인할 때까지 꺼져 있습니다. 계속 실행하려면: { $command }

journal.cli.setup.clean.changed.during.service = 서비스를 제거하는 동안 설치가 변경되었습니다

journal.cli.setup.clean.child.exited = 서비스 제거 작업 종료됨(종료 코드 { $code })

journal.cli.setup.clean.child.exited.detail = 서비스 제거 작업 종료됨(종료 코드 { $code }): { $detail }

journal.cli.setup.clean.child.timed.out = 서비스 제거 작업 종료됨(종료 코드 { $code }, 시간 초과)

journal.cli.setup.clean.child.timed.out.detail = 서비스 제거 작업 종료됨(종료 코드 { $code }, 시간 초과): { $detail }

journal.cli.setup.clean.config.invalid.toml = 구성이 올바른 TOML 형식이 아닙니다

journal.cli.setup.clean.config.io = 구성을 읽지 못했습니다: { $error }

journal.cli.setup.clean.config.missing.journal = 구성에 journal 키가 없습니다

journal.cli.setup.clean.config.not.absolute = 구성의 저널 경로가 절대 경로가 아닙니다

journal.cli.setup.clean.config.not.string = 구성의 journal 값이 문자열이 아닙니다

journal.cli.setup.clean.confirm.keep.header = 제거하지 않는 항목:

journal.cli.setup.clean.confirm.keep.journal = { $indent }- 내 저널: { $path }

journal.cli.setup.clean.confirm.keep.macos.app = { $indent }- /Applications/solstone.app

journal.cli.setup.clean.confirm.keep.macos.permissions = { $indent }- macos 마이크 또는 화면 기록 권한

journal.cli.setup.clean.confirm.keep.macos.support = { $indent }- ~/Library/Application Support/solstone/, 위에서 제거 예정으로 표시된 항목은 제외

journal.cli.setup.clean.confirm.keep.python = { $indent }- 남아 있는 pip, uv 또는 pipx 저널 설치

journal.cli.setup.clean.confirm.marker.absent = 없음

journal.cli.setup.clean.confirm.header.remove = { $command } 명령은 아래에서 [{ $remove_marker }] 표시가 있는 항목을 제거하고 [{ $keep_marker }] 표시가 있는 항목은 유지할 예정입니다.

journal.cli.setup.clean.confirm.note.remove = 내 저널 자체는 그대로 유지됩니다. 한 단계라도 실패하면 정리가 중지되고 이후 단계는 건너뜁니다.

journal.cli.setup.clean.confirm.header.none = { $command } 명령이 이 설치에서 제거할 항목을 찾지 못했습니다. 아래 항목은 모두 이미 없거나 [{ $keep_marker }] 표시가 있습니다.

journal.cli.setup.clean.confirm.note.none = 내 저널 자체는 그대로 유지됩니다. 한 단계라도 실패하면 정리가 중지되고 이후 단계는 건너뜁니다. 모든 단계가 성공하면 이 설치는 제거된 것으로 표시됩니다.

journal.cli.setup.clean.confirm.marker.remove = 제거

journal.cli.setup.clean.confirm.marker.keep = 유지

journal.cli.setup.clean.confirm.row = { $indent }{ $marker } { $label }: { $target }

journal.cli.setup.clean.confirm.row.detail = { $indent }{ $marker } { $label }: { $target } ({ $detail })

journal.cli.setup.clean.confirm.label.service = 백그라운드 서비스

journal.cli.setup.clean.confirm.label.update.timer = 자동 업데이트 타이머

journal.cli.setup.clean.confirm.label.update.service = 자동 업데이트 서비스

journal.cli.setup.clean.confirm.label.windows.task = 예약된 작업

journal.cli.setup.clean.confirm.label.windows.resume.entry = 로그인 후 재개 항목

journal.cli.setup.clean.confirm.label.windows.task.xml = 백그라운드 작업 정의

journal.cli.setup.clean.confirm.label.windows.update.receipt = 업데이트 확인 기록

journal.cli.setup.clean.confirm.label.windows.resume.script = 로그인 후 재개 스크립트

journal.cli.setup.clean.confirm.label.windows.app.settings = 저널 앱 설정

journal.cli.setup.clean.confirm.label.windows.app.settings.temp = 저널 앱 임시 설정

journal.cli.setup.clean.confirm.label.windows.app.icon = 저널 앱 아이콘

journal.cli.setup.clean.confirm.label.windows.app.window = 저널 앱 창 데이터

journal.cli.setup.clean.confirm.label.launcher = 명령 실행 프로그램

journal.cli.setup.clean.confirm.label.launcher.older = 이전 명령 실행 프로그램

journal.cli.setup.clean.confirm.label.config = 구성

journal.cli.setup.clean.confirm.label.skills.state = 스킬 상태

journal.cli.setup.clean.confirm.label.skills.lock = 스킬 잠금 파일

journal.cli.setup.clean.confirm.label.setup.state = 저널 초기 설정 상태

journal.cli.setup.clean.confirm.label.rclone.cache = { $tool } 캐시

journal.cli.setup.clean.confirm.label.package.receipt = 패키지 설치 확인 기록

journal.cli.setup.clean.confirm.label.setup.backups = 초기 설정의 실행 프로그램 백업

journal.cli.setup.clean.confirm.label.agent.skill = 에이전트 스킬

journal.cli.setup.clean.confirm.target.windows.task = windows 백그라운드 작업

journal.cli.setup.clean.confirm.detail.service.linux = 서비스 중지 및 비활성화

journal.cli.setup.clean.confirm.detail.service.macos = 서비스가 로드되어 있으면 내리고 plist 파일 제거

journal.cli.setup.clean.confirm.detail.service.check = 실행 중인 서비스가 있는지 확인하고 중지

journal.cli.setup.clean.confirm.detail.updates.off = 자동 업데이트 끄기

journal.cli.setup.clean.confirm.detail.windows.task = 작업 중지 및 삭제

journal.cli.setup.clean.confirm.detail.clear.if.present = 있으면 지우기

journal.cli.setup.clean.confirm.reason.journal = 내 저널의 일부

journal.cli.setup.clean.confirm.reason.other.install = 다른 설치에서 아직 사용 중

journal.cli.setup.clean.confirm.reason.other.install.unknown = 다른 설치를 확인하지 못함

journal.cli.setup.clean.confirm.reason.mismatch = 설치 확인 결과가 일치하지 않음

journal.cli.setup.clean.confirm.reason.service.step.skipped = 백그라운드 서비스와 함께 건너뜀

journal.cli.setup.clean.confirm.reason.launcher.other = 이 설치의 실행 프로그램이 아님

journal.cli.setup.clean.confirm.reason.launcher.step.skipped = 명령 실행 프로그램과 함께 건너뜀

journal.cli.setup.clean.confirm.reason.worktree = git 작업 트리에서는 건너뜀

journal.cli.setup.clean.confirm.reason.skill.modified = 이 설치의 스킬과 다름

journal.cli.setup.clean.confirm.reason.skill.other = 이 설치의 스킬이 아님

journal.cli.setup.clean.confirm.reason.unverified = 이 항목을 확인하지 못함. 단계가 실패할 수 있음

journal.cli.setup.clean.confirm.reason.not.folder = 일반 폴더가 아님

journal.cli.setup.clean.confirm.reason.not.file = 여기에는 파일이 있어야 함

journal.cli.setup.clean.confirm.service.unavailable = { $indent }서비스 위치를 사용할 수 없음: { $error }

journal.cli.setup.clean.journal.line = 저널: { $path }

journal.cli.setup.clean.no.binding = 완전 제거 작업 거부됨: 넘겨받은 설치 식별 정보가 없습니다

journal.cli.setup.clean.no.owned.path = 설치 소유 경로 없음

journal.cli.setup.clean.outcome.already.complete = 완전 제거 작업이 이미 완료되었습니다

journal.cli.setup.clean.outcome.cancelled = 취소됨

journal.cli.setup.clean.outcome.complete = 완전 제거 작업 완료: 제거 { $removed }개, 이미 없음 { $already_absent }개, 보존 { $preserved }개, 건너뜀 { $skipped }개, 실패 { $failed }개

journal.cli.setup.clean.outcome.no.eligible = 제거할 수 있는 초기 설정 파일이 없습니다

journal.cli.setup.clean.outcome.not.tty = tty가 아닙니다. 대화형이 아닌 방식으로 진행하려면 --yes 플래그로 다시 실행하세요(취소됨)

journal.cli.setup.clean.outcome.service.unavailable = 서비스 위치를 사용할 수 없음: { $error }

journal.cli.setup.clean.outcome.stopped.failed = 완전 제거 작업이 실패한 단계에서 중지되었습니다

journal.cli.setup.clean.preflight.census.error = 설치 식별 정보 전체 집계를 읽을 수 없습니다: { $error }

journal.cli.setup.clean.preflight.census.unreadable = 설치 식별 정보 전체 집계를 읽을 수 없습니다

journal.cli.setup.clean.preflight.config.mismatch = 구성의 저널이 설치 식별 정보와 일치하지 않습니다

journal.cli.setup.clean.preflight.failed = 완전 제거 사전 점검 실패: { $error }

journal.cli.setup.clean.preflight.overlap = 식별 정보 저장소가 보호된 저널과 겹칩니다

journal.cli.setup.clean.preflight.prepared = 설치 식별 정보가 준비됨 상태입니다

journal.cli.setup.clean.readmit.failed = 서비스를 제거한 뒤 설치를 다시 통과시키지 못했습니다: { $error }

journal.cli.setup.clean.reason.manifest.preserved = 저널 매니페스트는 보존됩니다

journal.cli.setup.clean.reason.no.owned.path.known = 알려진 설치 소유 경로가 없습니다

journal.cli.setup.clean.reason.no.owned.path.platform = 이 플랫폼에는 설치 소유 경로가 없습니다

journal.cli.setup.clean.reason.preserved.mark = 보존됨: { $mark }

journal.cli.setup.clean.reason.preserved.non.dir = 디렉터리가 아닌 대상 보존됨

journal.cli.setup.clean.reason.preserved.symlink = 심볼릭 링크 보존됨

journal.cli.setup.clean.reason.service.guard.mismatch = 서비스 또는 래퍼의 보호 장치가 이 설치와 일치하지 않아 제거하지 않습니다

journal.cli.setup.clean.reason.skill.foreign = 심볼릭 링크 대상이 이 설치의 것이 아닙니다

journal.cli.setup.clean.reason.skill.preserved = 직접 만든 스킬 내용은 보존됩니다

journal.cli.setup.clean.reason.skipped.after.failure = 앞선 단계가 실패하여 이 단계를 실행하지 않았습니다

journal.cli.setup.clean.reason.wrapper.cross.repo = 별칭이 { $target } 경로를 가리키므로 제거하지 않습니다

journal.cli.setup.clean.reason.wrapper.dangling = 별칭이 끊어져 있어 제거하지 않습니다(대상 { $target } 없음)

journal.cli.setup.clean.reason.wrapper.foreign = 별칭이 관리되는 심볼릭 링크가 아니므로 제거하지 않습니다

journal.cli.setup.clean.reason.wrapper.guard.mismatch = 래퍼의 보호 장치가 이 설치와 일치하지 않아 제거하지 않습니다

journal.cli.setup.clean.reason.wrapper.unexpected = 예기치 않은 별칭 상태: { $state }

journal.cli.setup.clean.reason.wrapper.unknown = 알 수 없음

journal.cli.setup.clean.reason.wrapper.worktree = git 작업 트리에서는 실행을 거부합니다

journal.cli.setup.clean.refusal.incompatible = --clean-uninstall 플래그는 { $flags } 플래그와 함께 사용할 수 없습니다

journal.cli.setup.clean.refusal.jsonl = 이 버전에서는 --clean-uninstall 플래그에 JSONL 출력을 지원하지 않습니다.

journal.cli.setup.clean.refused = 완전 제거 작업 거부됨: { $reason }

journal.cli.setup.clean.step.running = [단계 { $step }/{ $total }] { $name } 제거 실행 중...

journal.cli.setup.error.home.dir = 초기 설정에서 홈 디렉터리를 확인하지 못했습니다

journal.cli.setup.error.refused.before.mutation = solstone journal setup: 변경 전에 거부됨: { $error }

journal.cli.setup.error.sign.in.windows.only = solstone journal setup: --initial-start-at-sign-in 플래그는 Windows에서만 사용할 수 있습니다

journal.cli.setup.host.journal.binding.changed = 저널 연결 정보가 변경되었습니다

journal.cli.setup.host.packaged.speech.unavailable = 패키지에 포함된 음성 인식 증빙을 사용할 수 없습니다

journal.cli.setup.identity.adopted.no.marker = 넘겨받은 레코드에 넘겨받은 표시가 없습니다

journal.cli.setup.identity.changed.retry = 저널 폴더를 변경하는 동안 설치가 변경되었습니다. 다시 시도하세요

journal.cli.setup.identity.executable.unavailable = 현재 실행 파일을 사용할 수 없습니다

journal.cli.setup.identity.finish.recovery.first = 저널 폴더를 변경하기 전에 초기 설정 또는 복구를 완료하세요

journal.cli.setup.identity.finish.setup.first = 저널 폴더를 변경하기 전에 저널 초기 설정을 완료하세요

journal.cli.setup.identity.foreign.artifacts = 기존 래퍼 또는 서비스 결과물이 다른 설치에 연결되어 있습니다

journal.cli.setup.identity.generation.decimal = 세대가 표준 십진수가 아닙니다

journal.cli.setup.identity.generation.nonzero = 세대는 0이 아니어야 합니다

journal.cli.setup.identity.generation.overflow = 세대 값 넘침

journal.cli.setup.identity.generation.range = 세대가 범위를 벗어났습니다

journal.cli.setup.identity.guard.duplicate = 중복된 식별 정보 보호 필드: { $field }

journal.cli.setup.identity.guard.incomplete = 결과물의 보호 장치가 완전히 일치하는 식별 정보가 아닙니다

journal.cli.setup.identity.guard.invalid = 잘못된 식별 정보 보호 필드: { $field }

journal.cli.setup.identity.guard.mismatch = 결과물의 보호 장치가 식별 정보와 일치하지 않습니다

journal.cli.setup.identity.guard.missing = 식별 정보 보호 필드가 완전하지 않습니다

journal.cli.setup.identity.guard.root.mismatch = 결과물의 보호 장치가 통과된 루트와 일치하지 않습니다

journal.cli.setup.identity.guarded.no.record = 기존 래퍼 또는 서비스 결과물에 보호 장치가 있지만, 식별 정보 저장소에 일치하는 설치 기록이 없습니다

journal.cli.setup.identity.home.unset = HOME 변수가 설정되어 있지 않습니다

journal.cli.setup.identity.io.create.home = 초기 설정 홈 디렉터리를 만들지 못했습니다: { $error }

journal.cli.setup.identity.legacy.manifest.invalid = 이전 방식 매니페스트의 근거가 형식이 잘못되었거나 읽을 수 없습니다

journal.cli.setup.identity.legacy.needs.manifest = 이전 방식 결과물에는 제공자가 없는 올바른 schema-v1 매니페스트가 필요합니다

journal.cli.setup.identity.namespace.mismatch = 네임스페이스 레코드가 루트 네임스페이스와 일치하지 않습니다

journal.cli.setup.identity.no.bootstrap.evidence = 기존 결과물에 올바른 초기 구성 근거가 없습니다

journal.cli.setup.identity.not.found = 설치 식별 정보가 없습니다

journal.cli.setup.identity.owner.root.changed = 잠그는 동안 시스템 계정의 진입 심사 루트가 변경되었습니다

journal.cli.setup.identity.path.outside = PATH가 V2 설치 밖의 위치를 가리킵니다

journal.cli.setup.identity.prepared.uninstall = 준비된 식별 정보는 제거할 수 없습니다

journal.cli.setup.identity.provider.app.dir = 설치 제공자의 기준 경로에 애플리케이션 디렉터리가 없습니다

journal.cli.setup.identity.provider.parent = 설치 제공자의 기준 경로에 상위 디렉터리가 없습니다

journal.cli.setup.identity.record.stage.malformed = 레코드 준비 파일의 형식이 잘못되었습니다

journal.cli.setup.identity.record.stage.stale = 오래된 레코드 준비 파일이 이름과 일치하지 않습니다

journal.cli.setup.identity.root.unavailable = 설치 루트를 사용할 수 없습니다

journal.cli.setup.identity.tombstoned.no.marker = 삭제 표식이 있는 레코드에 넘겨받은 표시가 없습니다

journal.cli.setup.identity.uncertain.artifacts = 결과물의 연결 정보가 형식이 잘못되었거나 모호합니다

journal.cli.setup.identity.windows.path.odd = Windows 경로의 바이트 수가 홀수입니다

journal.cli.setup.identity.windows.platform.mismatch = 시스템 계정의 플랫폼이 이 Windows 빌드와 일치하지 않습니다

journal.cli.setup.identity.wrapper.journal.unsafe = 실제로 적용되는 저널 경로를 관리되는 래퍼에 안전하게 나타낼 수 없습니다

journal.cli.setup.narrate.artifacts.header = 결과물:

journal.cli.setup.narrate.artifacts.none = { $indent }없음

journal.cli.setup.narrate.close.finish.unix = 초기 설정 완료하기: solstone journal open /init

journal.cli.setup.narrate.close.finish.url = 초기 설정 완료하기: { $url }/init

journal.cli.setup.narrate.close.open.unix = 내 저널 열기: solstone journal open

journal.cli.setup.narrate.close.open.url = 내 저널 열기: { $url }

journal.cli.setup.narrate.close.skip.service.unix = 내 저널이 실행되면 다음 명령으로 여세요: solstone journal open

journal.cli.setup.narrate.close.skip.service.url = 내 저널이 실행되면 다음 주소에서 여세요: { $url }

journal.cli.setup.narrate.complete.counts = 전체 { $total }단계 중 { $skipped }단계는 이미 완료됨. { $ran }단계 실행함

journal.cli.setup.narrate.complete.installed = solstone이 설치되었습니다.

journal.cli.setup.narrate.complete.set.up = solstone 초기 설정이 완료되었습니다.

journal.cli.setup.narrate.model.recovery.direct = 모델 설치가 완료되지 않았습니다. { $journal } install-models --variant { $variant } 명령을 실행한 다음 { $journal } setup 명령을 실행하세요.

journal.cli.setup.narrate.model.recovery.installer = 모델 설치가 완료되지 않았습니다. { $journal } install-models --variant { $variant } 명령을 실행하세요.

journal.cli.setup.narrate.prior.clean.force = solstone journal setup 명령이 마지막으로 문제없이 실행된 때: { $completed_at }. 모든 단계를 다시 실행합니다(--force).

journal.cli.setup.narrate.prior.clean.verify = solstone journal setup 명령이 마지막으로 문제없이 실행된 때: { $completed_at }. 현재 상태를 확인합니다.

journal.cli.setup.narrate.prior.force.hint = 조건 없이 모든 단계를 다시 실행하려면 --force 플래그를 사용하세요.

journal.cli.setup.narrate.prior.incomplete.header = solstone journal setup 명령의 마지막 실행({ $started_at })에서 완료되지 않은 단계:

journal.cli.setup.narrate.prior.incomplete.hint = 다시 실행하면 상태를 확인하고 완료되지 않은 단계를 다시 실행합니다.

journal.cli.setup.narrate.prior.incomplete.item = { $indent }- { $name } (실패)

journal.cli.setup.narrate.sol.keeps.journal = 이 Mac에 있는 solstone이 이미 이 저널을 맡고 있으므로, 초기 설정에서 백그라운드 실행 프로그램을 설치하지 않았습니다.{ $line_break }이상한 점이 있으면 solstone journal doctor 명령을 실행하세요.

journal.cli.setup.narrate.step.failed = solstone journal setup: { $name } 실패: { $message }

journal.cli.setup.narrate.step.running = [단계 { $index }/{ $total }] { $name } 실행 중...

journal.cli.setup.narrate.step.running.command = [단계 { $index }/{ $total }] { $name } 실행 중: { $command }

journal.cli.setup.narrate.step.skipped = [단계 { $index }/{ $total }] { $name } 건너뜀: { $reason }

journal.cli.setup.parser.cwd = 현재 디렉터리를 확인하지 못했습니다: { $error }

journal.cli.setup.parser.path.empty = { $journal_flag } 값은 비워 둘 수 없습니다

journal.cli.setup.parser.path.encoding = { $journal_flag } 값을 확인하지 못했습니다: 경로가 { $encoding } 형식이 아닙니다

journal.cli.setup.parser.path.resolve = { $journal_flag } 값을 확인하지 못했습니다: { $error }

journal.cli.setup.parser.port = { $port_flag } 값은 { $range } 범위에 있어야 합니다(입력값: { $value })

journal.cli.setup.parser.sign.in.encoding = 인수 { $sign_in_flag }: { $on_value } 또는 { $off_value } 값이 필요합니다

journal.cli.setup.parser.sign.in.invalid = 인수 { $sign_in_flag }: 잘못된 선택: { $value } ({ $choices } 중에서 선택)

journal.cli.setup.parser.sign.in.repeated = 인수 { $sign_in_flag }: 두 번 이상 지정할 수 없습니다

journal.cli.setup.parser.timeout = 인수 { $timeout_flag }: 잘못된 정수 값

journal.cli.setup.parser.unknown = 인식할 수 없는 인수

journal.cli.setup.parser.variant = 인수 { $variant_flag }: 잘못된 선택: { $value } ({ $choices } 중에서 선택)

journal.cli.setup.path.added = PATH: ~/.local/bin 경로를 셸 PATH에 추가했습니다

journal.cli.setup.path.added.restart = PATH: ~/.local/bin 경로를 셸 PATH에 추가했습니다. 적용하려면 셸을 다시 시작하거나 'exec $SHELL -l' 명령을 실행하세요

journal.cli.setup.path.already = PATH: ~/.local/bin 경로가 이미 PATH에 있습니다

journal.cli.setup.path.manual = PATH: ~/.local/bin 경로를 PATH에 자동으로 추가하지 못했습니다. 다음 줄을 셸 rc 파일에 직접 추가하세요: export PATH="$HOME/.local/bin:$PATH"

journal.cli.setup.path.windows = Windows 패키지는 solstone 명령을 직접 제공합니다. POSIX PATH 래퍼는 설치하지 않았습니다.

journal.cli.setup.plan.brain = 이 컴퓨터가 로컬 모델을 실행할 수 있으면 로컬 제공업체 방식을 설정하고, 막는 것이 없으면 초기 구성할 예정

journal.cli.setup.plan.doctor = 실행할 예정: { $binary } journal doctor --readiness

journal.cli.setup.plan.heading.dry.run = 초기 설정 시험 실행:

journal.cli.setup.plan.heading.explain = 초기 설정 계획:

journal.cli.setup.plan.identity.admission = 식별 정보 진입 심사: 무언가를 변경하는 초기 설정 단계 전에 실행할 예정

journal.cli.setup.plan.install.models = 실행할 예정: { $binary } journal install-models --variant { $variant }

journal.cli.setup.plan.journal = { $indent }저널: { $path } ({ $source })

journal.cli.setup.plan.mode = { $indent }모드: { $mode }

journal.cli.setup.plan.model.download.default = { $indent }모델 다운로드: 초기 설정 시간 제한 없음(기본값)

journal.cli.setup.plan.port = { $indent }포트: { $value } ({ $source })

journal.cli.setup.plan.service = 저널 서비스를 설치하고 시작할 예정

journal.cli.setup.plan.skills.journal = 실행할 예정: { $binary } skills install --project { $journal } --agent all

journal.cli.setup.plan.skills.user = 실행할 예정: { $binary } skills install --agent all

journal.cli.setup.plan.source.checkout.false = { $indent }소스 체크아웃: False

journal.cli.setup.plan.source.checkout.true = { $indent }소스 체크아웃: True

journal.cli.setup.plan.step.header = [단계 { $index }/{ $total }] { $name }

journal.cli.setup.plan.step.timeout = { $indent }step_timeout_seconds: { $value } ({ $source })

journal.cli.setup.plan.variant = { $indent }변형: { $value } ({ $source })

journal.cli.setup.plan.wrapper.unix = 관리되는 solstone 및 journal 래퍼를 같은 프로세스에서 준비할 예정

journal.cli.setup.plan.wrapper.windows = POSIX 래퍼 준비를 건너뛸 예정. Windows 패키지가 명령을 직접 제공합니다

journal.cli.setup.plan.write.config = 쓸 예정: { $path }

journal.cli.setup.prompt.existing.journal = { $path } 경로에 이미 저널 데이터가 있습니다. 계속하시겠습니까? [y/N]:

journal.cli.setup.prompt.proceed = 계속하시겠습니까? [y/N]:

journal.cli.setup.retarget.config.unreadable = 저장된 저널 설정을 읽지 못했습니다: { $error }

journal.cli.setup.retarget.rollback.failed = 초기 설정에 실패했으며, 이전에 저장된 저널 연결 정보를 복원하지 못했습니다: { $error }

journal.cli.setup.service.restart.exited = 서비스 다시 시작 작업 종료됨(종료 코드 { $code })

journal.cli.setup.warning.launcher.ownership = 경고: solstone 실행 프로그램이 어디에 속하는지 검사하지 못했습니다: { $error }

journal.cli.setup.warning.manifest = 경고: 초기 설정 매니페스트를 쓰지 못했습니다: { $error }

journal.cli.setup.warning.package.receipt = solstone journal setup: 경고: 패키지 확인 기록을 쓰지 못했습니다: { $error }

journal.cli.setup.wrapper.retired.note = 이전 버전의 명령줄 도구를 제거했습니다. 백업은 ~/.local/share/solstone/setup-backups 경로에 있습니다

journal.cli.setup.wrapper.skip.path = --skip-path 플래그를 선택했으므로 셸 로그인 파일을 변경하지 않았습니다

journal.cli.speakers.backfill.error.flags.mismatch = { $operation_id } 작업의 변경할 수 없는 지난 데이터 채우기 플래그가 일치하지 않습니다: 예상 commit={ $expected_commit } reattribute={ $expected_reattribute } accumulation={ $expected_accumulation }, 실제 commit={ $got_commit } reattribute={ $got_reattribute } accumulation={ $got_accumulation }

journal.cli.speakers.backfill.error.invalid.flags = 지난 데이터 채우기 플래그가 잘못되었습니다: { $detail }

journal.cli.speakers.backfill.error.journal.root = 저널 루트 진입 심사 실패: { $error }

journal.cli.speakers.backfill.error.ledger = 원장 작업 실패: { $error }

journal.cli.speakers.backfill.error.lock = 지난 데이터 채우기 실행 잠금 실패: { $error }

journal.cli.speakers.backfill.error.not.found = 지난 데이터 채우기 작업을 찾을 수 없습니다: { $id }

journal.cli.speakers.backfill.error.scan = 지난 데이터 채우기 스캔 실패: { $error }

journal.cli.speakers.owner.voice.error.identity.invalid = 설정된 소유자 신원이 통과되지 않았습니다

journal.cli.speakers.owner.voice.error.no.candidate = 사용할 수 있는 후보가 없습니다

journal.cli.speakers.owner.voice.error.no.saved.voice = 저장된 소유자 목소리가 없습니다

journal.cli.speakers.owner.voice.error.stale.candidate = 후보 버전 불일치 또는 오래된 세대

journal.cli.speakers.pool.error.centroid.width = 후보 모음의 중심점 너비 불일치

journal.cli.speakers.pool.error.lock = 후보 모음 잠금 실패: { $error }

journal.cli.speakers.pool.error.read = 후보 모음 읽기 실패: { $error }

journal.cli.speakers.pool.error.write = 후보 모음 쓰기 실패: { $error }

journal.cli.speakers.pool.refusal.days.unreadable = 목소리 목록 밀린 작업 처리 거부됨: 저널 날짜 목록을 만들지 못했습니다

journal.cli.speakers.pool.refusal.format.unsupported = 목소리 목록 밀린 작업 처리 거부됨: 목소리 목록이 이 버전에서 추가할 수 없는 형식입니다

journal.cli.speakers.pool.refusal.lock.timeout = 목소리 목록 밀린 작업 처리 거부됨: 목소리 목록 잠금 시간이 초과되었습니다

journal.cli.speakers.pool.refusal.lock.timeout.kept = 목소리 목록 밀린 작업 처리 거부됨: 목소리 목록 잠금 시간이 초과되었습니다. 추가된 내용은 유지됩니다

journal.cli.speakers.pool.refusal.pool.unreadable = 목소리 목록 밀린 작업 처리 거부됨: 목소리 목록을 읽지 못했습니다

journal.cli.speakers.pool.refusal.pool.write.failed = 목소리 목록 밀린 작업 처리 거부됨: 목소리 목록을 쓰지 못했습니다

journal.cli.speakers.pool.refusal.pool.write.failed.kept = 목소리 목록 밀린 작업 처리 거부됨: 목소리 목록을 쓰지 못했습니다. 추가된 내용은 유지됩니다

journal.cli.speakers.pool.refusal.progress.invalid = 목소리 목록 밀린 작업 처리 거부됨: 진행 상황 파일이 잘못되었습니다. 저널에서 awareness/speaker_candidates_backfill.json 파일을 제거하면 처리가 안전하게 처음부터 다시 시작됩니다

journal.cli.speakers.pool.refusal.progress.unreadable = 목소리 목록 밀린 작업 처리 거부됨: 진행 상황 파일을 읽지 못했습니다. 내 저널의 awareness 폴더를 읽을 수 있는지 확인하세요

journal.cli.speakers.pool.refusal.progress.write.failed = 목소리 목록 밀린 작업 처리 거부됨: 진행 상황 파일을 쓰지 못했습니다

journal.cli.speakers.pool.refusal.progress.write.failed.kept = 목소리 목록 밀린 작업 처리 거부됨: 진행 상황 파일을 쓰지 못했습니다. 추가된 내용은 유지됩니다

journal.cli.think.activity.blocked = 활동 차단됨

journal.cli.think.activity.body.data = 이 활동은 신체 데이터인 { $provider } 운동에서 온 것이므로 더 이상 아무것도 실행하지 않습니다.

journal.cli.think.activity.day.missing = 활동 날짜 파일이 없습니다: { $path }

journal.cli.think.activity.fingerprint.failed = 활동 입력의 지문을 만들 수 없습니다

journal.cli.think.activity.malformed = 패싯 선언의 형식이 잘못되었습니다. 수정한 다음 { $reactivate_flag } 플래그로 다시 시도하세요.

journal.cli.think.activity.missing = 대상 패싯이 없습니다. 선언을 복원한 다음 { $reactivate_flag } 플래그로 다시 시도하세요. 그렇지 않으면 원본 구간을 다시 분류하세요.

journal.cli.think.activity.muted.blocked = 대상 패싯이 일시 중지되어 있습니다. 일시 중지를 해제한 다음 차단된 활동을 { $reactivate_flag } 플래그로 다시 시도하세요.

journal.cli.think.activity.muted.retry = 대상 패싯이 일시 중지되어 있습니다. 끝나지 않은 활동 처리를 재개하려면 일시 중지를 해제하세요.

journal.cli.think.activity.owner.field.held = 소유자가 활동 결과물을 보류 중입니다

journal.cli.think.activity.pending = 활동 재시도 대기 중

journal.cli.think.activity.read.blocked = 패싯 선언을 읽지 못했습니다. 접근을 복원한 다음 차단된 활동을 { $reactivate_flag } 플래그로 다시 시도하세요.

journal.cli.think.activity.read.retry = 패싯 선언을 읽지 못했습니다. 끝나지 않은 활동은 자동으로 다시 시도합니다.

journal.cli.think.activity.record.missing = 이 분류에 해당하는 활동 레코드가 없습니다. 선언을 수정한 다음 원본 구간을 다시 처리하세요.

journal.cli.think.activity.repair.required = 복구 필요

journal.cli.think.activity.replaced = 대상 패싯이 교체되었습니다. 원본 구간을 다시 분류하세요. 이전 결과는 교체된 패싯에 적용할 수 없습니다.

journal.cli.think.activity.retry.identity = 활동 작업 식별 정보 불일치

journal.cli.think.activity.retry.kind = 활동 작업이 아님

journal.cli.think.activity.retry.muted = 활동의 패싯이 일시 중지되어 있습니다

journal.cli.think.activity.routing = 선언을 수정한 다음 이 원본 구간을 다시 처리하세요.

journal.cli.think.activity.row.missing = 활동 행이 없습니다: { $path }

journal.cli.think.activity.settled = { $facet }/{ $activity } 확정됨: 이 활동은 신체 데이터인 { $provider } 운동에서 온 것이므로 더 이상 아무것도 실행하지 않습니다.

journal.cli.think.activity.state = 활동 상태를 저장하지 못했습니다: { $error }

journal.cli.think.activity.state.segment = { $segment }: 활동 상태를 저장하지 못했습니다: { $error }

journal.cli.think.activity.work.malformed = 활동 작업의 형식이 잘못되었습니다: { $path }

journal.cli.think.activity.work.pending = 대기 중인 활동 작업: { $failures }

journal.cli.think.activity.work.running = 이전 활동 입력이 아직 실행 중입니다

journal.cli.think.activity.work.unreadable = 활동 작업 { $path } 파일을 읽을 수 없습니다: { $error }

journal.cli.think.activity.work.version = 지원하지 않는 활동 작업 버전

journal.cli.think.argument.integer = 인수 { $option }: 잘못된 정수 값

journal.cli.think.argument.unknown = 인식할 수 없는 인수: { $argument }

journal.cli.think.argument.value = 인수 { $option }: 인수 하나가 필요합니다

journal.cli.think.cancelled = 생각 취소됨

journal.cli.think.daily.blockers.more = { $names } 외 { $count }개

journal.cli.think.daily.incomplete = { $units ->
   *[other] { $blockers ->
       *[other] { $phase } (끝나지 않은 일일 작업 { $units }개, 남은 구간 차단 항목 { $blockers }개{ $details })
    }
}

journal.cli.think.daily.incomplete.record = { $phase } (끝나지 않은 일일 작업 { $units }개, 남은 구간 차단 항목 { $blockers }개{ $details })

journal.cli.think.daily.inputs.changed = 하루 전체를 처리하는 동안 원본 입력이 변경되었습니다

journal.cli.think.daily.location.packet = 일일 위치를 다시 사용하는 데 필요한 저장된 패킷이 없습니다

journal.cli.think.daily.location.read = 일일 위치를 읽지 못했습니다

journal.cli.think.daily.snapshot.changed = 준비하기 전에 일일 근거가 변경되었습니다

journal.cli.think.daily.snapshot.changed.after = 준비하는 동안 일일 근거 또는 규약이 변경되었습니다

journal.cli.think.daily.snapshot.freeze = 일일 입력을 준비하지 못했습니다: { $error }

journal.cli.think.daily.snapshot.parent = 처리 모듈 루트에 상위 디렉터리가 없습니다

journal.cli.think.daily.snapshot.removed = 준비하는 동안 일일 처리 모듈이 제거되었습니다

journal.cli.think.error = { $command }: { $message }

journal.cli.think.error.with.log = { $primary }; { $log }

journal.cli.think.health.day.invalid = 잘못된 날짜: { $day }. 예상 형식: { $date_format }

journal.cli.think.health.directory = { $path } 디렉터리를 읽을 수 없습니다: { $detail }

journal.cli.think.health.marker = 상태 표시 파일 오류: { $detail }

journal.cli.think.health.marker.atomic = 상태 표시 파일 반영 실패: { $error }

journal.cli.think.health.marker.fingerprint = 상태 표시 파일 지문 읽기 실패: { $detail }

journal.cli.think.health.marker.io = { $path } 경로의 상태 표시 파일 I/O 실패: { $error }

journal.cli.think.health.marker.lock = 상태 표시 파일 잠금 실패: { $error }

journal.cli.think.health.marker.malformed = 상태 표시 파일의 형식이 잘못되었습니다: { $path }

journal.cli.think.health.marker.stream = 스트림 상태 표시 파일의 형식이 잘못되었습니다

journal.cli.think.health.metadata = { $path } 파일의 메타데이터를 읽을 수 없습니다: { $detail }

journal.cli.think.health.progress.unreadable = 구간 진행 상황에 읽을 수 없는 레코드가 있습니다

journal.cli.think.health.read = 저널 I/O 오류: { $detail }

journal.cli.think.health.source = 상태 로그 소스 오류: { $detail }

journal.cli.think.help = usage: { $syntax }

journal.cli.think.host.sense.missing = 호스트가 제공하는 Sense 실행기를 사용할 수 없습니다

journal.cli.think.intent.gone = 데이터를 삭제하는 요청이 더 이상 대기 중이 아닙니다

journal.cli.think.log.activity.join = { $command }: 늦게 도착한 { $day }/{ $segment } 구간이 열려 있는 활동에 합쳐졌습니다

journal.cli.think.log.activity.no.advance = { $command }: { $day }/{ $segment } 구간은 실시간 활동 상태를 진행시키지 않습니다

journal.cli.think.log.activity.replay = { $command }: 늦게 도착한 { $day }/{ $segment } 구간을 해당 스트림의 날짜와 함께 다시 실행합니다

journal.cli.think.log.activity.turn = 차례 없이 { $stream } 스트림의 활동 상태를 진행합니다: { $error }

journal.cli.think.log.budget = 생각 결과가 운영 로그 레코드 한도를 초과합니다

journal.cli.think.log.cadence.read = 주기 상태를 불러오지 못했습니다: { $error }

journal.cli.think.log.cadence.set.aside = 주기 상태를 불러오지 못했습니다: 손상된 결과물을 따로 두었습니다

journal.cli.think.log.daily.search = 일일 생각 전에 검색 작업을 검사하지 못했습니다: { $error }

journal.cli.think.log.day.format = 날짜는 { $date_format } 형식이어야 합니다

journal.cli.think.log.day.local = 잘못된 현지 날짜

journal.cli.think.log.display.metadata = { $path } 파일의 표시용 메타데이터를 저장하지 못했습니다: { $error }

journal.cli.think.log.failed = 생각 실행 로그 { $path } 실패: { $detail }

journal.cli.think.log.failure.lock = 생각 실행 로그의 실패 잠금이 오염되었습니다

journal.cli.think.log.held.release = { $segment } 구간에서 보류된 { $name } 처리 모듈을 해제하지 못했습니다: { $error }

journal.cli.think.log.lock = 생각 실행 로그 잠금이 오염되었습니다

journal.cli.think.log.name.answers = 이름 답변: { $answers }개 변경됨, 활동 { $judged }개 다시 판단함, { $changed }개 변경됨, { $waiting }개 대기 중

journal.cli.think.log.provider = { $left ->
   *[other] 생각 제공업체를 사용할 수 없습니다. 구간 { $left }개가 다음 실행을 기다립니다
}

journal.cli.think.log.provider.record = 생각 제공업체를 사용할 수 없습니다. 구간 { $left }개가 다음 실행을 기다립니다

journal.cli.think.log.reconciliation = 재시도 대조 실패: { $error }

journal.cli.think.log.segment.turn = 차례 없이 { $day }/{ $segment } 구간의 생각을 실행합니다: { $error }

journal.cli.think.log.work.discovery = 작업 찾기: 전체 { $days }일 중 { $inspected }일 확인({ $elapsed } ms). 작업 { $handed }개의 순위를 정해 대기열로 보냄

journal.cli.think.markdown.entities = Sense 개체

journal.cli.think.markdown.entity = { $kind } — { $name } (role={ $role }, source={ $source }) — { $context }

journal.cli.think.markdown.object.both = { $frames ->
   *[other] { $photos ->
       *[other] { $class }: 화면 이미지 { $frames }장과 사진 { $photos }장
    }
}

journal.cli.think.markdown.object.both.maximum = { $frames ->
   *[other] { $photos ->
       *[other] { $class }: 화면 이미지 { $frames }장과 사진 { $photos }장, 한 번에 최대 { $most }개
    }
}

journal.cli.think.markdown.object.frames = { $frames ->
   *[other] { $class }: 화면 이미지 { $frames }장
}

journal.cli.think.markdown.object.frames.maximum = { $frames ->
   *[other] { $class }: 화면 이미지 { $frames }장, 한 번에 최대 { $most }개
}

journal.cli.think.markdown.object.photos = { $photos ->
   *[other] { $class }: 사진 { $photos }장
}

journal.cli.think.markdown.object.photos.maximum = { $photos ->
   *[other] { $class }: 사진 { $photos }장, 한 번에 최대 { $most }개
}

journal.cli.think.markdown.objects = 사물

journal.cli.think.markdown.partial.counts = 제외됨: { $details }

journal.cli.think.markdown.partial.input = 제외됨: 일부 입력이 들어가지 않았습니다. 이 결과는 입력의 일부를 바탕으로 작성되었습니다.

journal.cli.think.markdown.partial.story = 이 이야기와 함께 저장된 모든 것은 활동 전체가 아니라 활동의 일부를 바탕으로 작성되었습니다.

journal.cli.think.markdown.quotes = 인용

journal.cli.think.markdown.sense.entities = ### 개체

journal.cli.think.markdown.sense.facets = ### 패싯

journal.cli.think.markdown.sense.record = ## Sense: { $kind }

journal.cli.think.markdown.sense.speakers = **화자:** { $names }

journal.cli.think.markdown.speaker = 화자 { $number }

journal.cli.think.markdown.terminal.clock = { $clock } · 터미널

journal.cli.think.markdown.terminal.notice = 터미널에 표시된 텍스트입니다. 화면에 보였던 내용이며, 읽거나 입력하거나 한 행동을 뜻하지 않습니다. 비밀번호 및 기타 비밀 정보 가림 처리는 가능한 범위에서 수행되며, 화면 설명에서 제외한 내용은 이 텍스트에서 제거되지 않습니다.

journal.cli.think.markdown.topics = 주제

journal.cli.think.outcome.completed = { $command }: { $count }개 완료됨

journal.cli.think.outcome.failed = { $command }: { $count }개 실패

journal.cli.think.phase.daily.prerequisites = 일일 작업이 먼저 끝나야 할 구간 작업을 기다리고 있습니다

journal.cli.think.phase.exit = 종료 코드 { $code }

journal.cli.think.phase.segment.prerequisites = 먼저 끝나야 할 구간 작업이 변경되었습니다

journal.cli.think.plan.activity.count = 구간: { $segments }

journal.cli.think.plan.activity.empty = 활동 유형 '{ $kind }'에 해당하는 에이전트가 없습니다

journal.cli.think.plan.activity.heading = { $operation ->
    [refresh] 날짜 { $day } { $activity_flag } { $activity } { $facet_flag } { $facet } (다시 계산)
   *[ordinary] 날짜 { $day } { $activity_flag } { $activity } { $facet_flag } { $facet }
}

journal.cli.think.plan.activity.missing = 활동을 찾을 수 없습니다: { $day }, '{ $facet }' 패싯의 { $activity }

journal.cli.think.plan.activity.type = 유형: { $kind }

journal.cli.think.plan.cadence = 날짜 { $day }: 주기 에이전트

journal.cli.think.plan.cadence.fire = { $segments ->
   *[other] { $activities ->
       *[other] 실행      { $name }, 대상 범위: 구간 { $segments }개, 활동 { $activities }개
    }
}

journal.cli.think.plan.cadence.fire.record = 실행      { $name }, 대상 범위: 구간 { $segments }개, 활동 { $activities }개

journal.cli.think.plan.cadence.idle = 작업 없음 { $name }, 마지막 주기 실행 이후 새 작업 없음

journal.cli.think.plan.cadence.skip = 건너뜀    { $name }, 간격이 지나지 않음({ $seconds }초 < { $minutes }분)

journal.cli.think.plan.day = 날짜 { $day }

journal.cli.think.plan.day.refresh = 날짜 { $day } (다시 계산)

journal.cli.think.plan.day.segment = 날짜 { $day } 구간 { $segment }

journal.cli.think.plan.day.segment.refresh = 날짜 { $day } 구간 { $segment } (다시 계산)

journal.cli.think.plan.empty.cadence = 다음 예약에 해당하는 프롬프트 없음: { $cadence }

journal.cli.think.plan.empty.weekly = 다음 예약에 해당하는 프롬프트 없음: { $weekly }

journal.cli.think.plan.flush = 날짜 { $day } { $flush_flag } 구간 { $segment }

journal.cli.think.plan.flush.empty = 플러시할 수 있는 에이전트 없음

journal.cli.think.plan.flush.talent = { $kind ->
    [generate] 생성  { $name }
   *[agent] 에이전트  { $name }
}

journal.cli.think.plan.idle = 유휴 구간: 스텁만 쓰기({ $refresh_flag } 플래그가 있으면 제외)

journal.cli.think.plan.orchestrator = Sense 오케스트레이터(순차):

journal.cli.think.plan.post.indexer = 이후 단계: { $command }

journal.cli.think.plan.post.stats = 이후 단계: { $command }

journal.cli.think.plan.pre = 이전 단계: { $command } { $day } { $jobs_flag } { $jobs }

journal.cli.think.plan.priority = 우선순위 { $priority }:

journal.cli.think.plan.reprocess = { $count ->
   *[other] 날짜 { $day }: 구간 { $count }개 다시 처리
}

journal.cli.think.plan.reprocess.record = 날짜 { $day }: 구간 { $count }개 다시 처리

journal.cli.think.plan.schedule.empty = 다음 예약에 해당하는 프롬프트 없음: { $schedule }

journal.cli.think.plan.segment.row = [{ $index }/{ $total }] { $segment } ({ $start }-{ $end }) stream={ $stream }

journal.cli.think.plan.skip = 건너뜀 { $name }, 활동 없음: { $facets }

journal.cli.think.plan.state = 활동 상태 머신: 구간마다 업데이트

journal.cli.think.plan.step.entities = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (있음): 유휴 상태가 아니면 항상 실행
    [new] { $step }. { $name } ({ $kind }/{ $format }) (신규): 유휴 상태가 아니면 항상 실행
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): 유휴 상태가 아니면 항상 실행
}

journal.cli.think.plan.step.possible = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (있음): 음성 전사문이 있는 경우(구간 처리를 막지 않음)
    [new] { $step }. { $name } ({ $kind }/{ $format }) (신규): 음성 전사문이 있는 경우(구간 처리를 막지 않음)
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): 음성 전사문이 있는 경우(구간 처리를 막지 않음)
}

journal.cli.think.plan.step.screen = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (있음): { $recommend_screen_record } 조건인 경우
    [new] { $step }. { $name } ({ $kind }/{ $format }) (신규): { $recommend_screen_record } 조건인 경우
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): { $recommend_screen_record } 조건인 경우
}

journal.cli.think.plan.step.sense = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (있음): 필수
    [new] { $step }. { $name } ({ $kind }/{ $format }) (신규): 필수
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): 필수
}

journal.cli.think.plan.step.speaker.voices = { $presence ->
    [existing] { $step }. { $name } ({ $kind }/{ $format }) (있음): 오디오 임베딩이 있는 경우
    [new] { $step }. { $name } ({ $kind }/{ $format }) (신규): 오디오 임베딩이 있는 경우
   *[plain] { $step }. { $name } ({ $kind }/{ $format }): 오디오 임베딩이 있는 경우
}

journal.cli.think.plan.table.facet = { $row ->
    [generator_existing] 생성  { $name }/{ $facet } (있음)
    [generator_new] 생성  { $name }/{ $facet } (신규)
    [generator_plain] 생성  { $name }/{ $facet }
    [agent_existing] 에이전트  { $name }/{ $facet } (있음)
    [agent_new] 에이전트  { $name }/{ $facet } (신규)
   *[agent_plain] 에이전트  { $name }/{ $facet }
}

journal.cli.think.plan.table.talent = { $row ->
    [generator_existing] 생성  { $name } (있음)
    [generator_new] 생성  { $name } (신규)
    [generator_plain] 생성  { $name }
    [agent_existing] 에이전트  { $name } (있음)
    [agent_new] 에이전트  { $name } (신규)
   *[agent_plain] 에이전트  { $name }
}

journal.cli.think.plan.total = { $total ->
   *[other] 합계: 에이전트 { $total }개
}

journal.cli.think.plan.total.record = 합계: 에이전트 { $total }개

journal.cli.think.plan.weekly = 날짜 { $day }: 주간 에이전트

journal.cli.think.preflight.disk = 내 저널이 있는 디스크에 남은 공간이 없습니다({ $detail }). 해결 방법: 그 디스크의 공간을 확보한 다음 저널을 다시 시작하세요.

journal.cli.think.preflight.held = { $reason }: { $role_key }{ $role } { $pid_key }{ $pid } { $time_key }{ $started } { $generation_key }{ $generation } { $age_key }{ $age }. 슈퍼바이저가 관리하는 경로를 사용하거나 그 프로세스를 정상적으로 중지하세요

journal.cli.think.preflight.held.unavailable = { $reason }: { $owner }. 슈퍼바이저가 관리하는 경로를 사용하거나 현재 프로세스를 정상적으로 중지하세요

journal.cli.think.priority.environment = 잘못된 작업 우선순위: { $error }

journal.cli.think.priority.syntax = 잘못된 작업 우선순위. 1~6 사이의 우선순위 그룹과 소스 시각이 필요합니다

journal.cli.think.repair.segment.missing = 복구할 구간이 지정되지 않았습니다

journal.cli.think.reprocess.record = 다시 처리한 결과를 남기지 못했습니다: { $error }

journal.cli.think.retry.activity.changed = 활동 재시도 권한이 변경되었습니다

journal.cli.think.retry.activity.released = 활동이 더 이상 따로 둔 상태가 아닙니다

journal.cli.think.retry.daily.changed = 일일 재시도 권한이 변경되었습니다

journal.cli.think.retry.daily.missing = 일일 권한이 없습니다

journal.cli.think.retry.daily.released = 일일 작업이 더 이상 보류 상태가 아닙니다

journal.cli.think.retry.daily.terminal.missing = 일일 최종 레코드가 없습니다

journal.cli.think.retry.daily.unresolved = 일일 재시도가 아직 해결되지 않았습니다

journal.cli.think.retry.daily.unused = 일일 쓰기 프로세스가 재시도 권한을 사용하지 않았습니다

journal.cli.think.retry.day.mismatch = 재시도 날짜가 일치하지 않습니다

journal.cli.think.retry.evidence.missing = 재시도 근거가 없습니다

journal.cli.think.retry.permission.changed = 재시도 권한이 변경되었습니다

journal.cli.think.retry.raw.coordinate.invalid = 잘못된 네이티브 재시도 좌표

journal.cli.think.retry.raw.coordinate.utf8 = UTF-8이 아닌 재시도 좌표

journal.cli.think.retry.raw.fingerprint.invalid = 네이티브 실패의 입력 지문 형식이 잘못되었습니다

journal.cli.think.retry.raw.handler.missing = 네이티브 실패에 처리기가 없습니다

journal.cli.think.retry.raw.header.incomplete = 네이티브 처리 헤더가 불완전합니다

journal.cli.think.retry.raw.header.kind = 네이티브 처리 헤더가 객체가 아닙니다

journal.cli.think.retry.raw.kind = 네이티브 분석이 아닙니다

journal.cli.think.retry.raw.parent.missing = 네이티브 출력에 상위 디렉터리가 없습니다

journal.cli.think.retry.raw.permission.unused = 네이티브 쓰기 프로세스가 재시도 권한을 사용하지 않았습니다

journal.cli.think.retry.raw.receipt.changed = 네이티브 최종 증빙이 변경되었습니다

journal.cli.think.retry.raw.receipt.missing = 네이티브 최종 증빙이 없습니다

journal.cli.think.retry.raw.receipt.unpublished = 네이티브 쓰기 프로세스가 이 재시도의 최종 증빙을 반영하지 않았습니다

journal.cli.think.retry.raw.receipt.unreadable = 네이티브 최종 증빙을 읽을 수 없습니다

journal.cli.think.retry.raw.record.malformed = 네이티브 처리 레코드의 형식이 잘못되었습니다

journal.cli.think.retry.raw.released = 네이티브 출력이 더 이상 보류 상태가 아닙니다

journal.cli.think.retry.raw.schema.unknown = 네이티브 처리 스키마를 인식할 수 없습니다

journal.cli.think.retry.raw.source.invalid = 네이티브 실패에 안전한 원본 파일 이름이 없습니다

journal.cli.think.retry.raw.source.mismatch = 네이티브 실패의 소스가 출력과 일치하지 않습니다

journal.cli.think.retry.segment.changed = 구간 재시도 권한이 변경되었습니다

journal.cli.think.retry.talent.disabled = 보류된 처리 모듈이 더 이상 활성화되어 있지 않습니다

journal.cli.think.retry.talent.dispatch = 보류된 처리 모듈에 작업을 전달하지 못했습니다

journal.cli.think.retry.talent.segment.missing = 구간이 더 이상 없습니다

journal.cli.think.retry.talent.skipped = 보류된 처리 모듈을 다시 시도하지 못했습니다

journal.cli.think.routing.log.malformed = 상태 로그의 형식이 잘못되어 패싯 배정 복구 정보를 읽을 수 없습니다

journal.cli.think.routing.source.invalid = 보관된 패싯 배정 소스가 잘못되었습니다

journal.cli.think.segment.ambiguous = { $count ->
   *[other] 모호한 구간 { $day }/{ $segment }: 이 이름을 함께 쓰는 스트림 { $count }개
}

journal.cli.think.sense.complete = 일괄 처리 완료

journal.cli.think.sense.config.concurrency = sense: 잘못된 { $handler }.{ $setting } 값. 기본값 1을 사용합니다

journal.cli.think.sense.config.read = sense: 저널 구성을 사용할 수 없습니다: { $error }

journal.cli.think.sense.config.runtime = sense: 잘못된 { $handler }.{ $setting } 값. 기본값 { $seconds }초를 사용합니다

journal.cli.think.sense.conflict = { $sense_batch_flag } 플래그는 { $options } 플래그와 함께 사용할 수 없습니다

journal.cli.think.sense.day = { $sense_batch_flag } 플래그에는 { $day_flag } 플래그가 필요합니다

journal.cli.think.sense.day.missing = 날짜 디렉터리를 찾을 수 없습니다: { $path }

journal.cli.think.sense.deferred = { $quantity ->
   *[other] 일괄 처리를 나중으로 미룸: 처리기 { $ran }개 중 { $deferred }개 대기 중. 끝나지 않은 파일은 다시 시도합니다
}

journal.cli.think.sense.dry.empty = 처리되지 않은 파일을 찾을 수 없습니다

journal.cli.think.sense.dry.would.process = { $quantity ->
   *[other] 파일 { $count }개를 처리할 예정({ $breakdown }):
}

journal.cli.think.sense.error.delete = { $path } 파일을 삭제하지 못했습니다: { $error }

journal.cli.think.sense.error.deleted.dirty = 다시 처리하면서 { $path } 파일을 제거했지만, { $day } 날짜에 변경됨 표시를 안정적으로 저장하지 못했습니다: { $detail }

journal.cli.think.sense.error.failed = 실행한 { $ran }개 중 { $failed }개 실패

journal.cli.think.sense.error.held = 다른 프로세스가 { $day } 날짜의 sense 일괄 처리 임대를 보유하고 있습니다

journal.cli.think.sense.error.join = Sense 작업자가 정상적으로 중지되지 않았습니다

journal.cli.think.sense.error.lease = sense 일괄 처리 임대 오류: { $error }

journal.cli.think.sense.error.runtime = 일괄 처리 callosum 런타임을 사용할 수 없습니다

journal.cli.think.sense.error.scan = { $path } 경로를 스캔하지 못했습니다: { $error }

journal.cli.think.sense.error.timeout = sense 일괄 처리 시간 초과: { $duration }

journal.cli.think.sense.files = { $quantity ->
   *[other] 처리할 미처리 파일 { $count }개를 찾았습니다({ $extensions })
}

journal.cli.think.sense.interrupted.write = { $path } 파일에 { $event } 이벤트를 남기지 못했습니다: { $error }

journal.cli.think.sense.lease.skip = { $day } 날짜의 Sense 일괄 처리 임대가 이미 사용 중이므로 일괄 순회를 건너뜁니다

journal.cli.think.sense.nothing = { $path } 경로에서 처리되지 않은 파일을 찾을 수 없습니다

journal.cli.think.sense.priority.encoding = { $variable } 값에 잘못된 UTF-8이 있습니다

journal.cli.think.sense.processing.day = { $quantity ->
   *[other] { $day } 날짜의 파일 처리 중(동시 작업 { $jobs }개)
}

journal.cli.think.sense.processing.segment = { $quantity ->
   *[other] { $day } 날짜의 파일 처리 중(구간: { $segment }, 동시 작업 { $jobs }개)
}

journal.cli.think.sense.refused = sense 일괄 처리 거부됨: { $reason }

journal.cli.think.sense.reprocess.deleted.count = { $quantity ->
   *[other] 출력 파일 { $count }개를 삭제했습니다
}

journal.cli.think.sense.reprocess.deleted.file = 삭제함: { $path }

journal.cli.think.sense.reprocess.dry.empty = 삭제할 파일이 없습니다

journal.cli.think.sense.reprocess.dry.would.delete = { $quantity ->
   *[other] 출력 파일 { $count }개를 삭제할 예정:
}

journal.cli.think.sense.reprocess.kept.before.voice.only = { $quantity ->
   *[other] "다른 사람 목소리 제외" 설정을 켜기 전에 만든 전사문 { $count }개를 유지했습니다. 다시 처리하려면 이 설정을 끄세요
}

journal.cli.think.sense.reprocess.kept.only.copy = { $quantity ->
   *[other] 이번 실행에서 다시 만들지 않을 출력 파일 { $count }개를 유지했습니다
}

journal.cli.think.sense.reprocess.kept.voice.only = { $quantity ->
   *[other] "다른 사람 목소리 제외" 설정을 켠 상태로 만든 출력 파일 { $count }개를 유지했습니다. 이 파일은 다시 처리하지 않습니다
}

journal.cli.think.sense.retry.changed = 네이티브 재시도 입력이 변경되었습니다

journal.cli.think.sense.retry.handler = 알 수 없는 네이티브 재시도 처리기

journal.cli.think.sense.retry.kind = 재시도가 네이티브 분석이 아닙니다

journal.cli.think.sense.retry.mismatch = 네이티브 실패의 처리기가 소스와 일치하지 않습니다

journal.cli.think.sense.worker.authority = { $handler } 실행 권한 주체가 관리되지 않는 상태였습니다

journal.cli.think.sense.worker.deferred = 나중으로 미룸(종료 코드 { $code })

journal.cli.think.sense.worker.detail = sense: day={ $day } stream={ $stream } segment={ $segment } file={ $file } error={ $error }

journal.cli.think.sense.worker.exit = { $handler } 종료 코드 { $code }

journal.cli.think.sense.worker.failed = 실패(종료 코드 { $code })

journal.cli.think.sense.worker.launch = { $handler } 프로세스 생성 실패

journal.cli.think.sense.worker.launch.failed = sense: { $handler } 실행 실패: { $error }

journal.cli.think.sense.worker.log.tail = sense: 처리기 진단 log={ $log } tail={ $tail }

journal.cli.think.sense.worker.log.unreadable = sense: 처리기 진단 log={ $log } 읽을 수 없음: { $error }

journal.cli.think.sense.worker.output.incomplete = { $handler } 처리기가 종료 코드 0으로 끝났지만 출력이 완료되지 않았습니다(분석 출력 미완료): { $path }

journal.cli.think.sense.worker.output.nonregular = { $handler } 처리기가 종료 코드 0으로 끝났지만 일반 파일로 된 출력이 없습니다: { $path }

journal.cli.think.sense.worker.output.unfinished = { $handler } 처리기가 종료 코드 0으로 끝났지만 출력이 완료되지 않았습니다({ $reason }): { $path }

journal.cli.think.sense.worker.output.unreadable = { $handler } 처리기가 종료 코드 0으로 끝났지만 읽을 수 있는 출력이 없습니다({ $path }): { $error }

journal.cli.think.sense.worker.pool = { $handler } 풀을 사용할 수 없습니다

journal.cli.think.sense.worker.program.executable = { $handler } 작업 전달 프로그램의 current_exe 확인 실패: { $error }

journal.cli.think.sense.worker.program.missing = { $handler } 작업 전달 프로그램이 없습니다: { $path }

journal.cli.think.sense.worker.program.nonexecutable = { $handler } 작업 전달 프로그램을 실행할 수 없습니다: { $path }

journal.cli.think.sense.worker.program.nonregular = { $handler } 작업 전달 프로그램이 파일이 아닙니다: { $path }

journal.cli.think.sense.worker.status = sense: handler={ $handler } file={ $file } outcome={ $outcome } log={ $log }

journal.cli.think.sense.worker.survivors = sense: process-tree-not-reaped handler={ $handler } reason={ $reason } survivors={ $count }

journal.cli.think.sense.worker.termination = sense: 관리되는 종료 실패 handler={ $handler }: { $error }

journal.cli.think.sense.worker.timeout = { $handler } watchdog_timeout({ $seconds }초 후)

journal.cli.think.sense.worker.watchdog = 워치독 또는 프로세스 대기 실패

journal.cli.think.settle.save = 활동 확정 상태를 저장하지 못했습니다: { $error }

journal.cli.think.updated.capability = 이 플랫폼에서는 밀린 작업 처리 기능을 사용할 수 없습니다

journal.cli.think.updated.conflict = { $updated_flag } 플래그는 { $options } 플래그와 함께 사용할 수 없습니다

journal.cli.think.updated.io = { $path } 경로의 밀린 작업 처리 I/O 실패: { $error }

journal.cli.think.updated.marker = 밀린 작업 처리 표시 오류: { $error }

journal.cli.think.updated.path = 밀린 작업 처리의 저널 경로 오류: { $error }

journal.cli.think.updated.state = 밀린 작업 처리 상태의 형식이 잘못되었습니다: { $detail }

journal.cli.think.usage.error = usage: { $syntax }{ $line_break }{ $command }: 오류: { $message }

journal.cli.think.validation.activity.incompatible = { $activity_flag } 플래그는 { $segment_flag }, { $segments_flag } 또는 { $flush_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.think.validation.activity.requires.day = { $activity_flag } 플래그에는 { $day_flag } 플래그가 필요합니다

journal.cli.think.validation.activity.requires.facet = { $activity_flag } 플래그에는 { $facet_flag } 플래그가 필요합니다

journal.cli.think.validation.cadence.incompatible = { $cadence_flag } 플래그는 { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag } 또는 { $weekly_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.think.validation.daily.only = { $daily_only_flag } 플래그에는 { $day_flag } 플래그가 필요하며, 다른 생각 모드와 함께 사용할 수 없습니다

journal.cli.think.validation.facet.requires.activity = { $facet_flag } 플래그에는 { $activity_flag } 플래그가 필요합니다

journal.cli.think.validation.flush.incompatible = { $flush_flag } 플래그는 { $segments_flag } 또는 { $refresh_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.think.validation.flush.requires.segment = { $flush_flag } 플래그에는 { $segment_flag } 플래그가 필요합니다

journal.cli.think.validation.multi.worker.unlimited.jobs = { $jobs_flag } 0 값은 작업자가 여러 개인 { $segments_flag } 플래그와 함께 사용할 수 없습니다. { $jobs_flag } 플래그를 양수로 제한하거나 { $segment_workers_flag } 1 값을 지정하세요

journal.cli.think.validation.no.activity.prompts.with.activity = { $no_activity_prompts_flag } 플래그는 { $activity_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.think.validation.reactivate.incompatible.refresh = { $reactivate_flag } 플래그는 { $refresh_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.think.validation.reactivate.requires.activity = { $reactivate_flag } 플래그에는 { $activity_flag } 플래그가 필요합니다

journal.cli.think.validation.repair.segment = { $repair_segment_flag } 플래그에는 { $day_flag } 및 { $segment_flag } 플래그가 필요하며, 다른 생각 모드와 함께 사용할 수 없습니다

journal.cli.think.validation.retry.unit = { $retry_unit_flag } 플래그에는 { $day_flag } 및 { $retry_cause_flag } 플래그가 필요하며, 다른 생각 모드와 함께 사용할 수 없습니다

journal.cli.think.validation.segment.workers.range = { $segment_workers_flag } 값은 1에서 32 사이여야 합니다

journal.cli.think.validation.segments.incompatible = { $segments_flag } 플래그는 { $segment_flag } 또는 { $facet_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.think.validation.settle.incompatible = { $settle_flag } 플래그는 { $segment_flag }, { $segments_flag }, { $activity_flag }, { $flush_flag }, { $refresh_flag }, { $weekly_flag } 또는 { $cadence_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.think.validation.weekly.incompatible = { $weekly_flag } 플래그는 { $segment_flag }, { $segments_flag }, { $activity_flag } 또는 { $flush_flag } 플래그와 함께 사용할 수 없습니다

journal.cli.think.validation.work.intent = { $work_intent_flag } 플래그에는 처음부터 다시 처리하는 일일 요청이 필요합니다

journal.cli.think.wait.cortex = cortex 대기 실패: { $error }

journal.cli.think.wait.failed = 대기 실패: { $error }

journal.cli.doctor.skill.state.conflict.fix = 그 자리에 { $brand } 스킬을 두려면 { $paths } 항목을 다른 곳으로 옮긴 다음 { $command } 명령을 실행하세요

journal.cli.doctor.skill.state.install.project = { $command } 명령을 실행하세요

journal.cli.doctor.skill.state.link.outdated = { $path } 경로의 { $skill } 스킬이 이전 버전입니다

journal.cli.doctor.skill.state.mixed.fix = 나머지를 업데이트하려면 { $command } 명령을 실행하세요. 그 자리에 { $brand } 스킬을 두려면 먼저 { $paths } 항목을 다른 곳으로 옮기세요

journal.cli.setup.narrate.step.warning = solstone journal setup: { $name } 경고: { $message }

journal.cli.think.plan.no.active = 건너뜀 { $name }, 활성 패싯 없음

journal.cli.think.plan.muted = 건너뜀 { $name }, 일시 중지된 패싯: { $facets }

journal.cli.importer.body.apple.space.estimate = 이 가져오기에는 남은 공간이 약 { $need } 필요할 수 있습니다. 디스크의 남은 공간은 { $free }입니다. 가져오기는 그대로 실행됩니다.

journal.cli.think.sense.reprocess.kept.waiting.speech = { $quantity ->
   *[other] 아직 다시 전사할 수 없는 전사문 { $count }개를 유지했습니다. 무엇을 기다리는지는 전사 설정에서 확인할 수 있습니다. 준비되면 이 명령을 다시 실행하세요
}

journal.cli.doctor.parakeet.not.used = 이 저널은 이 컴퓨터에서 Parakeet 엔진을 사용하지 않습니다

journal.cli.setup.clean.confirm.label.recognition.files = 음성 및 텍스트 인식 파일

journal.cli.setup.clean.reason.journal.running = 내 저널이 아직 실행 중입니다. journal 앱을 종료하거나, 터미널에서 내 저널을 시작했다면 중지한 다음 이 명령을 다시 실행하세요
