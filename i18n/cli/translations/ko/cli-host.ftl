journal.cli.check.disk.error = { $path } 경로의 남은 공간을 확인하지 못했습니다: { $message }

journal.cli.check.disk.free = { $path } 경로에 { $gb } GB 남음 (20 GB 필요)

journal.cli.check.disk.low = 저널과 로컬 모델에는 최소 20 GB의 남은 공간이 필요합니다 — { $path } 경로에 { $gb } GB 있습니다

journal.cli.check.disk.overflow = 남은 공간 계산이 범위를 초과했습니다

journal.cli.check.feedback = 이 진단 결과가 이 컴퓨터와 맞지 않습니까? 패치를 환영합니다 — { $url }

journal.cli.check.gpu.absent = 사용할 수 있는 GPU를 찾지 못했습니다 — 함께 제공되는 로컬 모델에는 하드웨어 GPU가 필요합니다

journal.cli.check.gpu.absent.linux = 사용할 수 있는 GPU를 찾지 못했습니다 — 함께 제공되는 로컬 모델에는 6 GB 이상의 하드웨어 GPU가 필요합니다

journal.cli.check.gpu.cuda.integrity = CUDA 런타임 무결성 검사 실패

journal.cli.check.gpu.low.linux = { $gpu } GPU의 메모리는 { $gb } GB입니다 — 함께 제공되는 로컬 모델에는 최소 6 GB가 필요합니다

journal.cli.check.gpu.low.windows = { $gpu } GPU의 메모리는 { $gb } GB입니다. 함께 제공되는 로컬 모델에는 최소 6 GB가 필요합니다

journal.cli.check.gpu.nvidia = NVIDIA GPU ({ $gb } GB)

journal.cli.check.gpu.nvidia.cpu = NVIDIA GPU ({ $gb } GB). 모델은 GPU에서 실행되며, 이 컴퓨터에서는 전사가 CPU에서 실행됩니다

journal.cli.check.gpu.nvidia.low = NVIDIA GPU의 메모리는 { $gb } GB입니다 — 함께 제공되는 로컬 모델에는 최소 6 GB가 필요합니다

journal.cli.check.gpu.nvidia.unknown = NVIDIA GPU를 감지했지만 메모리를 읽지 못했습니다 — GPU 준비 상태를 알 수 없습니다

journal.cli.check.gpu.readiness.unknown = GPU 준비 상태를 확인하지 못했습니다: { $error }

journal.cli.check.gpu.render.permission = { $path } 아래에 GPU 렌더 노드가 있지만 내 계정으로는 열 수 없습니다. `{ $repair }` 명령으로 render 그룹에 내 계정을 추가하고 컴퓨터를 다시 시작한 다음 `{ $command }` 명령을 다시 실행하세요

journal.cli.check.gpu.unified = NVIDIA GPU ({ $gb } GB, 통합 메모리)

journal.cli.check.gpu.unified.cpu = NVIDIA GPU ({ $gb } GB, 통합 메모리). 모델은 GPU에서 실행되며, 이 컴퓨터에서는 전사가 CPU에서 실행됩니다

journal.cli.check.gpu.unknown = GPU 메모리를 읽지 못했습니다. 로컬 생각에는 최소 6 GB가 필요합니다

journal.cli.check.gpu.vulkan = Vulkan GPU { $gpu } ({ $gb } GB)

journal.cli.check.gpu.vulkan.cpu = Vulkan GPU { $gpu } ({ $gb } GB). 모델은 GPU에서 실행되며, 이 컴퓨터에서는 전사가 CPU에서 실행됩니다

journal.cli.check.gpu.vulkan.incomplete = NVIDIA GPU를 찾지 못했고 Vulkan 점검이 완료되지 않았습니다 — GPU 준비 상태를 알 수 없습니다

journal.cli.check.label.ced = ced

journal.cli.check.label.disk = 디스크

journal.cli.check.label.gpu = GPU

journal.cli.check.label.memory = 메모리

journal.cli.check.label.platform = 플랫폼

journal.cli.check.label.ram = RAM

journal.cli.check.label.rfdetr = rfdetr

journal.cli.check.marker.blocked = [차단]

journal.cli.check.marker.ok = [정상]

journal.cli.check.marker.unknown = [알 수 없음]

journal.cli.check.marker.warn = [경고]

journal.cli.check.memory.available = 전체 메모리는 충분하지만 지금 사용 가능한 메모리는 { $gb } GB뿐입니다 — 로컬 모델을 불러오기 전에 일부 앱을 닫으세요

journal.cli.check.memory.eligible = 메모리 { $gb } GB로 최소 요구 사항 16 GB를 충족합니다

journal.cli.check.memory.minimum = 저널과 함께 제공되는 로컬 모델을 Apple Silicon에서 실행하려면 최소 16 GB의 메모리가 필요합니다 (이 Mac: { $gb } GB)

journal.cli.check.memory.unknown = 사용 가능한 메모리를 확인하지 못했습니다

journal.cli.check.overall.blocked = 준비되지 않음 — 이 컴퓨터에서는 저널과 함께 제공되는 로컬 모델을 아직 실행할 수 없습니다.

journal.cli.check.overall.ready = 준비됨 — 다음으로 저널을 설치하세요: { $file } 파일 참조

journal.cli.check.overall.warning = 대체로 준비됨 (위 경고 참조) — 저널을 설치할 수 있습니다: { $file } 파일 참조

journal.cli.check.platform.apple = Apple Silicon macOS (arm64)

journal.cli.check.platform.intel = Intel Mac은 지원하지 않습니다 — Apple Silicon Mac을 사용하거나 지원되는 Linux에서 저널을 실행하세요.

journal.cli.check.platform.linux = Linux ({ $arch })

journal.cli.check.platform.unsupported = { $os }/{ $arch } 환경에서는 저널과 함께 제공되는 로컬 모델을 아직 실행할 수 없습니다. 지원 플랫폼은 apple silicon macos, x86_64/aarch64 linux 및 x86_64/aarch64 windows입니다.

journal.cli.check.platform.windows = Windows ({ $arch })

journal.cli.check.ram.low = 시스템 메모리 { $gb } GB는 다소 적습니다 — 8 GB 이상을 권장합니다

journal.cli.check.ram.total = 시스템 메모리 { $gb } GB

journal.cli.check.ram.unknown = 시스템 메모리를 확인하지 못했습니다

journal.cli.check.title = { $command } — 저널과 함께 제공되는 로컬 모델을 사용해 이 컴퓨터에서 저널을 실행할 수 있습니까?

journal.cli.depict.admission = 저널 프로세스 진입 심사 실패: { $detail }

journal.cli.depict.admission.binding.mismatch = 실행 설치 연결 불일치

journal.cli.depict.admission.birth.invalid = { $linux } 프로세스 생성 정보의 { $boot } 형식이 잘못되었습니다

journal.cli.depict.admission.birth.position = { $linux } 프로세스 생성 정보의 { $line }번째 줄 { $column }번째 열에 있는 { $boot } 형식이 잘못되었습니다

journal.cli.depict.admission.byte.count = 실행 파이프가 잘못된 바이트 수를 반환했습니다

journal.cli.depict.admission.cleanup.pending = 이전 실행의 { $io } 정리가 완료되지 않은 상태입니다

journal.cli.depict.admission.commit.mismatch = 실행 진입 심사 확정 불일치

journal.cli.depict.admission.deadline.elapsed = 실행 제한 시간이 지났습니다

journal.cli.depict.admission.deadline.invalid = 만료되었거나 잘못된 { $windows } 실행 제한 시간

journal.cli.depict.admission.descriptor.encoding = { $unicode } 형식이 아닌 { $windows } 실행 설명자

journal.cli.depict.admission.descriptor.size = 크기가 너무 큰 { $windows } 실행 설명자

journal.cli.depict.admission.endpoint = 잘못된 실행 엔드포인트

journal.cli.depict.admission.entry.hosted = 호스팅 진입점에 있는 설치된 작업

journal.cli.depict.admission.entry.mismatch = 실행 유형 또는 설치된 작업 불일치

journal.cli.depict.admission.frame.size = 잘못된 실행 프레임 크기

journal.cli.depict.admission.grant.access = 실행 핸들의 접근 권한 또는 유형이 부여된 권한과 일치하지 않습니다

journal.cli.depict.admission.grant.disk = 실행 시 부여된 핸들이 디스크 파일이 아닙니다

journal.cli.depict.admission.grant.duplicate = 중복된 실행 핸들 또는 부여된 권한 종류

journal.cli.depict.admission.grant.ordinary = 실행 시 부여된 핸들이 일반 디스크 파일이 아닙니다

journal.cli.depict.admission.guard.duplicate = 설치 보호 장치: 중복된 식별 정보 보호 장치 { $field }

journal.cli.depict.admission.guard.encoding = { $unicode } 형식이 아닌 설치 보호 장치

journal.cli.depict.admission.guard.invalid = 설치 보호 장치: 잘못된 식별 정보 보호 장치 { $field }

journal.cli.depict.admission.guard.mismatch = 실행 보호 장치 튜플이 상속된 보호 장치와 다릅니다

journal.cli.depict.admission.guard.missing = 설치 보호 장치: 식별 정보 보호 장치 필드가 불완전합니다

journal.cli.depict.admission.handle.invalid = 잘못된 전달 핸들

journal.cli.depict.admission.identity.io.local.folder = { $local_data } 알려진 폴더를 확인하지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.marker.clone = 넘겨받은 표시를 복제하지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.marker.read = 넘겨받은 표시를 읽지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.marker.stat = 넘겨받은 표시 상태를 확인하지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.namespace.read = 네임스페이스 디렉터리를 읽지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.owner.open = 소유 항목 디렉터리를 열지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.record.read = 식별 정보 항목을 읽지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.record.stat = 식별 정보 항목 상태를 확인하지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.root = 루트를 표준 경로로 변환하지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.storage.attrs = 저장소 속성을 조회하지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.storage.file = 저장소 파일을 열지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.storage.identity = 저장소 식별 정보를 조회하지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.storage.lock = 식별 정보 저장소를 잠그지 못했습니다: { $error }

journal.cli.depict.admission.identity.io.storage.open = 저장소 디렉터리를 열지 못했습니다: { $error }

journal.cli.depict.admission.identity.local.encoding = { $local_data } 알려진 폴더가 올바른 { $utf } 형식이 아닙니다

journal.cli.depict.admission.identity.marker.content = 넘겨받은 표시의 내용이 잘못되었습니다

journal.cli.depict.admission.identity.marker.missing = 확정된 항목에 넘겨받은 표시가 없습니다

journal.cli.depict.admission.identity.marker.orphan = 짝이 없는 넘겨받은 표시

journal.cli.depict.admission.identity.marker.size = 넘겨받은 표시의 크기가 잘못되었습니다

journal.cli.depict.admission.identity.namespace.child = 알 수 없는 네임스페이스 하위 항목

journal.cli.depict.admission.identity.owner.poisoned = 소유 항목 코디네이터가 오염되었습니다

journal.cli.depict.admission.identity.path.device = { $windows } 원문(verbatim) 경로 및 장치 경로는 허용되지 않습니다

journal.cli.depict.admission.identity.path.encoding = { $windows } 경로가 올바른 { $utf } 형식이 아닙니다

journal.cli.depict.admission.identity.path.escape = { $windows } 경로가 절대 루트 밖을 가리킵니다

journal.cli.depict.admission.identity.path.nul = { $windows } 경로 내부에 { $nul } 문자가 포함되어 있습니다

journal.cli.depict.admission.identity.path.relative = { $windows } 경로는 전체 경로여야 합니다

journal.cli.depict.admission.identity.path.server = { $windows } { $unc } 경로에 서버가 없습니다

journal.cli.depict.admission.identity.path.share = { $windows } { $unc } 경로에 공유 이름이 없습니다

journal.cli.depict.admission.identity.path.size = 경로가 { $limit }바이트를 초과합니다

journal.cli.depict.admission.identity.prepared = 설치 식별 정보 항목이 준비됨 상태입니다

journal.cli.depict.admission.identity.record.missing = 네임스페이스 항목이 없습니다

journal.cli.depict.admission.identity.record.size = 식별 정보 항목이 허용 범위를 초과합니다

journal.cli.depict.admission.identity.root.mismatch = 항목이 요청한 루트와 연결되어 있지 않습니다

journal.cli.depict.admission.identity.storage.directory = 저장소 경로가 디렉터리가 아닙니다

journal.cli.depict.admission.identity.storage.file = 저장소 경로가 일반 파일이 아닙니다

journal.cli.depict.admission.identity.storage.reparse = 저장소 경로가 재분석 지점입니다

journal.cli.depict.admission.identity.tombstoned = 설치 식별 정보 항목에 삭제 표식이 있습니다

journal.cli.depict.admission.nonce = 잘못된 실행 엔드포인트 논스

journal.cli.depict.admission.obsolete = 더 이상 쓰지 않는 { $windows } 실행 표시

journal.cli.depict.admission.offer.mismatch = 실행 제안 출처 불일치

journal.cli.depict.admission.parent.mismatch = 실행 서버가 직접적인 상위 프로세스가 아닙니다

journal.cli.depict.admission.parent.provenance = 잘못된 상위 실행 출처

journal.cli.depict.admission.peer.unverified = 실행 파이프 피어의 활성 상태를 검증할 수 없습니다

journal.cli.depict.admission.process.creation = 현재 { $windows } 프로세스의 생성 { $filetime } 값을 사용할 수 없습니다

journal.cli.depict.admission.process.signaled = 현재 { $windows } 프로세스가 신호 상태입니다

journal.cli.depict.admission.provenance = 잘못된 실행 출처

journal.cli.depict.admission.record.ascii = 식별 정보 항목이 { $ascii } 형식이 아닙니다

journal.cli.depict.admission.record.checksum = 식별 정보 항목 체크섬 불일치

journal.cli.depict.admission.record.field = 잘못된 식별 정보 항목 필드: { $field }

journal.cli.depict.admission.record.lines = 식별 정보 항목이 { $linefeed } 기준으로 정확히 8줄이 아닙니다

journal.cli.depict.admission.record.size = 식별 정보 항목의 크기가 { $size }보다 큽니다

journal.cli.depict.admission.root.missing = 실행 파일에 설치 루트가 없습니다

journal.cli.depict.admission.server.mismatch = 실행 파이프 서버 식별 정보 불일치

journal.cli.depict.admission.snapshot.absent = 현재 프로세스가 상위 스냅샷에 없습니다

journal.cli.depict.admission.task.provenance = 설치된 작업의 출처가 잘못되었습니다

journal.cli.depict.admission.wait.complete = 실행 { $io } 대기 실패: { $error }. { $io } 취소가 완료되었습니다

journal.cli.depict.admission.wait.deadline.complete = 실행 제한 시간이 지났습니다. { $io } 취소가 완료되었습니다

journal.cli.depict.admission.wait.deadline.incomplete = 실행 제한 시간이 지났습니다. { $io } 정리가 완료되지 않아 남아 있습니다

journal.cli.depict.admission.wait.incomplete = 실행 { $io } 대기 실패: { $error }. { $io } 정리가 완료되지 않아 남아 있습니다

journal.cli.depict.detection.unavailable = 객체 감지를 사용할 수 없습니다. { $engine } 자산을 확인하거나 복구하려면 `{ $command }` 명령을 실행하세요.

journal.cli.depict.detection.unavailable.windows = 객체 감지를 사용할 수 없습니다. 내 저널을 복구하거나 다시 설치하세요.

journal.cli.depict.help = usage: { $syntax }

journal.cli.depict.input.kind = 이미지가 아닙니다: { $path }. 아무것도 변경하지 않았습니다. 대신 이미지 파일을 선택하세요.

journal.cli.depict.metadata.invalid = 네이티브 depict: 잘못된 { $variable } { $format }

journal.cli.describe.cancelled = describe가 취소되었습니다

journal.cli.describe.decode.failed = 동영상을 디코딩하지 못했습니다: { $path }

journal.cli.describe.deferred = describe가 나중으로 미뤄졌습니다

journal.cli.describe.deferred.reason = describe가 나중으로 미뤄졌습니다: { $reason }

journal.cli.describe.faces.skipped = 얼굴 정보 보강을 건너뛰었습니다: { $kind }

journal.cli.describe.file.encoding = 동영상 경로의 파일 이름은 { $encoding } 형식이어야 합니다

journal.cli.describe.input.kind = 화면 녹화 파일 또는 이미지가 아닙니다: { $path }. 아무것도 변경하지 않았습니다. 대신 동영상 또는 이미지 파일을 선택하세요.

journal.cli.describe.output.encode = 출력을 인코딩하지 못했습니다: { $error }

journal.cli.describe.output.write = 출력을 쓰지 못했습니다: { $error }

journal.cli.describe.path.config = 저널 경로를 읽지 못했습니다: { $reason }

journal.cli.describe.path.home = 홈 디렉터리를 확인하지 못했습니다: { $reason }

journal.cli.describe.pipeline.flat.bound = 바인딩된 디렉터리 이름이 이미 있으며 디렉터리가 아닙니다

journal.cli.describe.pipeline.flat.create.flat.directory.child = 플랫 디렉터리 하위 항목 생성 실패 ({ $path }): { $detail }

journal.cli.describe.pipeline.flat.normal = 이름은 일반 구성 요소 하나여야 합니다

journal.cli.describe.pipeline.flat.read.flat.directory.identity = 플랫 디렉터리 식별 정보 읽기 실패 ({ $path }): { $detail }

journal.cli.describe.pipeline.flat.relative = 경로는 일반적이고 이식 가능한 구성 요소로 이루어져야 하며 비워 둘 수 없습니다

journal.cli.describe.pipeline.flat.revalidate.flat.directory = 플랫 디렉터리 재검증 실패 ({ $path }): { $detail }

journal.cli.describe.pipeline.flat.stat.flat.directory.descendant = 플랫 디렉터리 하위 항목 상태 조회 실패 ({ $path }): { $detail }

journal.cli.describe.pipeline.flat.stat.opened.flat.directory.descendant = 열린 플랫 디렉터리 하위 항목 상태 조회 실패 ({ $path }): { $detail }

journal.cli.describe.pipeline.flat.utf8 = 이름이 올바른 { $encoding } 텍스트가 아닙니다

journal.cli.describe.pipeline.frames.failed = 모든 describe 프레임 요청이 실패했습니다

journal.cli.describe.pipeline.install.observe.installed.destination.after.move = { $path }: 이동 후 설치된 대상을 확인하지 못했습니다: { $detail }

journal.cli.describe.pipeline.install.reconcile.install.after.failed.move = { $path }: 이동 실패 후 설치를 대조하지 못했습니다: { $detail }

journal.cli.describe.pipeline.install.revalidate.install.paths.after.move = { $path }: 이동 후 설치 경로를 재검증하지 못했습니다: { $detail }

journal.cli.describe.pipeline.jobs = { $flag } 플래그는 양수여야 합니다

journal.cli.describe.pipeline.merge.frame = 병합할 프레임이 없습니다

journal.cli.describe.pipeline.metadata.object = { $segment_meta } 값은 객체여야 합니다

journal.cli.describe.pipeline.ocr.coverage = 화면 { $ocr } 텍스트 범위가 불완전합니다. 내부 프레임 진단에서 누락 구간을 기록합니다

journal.cli.describe.pipeline.ocr.publication = 화면 { $ocr } 텍스트 반영 실패: { $kind }

journal.cli.describe.pipeline.ocr.retire = 화면 { $ocr } 텍스트의 오래된 집계 결과를 정리하지 못했습니다: { $kind }

journal.cli.describe.pipeline.parent = 동영상에 상위 디렉터리가 없습니다

journal.cli.describe.pipeline.progress = describe 프레임 범위에서 진행이 없었습니다

journal.cli.describe.pipeline.publish.anchor.is.not.a.mount.manager.volume.guid.path = 앵커가 { $manager } 볼륨 { $guid } 경로가 아닙니다

journal.cli.describe.pipeline.publish.changed = 준비된 반영 대상이 변경되었습니다

journal.cli.describe.pipeline.publish.component = 반영 리프 항목이 일반 구성 요소가 아닙니다

journal.cli.describe.pipeline.publish.current.directory.is.not.valid.utf = 현재 디렉터리가 올바른 { $encoding } 형식이 아닙니다

journal.cli.describe.pipeline.publish.destination = 반영 대상이 일반 파일이 아닙니다

journal.cli.describe.pipeline.publish.destination.already.identifies.the.source.file = 대상과 원본 파일이 이미 동일합니다

journal.cli.describe.pipeline.publish.destination.changed.during.publication = 반영 중 대상이 변경되었습니다

journal.cli.describe.pipeline.publish.destination.has.no.normal.name = 대상에 일반 이름이 없습니다

journal.cli.describe.pipeline.publish.destination.is.a.reparse.point = 대상이 재분석 지점입니다

journal.cli.describe.pipeline.publish.destination.is.not.a.regular.file = 대상이 일반 파일이 아닙니다

journal.cli.describe.pipeline.publish.identity = 준비된 반영 식별 정보가 변경되었습니다

journal.cli.describe.pipeline.publish.identity.value.out.of.range = 식별 정보 값이 범위를 초과했습니다

journal.cli.describe.pipeline.publish.install.publication.exhausted = 설치 반영 시도가 소진되었습니다

journal.cli.describe.pipeline.publish.leaf = 반영 리프 항목이 없습니다

journal.cli.describe.pipeline.publish.mode.exceeds.o = 모드가 { $octal } 값을 초과합니다

journal.cli.describe.pipeline.publish.move.spelling.contains.an.interior.nul = 이동 경로 표기에 내부 { $nul } 문자가 포함되어 있습니다

journal.cli.describe.pipeline.publish.parent = 반영 위치의 상위 디렉터리가 없습니다

journal.cli.describe.pipeline.publish.path = { $path }: { $detail }

journal.cli.describe.pipeline.publish.publication.path.is.not.valid.utf = 반영 경로가 올바른 { $encoding } 형식이 아닙니다

journal.cli.describe.pipeline.publish.published.destination.identity.does.not.match.the.live.source = 반영된 대상 식별 정보가 실제 원본과 일치하지 않습니다

journal.cli.describe.pipeline.publish.published.destination.is.not.a.regular.file = 반영된 대상이 일반 파일이 아닙니다

journal.cli.describe.pipeline.publish.published.destination.name.is.absent = 반영된 대상 이름이 없습니다

journal.cli.describe.pipeline.publish.source.and.destination.are.on.different.volumes = 원본과 대상이 서로 다른 볼륨에 있습니다

journal.cli.describe.pipeline.publish.source.and.destination.name.the.same.file = 원본과 대상이 같은 파일을 가리킵니다

journal.cli.describe.pipeline.publish.source.has.no.normal.name = 원본에 일반 이름이 없습니다

journal.cli.describe.pipeline.publish.source.identity.changed.before.publication = 반영 전에 원본 식별 정보가 변경되었습니다

journal.cli.describe.pipeline.publish.source.identity.is.negative = 원본 식별 정보가 음수입니다

journal.cli.describe.pipeline.publish.source.name.changed.before.publication = 반영 전에 원본 이름이 변경되었습니다

journal.cli.describe.pipeline.publish.source.name.is.absent.before.publication = 반영 전에 원본 이름이 없습니다

journal.cli.describe.pipeline.publish.sync = describe 반영 위치의 상위 디렉터리 동기화 실패: { $error }

journal.cli.describe.pipeline.publish.uncertain = { $path }: { $operation }: { $detail }

journal.cli.describe.pipeline.reappear = describe 프레임 { $frame } 항목이 같은 타임스탬프로 다시 나타나지 않았습니다

journal.cli.describe.pipeline.record.parent.changed = 화면 텍스트 상위 디렉터리가 변경되었습니다

journal.cli.describe.pipeline.record.parent.plain = 화면 텍스트 상위 디렉터리가 일반 디렉터리가 아닙니다

journal.cli.describe.pipeline.reopen = 프레임 페이로드를 구성하기 위해 describe가 동영상을 다시 열지 못했습니다

journal.cli.describe.pipeline.resize = 분류 프레임 크기 조정 실패

journal.cli.describe.pipeline.response.id = 세션 응답에 ID가 없습니다

journal.cli.describe.pipeline.response.unmatched = 연결되지 않은 응답

journal.cli.describe.pipeline.retry.binding = { $ocr } 재시도 프레임 바인딩이 변경되었습니다

journal.cli.describe.pipeline.retry.evidence.missing = 재시도 근거가 없습니다

journal.cli.describe.pipeline.retry.handler = 네이티브 실패 처리기가 변경되었습니다

journal.cli.describe.pipeline.retry.id = 네이티브 재시도 식별 정보가 { $encoding } 형식이 아닙니다

journal.cli.describe.pipeline.retry.incomplete = { $ocr } 재시도가 마지막 적합 프레임에 도달하지 못했습니다

journal.cli.describe.pipeline.retry.input.changed = 읽는 중 재시도 입력이 변경되었습니다

journal.cli.describe.pipeline.retry.input.regular = 재시도 입력이 일반 파일이 아닙니다

journal.cli.describe.pipeline.retry.io.allocate = 준비 파일을 할당하지 못했습니다

journal.cli.describe.pipeline.retry.io.dest.namespace = 반영 전에 대상 네임스페이스가 변경되었습니다

journal.cli.describe.pipeline.retry.io.file.kind = 항목이 일반 파일이 아닙니다

journal.cli.describe.pipeline.retry.io.file.reparse = 항목이 재분석 지점입니다

journal.cli.describe.pipeline.retry.io.fsync = 상위 디렉터리 fsync가 일부 작동하지 않음 ({ $path }): { $error }

journal.cli.describe.pipeline.retry.io.parent.identity = 바인딩된 상위 디렉터리 식별 정보가 반영 전에 변경되었습니다

journal.cli.describe.pipeline.retry.io.parent.kind = 상위 디렉터리가 실제 디렉터리가 아닙니다

journal.cli.describe.pipeline.retry.io.parent.rename = 반영 전에 상위 디렉터리 경로 이름이 변경되었습니다

journal.cli.describe.pipeline.retry.io.parent.reparse = 상위 디렉터리가 재분석 지점입니다

journal.cli.describe.pipeline.retry.io.prepare = 준비하는 중 준비 파일의 식별 정보가 변경되었습니다

journal.cli.describe.pipeline.retry.io.stage.identity = 반영 전에 준비 파일의 식별 정보가 변경되었습니다

journal.cli.describe.pipeline.retry.io.stage.namespace = 반영 전에 준비 파일의 네임스페이스가 변경되었습니다

journal.cli.describe.pipeline.retry.io.tmp = 고유 임시 파일을 할당하지 못했습니다

journal.cli.describe.pipeline.retry.journal = 네이티브 재시도 저널이 일치하지 않습니다

journal.cli.describe.pipeline.retry.open = { $ocr } 재시도를 위해 동영상을 다시 열지 못했습니다

journal.cli.describe.pipeline.retry.permission.changed = 네이티브 재시도 권한이 변경되었습니다

journal.cli.describe.pipeline.retry.permission.missing = 네이티브 재시도 권한이 없습니다

journal.cli.describe.pipeline.root.canonicalize.journal.root = 저널 루트를 표준 경로로 변환하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.cloud.files.sync.root.status.could.not.be.verified = { $cloud_files } 동기화 루트 상태를 확인하지 못했습니다

journal.cli.describe.pipeline.root.filesystem.is.not.ntfs.or.refs = 파일 시스템이 { $ntfs } 또는 { $refs } 형식이 아닙니다

journal.cli.describe.pipeline.root.filesystem.type.could.not.be.verified = 파일 시스템 유형을 확인하지 못했습니다

journal.cli.describe.pipeline.root.journal.root.contains.a.reparse.point = 저널 루트에 재분석 지점이 포함되어 있습니다

journal.cli.describe.pipeline.root.journal.root.contains.an.interior.nul = 저널 루트 내부에 { $nul } 문자가 포함되어 있습니다

journal.cli.describe.pipeline.root.journal.root.has.an.invalid.portable.name = 저널 루트의 이식 가능 이름이 잘못되었습니다

journal.cli.describe.pipeline.root.journal.root.is.a.cloud.files.sync.root = 저널 루트가 { $cloud_files } 동기화 루트입니다

journal.cli.describe.pipeline.root.journal.root.is.a.reparse.point = 저널 루트가 재분석 지점입니다

journal.cli.describe.pipeline.root.journal.root.is.on.a.non.local.volume = 저널 루트가 비로컬 볼륨에 있습니다

journal.cli.describe.pipeline.root.journal.root.is.on.a.ram.disk = 저널 루트가 { $ram } 디스크에 있습니다

journal.cli.describe.pipeline.root.journal.root.is.on.removable.or.optical.media = 저널 루트가 이동식 또는 광학 미디어에 있습니다

journal.cli.describe.pipeline.root.journal.root.must.be.lexically.canonical = 저널 루트는 어휘상 표준 형식이어야 합니다

journal.cli.describe.pipeline.root.journal.root.must.use.a.fully.qualified.drive.path = 저널 루트는 전체 드라이브 경로를 사용해야 합니다

journal.cli.describe.pipeline.root.journal.root.volume.type.is.unknown = 저널 루트 볼륨 유형을 알 수 없습니다

journal.cli.describe.pipeline.root.open.filesystem.root = 파일 시스템 루트를 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.open.journal.directory = 저널 디렉터리를 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.open.journal.root = 저널 루트를 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.ancestor = 저널 루트 상위 디렉터리를 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.open.journal.root.namespace.watch = 저널 루트 네임스페이스 변경 감지를 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.open.verified.drive.root = 검증된 드라이브 루트를 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.open.verified.journal.root = 검증된 저널 루트를 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.ancestor.attributes = 저널 루트 상위 디렉터리 속성을 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.attributes = 저널 루트 속성을 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.drive.type = 저널 루트 드라이브 유형을 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.identity = 저널 루트 식별 정보를 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.attributes = 저널 루트 네임스페이스 변경 감지 속성을 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.journal.root.namespace.watch.identity = 저널 루트 네임스페이스 변경 감지 식별 정보를 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.attributes = 유지된 저널 루트 속성을 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.retained.journal.root.identity = 유지된 저널 루트 식별 정보를 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.attributes = 검증된 드라이브 루트 속성을 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.verified.drive.root.identity = 검증된 드라이브 루트 식별 정보를 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.attributes = 검증된 저널 루트 속성을 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.query.verified.journal.root.identity = 검증된 저널 루트 식별 정보를 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.read.source.file.identity = 원본 파일 식별 정보를 읽지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.restat.acquired.journal.root = 확보한 저널 루트 상태를 다시 확인하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.stat.acquired.journal.root = 확보한 저널 루트 상태를 확인하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.stat.canonical.root.component = 표준 루트 구성 요소 상태를 확인하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.stat.opened.canonical.root.component = 열린 표준 루트 구성 요소 상태를 확인하지 못했습니다: { $detail }

journal.cli.describe.pipeline.root.stat.opened.filesystem.root = 열린 파일 시스템 루트 상태를 확인하지 못했습니다: { $detail }

journal.cli.describe.pipeline.row.frame = describe 행에 { $frame_key } 항목이 없습니다

journal.cli.describe.pipeline.source.bytes = { $ocr } 원본 바이트가 변경되었습니다

journal.cli.describe.pipeline.source.changed = 반영 전에 { $ocr } 원본이 변경되었습니다

journal.cli.describe.pipeline.source.identity = { $ocr } 원본 식별 정보가 변경되었습니다

journal.cli.describe.pipeline.source.open = 여는 중 { $ocr } 원본이 변경되었습니다

journal.cli.describe.pipeline.source.plain = { $ocr } 원본이 일반 파일이 아닙니다

journal.cli.describe.pipeline.temp = describe 임시 파일을 할당하지 못했습니다

journal.cli.describe.pipeline.timestamp = describe 프레임 { $frame } 항목에 타임스탬프가 없습니다

journal.cli.describe.pipeline.windows.cleanup = { $detail }. 준비 파일 { $stage } 항목을 삭제하지 못했습니다: { $error }

journal.cli.describe.pipeline.windows.name.alternate.data.stream = 이름에 콜론이 포함되어 있습니다

journal.cli.describe.pipeline.windows.name.control = 이름에 제어 문자가 포함되어 있습니다

journal.cli.describe.pipeline.windows.name.dot.component = '.' 및 '..' 이름은 사용할 수 없습니다

journal.cli.describe.pipeline.windows.name.empty = 이름이 비어 있습니다

journal.cli.describe.pipeline.windows.name.forbidden.character = 이름에 { $windows }에서 허용하지 않는 문자가 포함되어 있습니다

journal.cli.describe.pipeline.windows.name.reserved.device = 이름이 { $windows }의 예약된 이름입니다

journal.cli.describe.pipeline.windows.name.root.or.prefix = 이름은 단일 상대 구성 요소여야 합니다

journal.cli.describe.pipeline.windows.name.separator = 이름에 경로 구분자가 포함되어 있습니다

journal.cli.describe.pipeline.windows.name.too.long = 이름이 { $encoding } 기준 { $length_limit }바이트를 초과합니다

journal.cli.describe.pipeline.windows.name.trailing.dot.or.space = 이름이 점 또는 공백으로 끝납니다

journal.cli.describe.pipeline.windows.path.already.exists = 신규 생성 중 반영 경로 상위 항목 '{ $component }' 경로가 나타났습니다

journal.cli.describe.pipeline.windows.path.classify.install.source = 설치 원본을 분류하지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.component = 반영 경로 구성 요소가 이식 가능하지 않습니다: { $detail }

journal.cli.describe.pipeline.windows.path.create.publication.path.ancestor = 반영 경로 상위 항목을 생성하지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.dot.component = 반영 경로에 '.' 또는 '..' 항목이 포함되어 있습니다

journal.cli.describe.pipeline.windows.path.drive.relative = 반영 경로가 드라이브 상대 경로입니다

journal.cli.describe.pipeline.windows.path.empty = 반영 경로가 비어 있습니다

journal.cli.describe.pipeline.windows.path.identity.changed = 유지된 수준 { $level }에서 반영 경로 식별 정보가 변경되었습니다

journal.cli.describe.pipeline.windows.path.identity.mismatch = 생성과 다시 열기 사이에 반영 경로 상위 항목 '{ $component }'의 식별 정보가 변경되었습니다

journal.cli.describe.pipeline.windows.path.interior.nul = 반영 경로 내부에 { $nul } 문자가 포함되어 있습니다

journal.cli.describe.pipeline.windows.path.missing = 반영 경로 구성 요소 '{ $component }' 항목이 존재하지 않습니다

journal.cli.describe.pipeline.windows.path.move.spelling.diverged = 반영 경로의 이동 표기가 더 이상 최종 상위 디렉터리를 가리키지 않습니다

journal.cli.describe.pipeline.windows.path.not.directory = 반영 경로 상위 항목 '{ $component }' 경로가 디렉터리가 아닙니다

journal.cli.describe.pipeline.windows.path.not.regular.file = 반영 경로 리프 '{ $component }' 항목이 일반 파일이 아닙니다

journal.cli.describe.pipeline.windows.path.open.install.source = 설치 원본을 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.ancestor = 반영 경로 상위 항목을 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.anchor = 반영 경로 앵커를 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.open.publication.path.move.spelling = 반영 경로 이동 표기를 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.path.too.long = 반영 경로가 확장 길이 한도를 초과합니다

journal.cli.describe.pipeline.windows.path.query.install.path.attributes = 설치 경로 속성을 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.query.install.source.identity = 설치 원본 식별 정보를 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.attributes = 반영 경로 속성을 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.query.publication.path.identity = 반영 경로 식별 정보를 조회하지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.reopen.publication.path.ancestor = 반영 경로 상위 항목을 다시 열지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.reparse.point = 반영 경로 상위 항목 '{ $component }' 경로가 재분석 지점입니다

journal.cli.describe.pipeline.windows.path.resolve.publication.path.current.directory = 반영 경로의 현재 디렉터리를 확인하지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.revalidate.install.source.after.classification = 분류 후 설치 원본을 재검증하지 못했습니다: { $detail }

journal.cli.describe.pipeline.windows.path.root.only = 반영 경로가 대상 없는 드라이브 루트입니다

journal.cli.describe.pipeline.windows.path.rooted.without.drive = 반영 경로가 드라이브 없이 루트부터 시작합니다

journal.cli.describe.pipeline.windows.path.unc.or.device.prefix = 반영 경로에 { $unc } 또는 장치 접두사가 있습니다

journal.cli.describe.pipeline.windows.path.unstable = 반영 경로에 { $manager } 볼륨 { $guid } 값이 없습니다: { $detail }

journal.cli.describe.pipeline.withdraw = 화면 { $ocr } 텍스트 철회를 준비하지 못했습니다: { $detail }

journal.cli.describe.settings.finite = { $setting } 설정은 유한한 숫자여야 합니다

journal.cli.describe.settings.importance = { $setting } 설정은 { $ignore }, { $low }, { $normal }, { $high } 중 하나여야 합니다

journal.cli.describe.settings.object = { $setting } 설정은 객체여야 합니다

journal.cli.describe.settings.string = { $setting } 설정은 문자열이어야 합니다

journal.cli.describe.settings.strings = { $setting } 설정은 문자열 배열이어야 합니다

journal.cli.describe.settings.uint = { $setting } 설정은 부호 없는 32비트 정수여야 합니다

journal.cli.describe.stored.error.empty = { $category }의 Markdown 응답이 비어 있습니다

journal.cli.describe.stored.error.incomplete = 추출이 완료되지 않았습니다

journal.cli.describe.stored.error.invalid = 잘못된 { $format } 응답

journal.cli.describe.stored.error.invalid.category = { $category }의 { $format } 응답이 잘못되었습니다: { $error }

journal.cli.describe.stored.error.resize = 추출 프레임 크기를 조정하지 못했습니다

journal.cli.describe.stored.error.schema = { $category }의 스키마 유효성 검사 실패

journal.cli.describe.stored.error.schema.detail = { $category }의 스키마 유효성 검사 실패: { $errors }

journal.cli.describe.stored.error.truncated = { $category }의 Markdown 응답이 잘렸습니다

journal.cli.describe.stored.note.bounded = [{ $mark }: 저널 저장 전에 추출 출력을 제한했습니다 - 비정상 길이를 정리/절단함]

journal.cli.describe.stored.note.ocr = 화면에서 인식된 텍스트입니다. 인식 오류가 있을 수 있습니다. 화면에 보였던 내용이며, 읽거나 입력하거나 한 행동을 뜻하지 않습니다. 비밀번호 및 기타 비밀 정보 가림 처리는 가능한 범위에서 수행되며, 화면 설명에서 제외한 내용은 이 텍스트에서 제거되지 않습니다.

journal.cli.describe.stored.ocr.heading = { $clock } · { $category }

journal.cli.describe.usage.argument.unknown = usage: { $syntax }{ $line_break }{ $command }: 오류: 알 수 없는 인수: { $argument }

journal.cli.describe.usage.backfill.arguments = usage: { $syntax }{ $line_break }{ $command }: 오류: 지난 사진의 얼굴 처리에는 { $arguments } 인수가 필요합니다

journal.cli.describe.usage.backfill.budget = usage: { $syntax }{ $line_break }{ $command }: 오류: 지난 사진의 얼굴 처리 한도가 허용 범위를 벗어났습니다

journal.cli.describe.usage.backfill.desktop = usage: { $syntax }{ $line_break }{ $command }: 오류: 지난 사진의 얼굴 처리는 데스크톱 저널에서만 사용할 수 있습니다

journal.cli.describe.usage.describe.repeated = usage: { $syntax }{ $line_break }{ $command }: 오류: { $describe_flag } 플래그를 두 번 이상 지정했습니다

journal.cli.describe.usage.file.extra = usage: { $syntax }{ $line_break }{ $command }: 오류: 동영상 경로는 하나만 지정할 수 있습니다

journal.cli.describe.usage.file.required = usage: { $syntax }{ $line_break }{ $command }: 오류: 다음 인수가 필요합니다: { $file }

journal.cli.describe.usage.frames.repeated = usage: { $syntax }{ $line_break }{ $command }: 오류: { $frames_only_flag } 플래그를 두 번 이상 지정했습니다

journal.cli.describe.usage.help = usage: { $syntax }

journal.cli.describe.usage.help.extra = usage: { $syntax }{ $line_break }{ $command }: 오류: { $help_flag } 플래그는 다른 인수를 받지 않습니다

journal.cli.describe.usage.jobs.positive = usage: { $syntax }{ $line_break }{ $command }: 오류: { $jobs_flag } 플래그에는 양의 정수가 필요합니다

journal.cli.describe.usage.jobs.repeated = usage: { $syntax }{ $line_break }{ $command }: 오류: { $jobs_flag } 플래그를 두 번 이상 지정했습니다

journal.cli.describe.usage.journal.path = usage: { $syntax }{ $line_break }{ $command }: 오류: { $journal_flag } 플래그에는 경로가 필요합니다

journal.cli.describe.usage.journal.repeated = usage: { $syntax }{ $line_break }{ $command }: 오류: { $journal_flag } 플래그를 두 번 이상 지정했습니다

journal.cli.describe.usage.mode.required = usage: { $syntax }{ $line_break }{ $command }: 오류: { $frames_only_flag } 또는 { $describe_flag } 중 정확히 하나가 필요합니다

journal.cli.describe.usage.redo.mode = usage: { $syntax }{ $line_break }{ $command }: 오류: { $redo_flag } 플래그에는 { $describe_flag } 플래그가 필요합니다

journal.cli.describe.usage.redo.repeated = usage: { $syntax }{ $line_break }{ $command }: 오류: { $redo_flag } 플래그를 두 번 이상 지정했습니다

journal.cli.describe.usage.registry.extra = usage: { $syntax }{ $line_break }{ $command }: 오류: { $category_registry_flag } 플래그는 다른 인수를 받지 않습니다

journal.cli.describe.usage.version.extra = usage: { $syntax }{ $line_break }{ $command }: 오류: { $version_flag } 플래그는 다른 인수를 받지 않습니다

journal.cli.host.arguments.invalid = { $command }: 오류: 잘못된 인수

journal.cli.host.backfill.facet.ids.help = usage: { $syntax }{ $line_break }{ $line_break }모든 패싯 선언에서 누락된 { $term } 식별자를 채웁니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_4 }채워 넣은 패싯 ID를 디스크에 쓰기 (기본값은 시험 실행){ $line_break }

journal.cli.host.backfill.facet.ids.solstone.journal.backfill.facet.ids.error = { $command_solstone_journal_backfill_facet_ids }: 오류: { $error }

journal.cli.host.backfill.facet.ids.usage = usage: { $syntax }{ $line_break }

journal.cli.host.backfill.facets.applied = { $scanned_quantity ->
    *[other] { $backfilled_quantity ->
        *[other] 패싯 { $scanned }개를 확인했으며, { $backfilled }개에 ID를 채워 넣었습니다.
        }
    }

journal.cli.host.backfill.facets.dry = { $scanned_quantity ->
    *[other] { $backfilled_quantity ->
        *[other] 시험 실행: 패싯 { $scanned }개를 확인했습니다. { $backfilled }개에 ID가 필요합니다 (적용하려면 { $literal_commit } 전달).
        }
    }

journal.cli.host.check.help = usage: { $syntax }{ $line_break }{ $line_break }함께 제공되는 로컬 저널 모델의 준비 상태 판정.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }에이전트용으로 준비 상태 판정을 { $term } 형식으로 출력{ $line_break }

journal.cli.host.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.config.admit.rewrite.identity.admission = solstone journal config: 식별 정보 진입 심사가 거부되었습니다: { $error }

journal.cli.host.config.admit.rewrite.identity.owner = solstone journal config: 홈 디렉터리를 사용하지 못했습니다: { $error }

journal.cli.host.config.admit.rewrite.identity.root = solstone journal config: 식별 정보 루트가 거부되었습니다: { $error }

journal.cli.host.config.admit.rewrite.path = solstone journal config: 저널 경로가 거부되었습니다: { $error }

journal.cli.host.config.corrupt.settings.file.at.path.couldn = { $path } 경로의 설정 파일을 읽지 못했습니다. 설정은 변경되지 않았습니다. 파일을 복구하거나 백업에서 { $literal_1 } 파일을 복원한 다음 다시 시도하세요.

journal.cli.host.config.cross.filesystem.cannot.move.across.filesystems.filesystem = solstone journal config: 거부됨: 파일 시스템 간에는 이동할 수 없습니다 (파일 시스템 ID: { $source_device }, { $target_device }). '{ $literal_1 }' 명령으로 내 저널을 중지하고 저널 폴더를 새 경로로 복사한 뒤 { $literal_3 } 옵션을 사용하고, '{ $literal_2 }' 명령으로 다시 시작하세요

journal.cli.host.config.decide.move.requires.not.active.target = solstone journal config: 거부됨: { $literal_3 } 옵션에는 비활성 상태의 대상이 필요합니다. 현재 상태는 { $current_state }, 대상 상태는 { $target_state }입니다. 유효한 플래그: { $literal_1 }, { $literal_2 }

journal.cli.host.config.execute.already.set.path = solstone journal config: 저널이 이미 { $path } 경로로 설정되어 있습니다

journal.cli.host.config.execute.before.mutation = solstone journal config: 변경 전에 거부되었습니다: { $error }

journal.cli.host.config.execute.warning.force.bypasses.confirmation.and = solstone journal config: 경고: { $literal_1 } 옵션은 확인 절차와 대상 활성 여부 검사를 건너뜁니다

journal.cli.host.config.existing.target.move.target.already.exists.path = solstone journal config: 거부됨: 이동 대상이 이미 존재합니다: { $path }

journal.cli.host.config.help = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_10 }설정된 저널 경로와 소스 표시{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_2 }이 설치에서 사용하는 저널 경로 변경{ $line_break }

journal.cli.host.config.identity.root.from.current.executable = solstone journal config: { $error }

journal.cli.host.config.journal.path.contains.shell.active.character = solstone journal config: 거부됨: 저널 경로에 셸에서 해석되는 문자가 포함되어 있습니다: { $path }

journal.cli.host.config.journal.path.source.tree.fallback.path = solstone journal config: 거부됨: { $path } 경로는 소스 트리 기본 대체 경로이지만 현재 소스 체크아웃이 아닙니다

journal.cli.host.config.maybe.restart.current.service.could.not.restart.service.at = 원래 저널 폴더에서 서비스를 다시 시작하지 못했습니다

journal.cli.host.config.missing.current.move.source.does.not.exist = solstone journal config: 거부됨: 이동 원본이 존재하지 않습니다: { $path }

journal.cli.host.config.missing.parent.move.target.parent.does.not = solstone journal config: 거부됨: 이동 대상 상위 디렉터리가 존재하지 않습니다: { $directory }

journal.cli.host.config.overlap = solstone journal config: 거부됨: { $target } 경로가 현재 저널 폴더 { $current } 경로와 겹칩니다

journal.cli.host.config.plan.action.action = 작업:  { $action }

journal.cli.host.config.plan.current.left.intact.re.adopt = 현재 저널은 그대로 유지됩니다. 나중에 다시 연결하려면: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.plan.current.path.state = 현재: { $path } ({ $state })

journal.cli.host.config.plan.dry.run.yes.nothing.will = 시험 실행: 예. 아무것도 변경되지 않습니다

journal.cli.host.config.plan.filesystem.different.devices = 파일 시스템: 서로 다른 장치

journal.cli.host.config.plan.filesystem.same.device = 파일 시스템: 같은 장치

journal.cli.host.config.plan.move = 이동

journal.cli.host.config.plan.plan.summary = { $literal_1 } - 계획 요약

journal.cli.host.config.plan.proceed = 진행

journal.cli.host.config.plan.re.run.with.yes.proceed = 진행하려면 { $literal_1 } 옵션을 붙여 다시 실행하세요

journal.cli.host.config.plan.switch = 전환

journal.cli.host.config.plan.target.path.state = 대상:  { $path } ({ $state })

journal.cli.host.config.preflight.coordinates.saved.location.not.recognized.or = 저장된 저널 위치를 인식할 수 없거나 읽지 못했습니다. 설정은 변경되지 않았습니다

journal.cli.host.config.preflight.coordinates.settings.could.not.be.read = 설정 내용을 읽지 못했습니다. 설정은 변경되지 않았습니다: { $error }

journal.cli.host.config.prepare.folder.relocation.requires.managed.posix = 저널 폴더를 옮기려면 관리형 { $literal_1 } 설치가 필요합니다

journal.cli.host.config.read.wrapper.targets.cannot.read.path.e = solstone journal config: 거부됨: { $path } 경로를 읽지 못했습니다: { $e }

journal.cli.host.config.read.wrapper.targets.location.changed.while.this.command = 이 명령이 대기하는 동안 저널 위치가 변경되었습니다. 폴더 변경을 다시 시도하세요

journal.cli.host.config.refusal.current.current.state.and.target = solstone journal config: 거부됨: 현재 상태는 { $current_state }, 대상 상태는 { $target_state }입니다. 유효한 플래그: { $flags }

journal.cli.host.config.rewrite.preflighted.with.path.not.utf8 = 저널 경로가 올바른 { $literal_1 } 형식이 아닙니다

journal.cli.host.config.run.move.could.not.stop.service.before = solstone journal config: 이동 전에 서비스를 중지하지 못했습니다 ({ $error })

journal.cli.host.config.run.move.could.not.stop.service.before.stop.service.before.move = solstone journal config: 이동 전에 서비스를 중지하지 못했습니다

journal.cli.host.config.run.move.move.failed.e = solstone journal config: 이동 실패: { $e }

journal.cli.host.config.run.move.moved.wrapper.updated.service.restarted = 저널을 이동했습니다. 래퍼를 업데이트했습니다. 서비스를 다시 시작했습니다.

journal.cli.host.config.run.move.remains.at.target.could.not = 저널은 { $target } 경로에 그대로 남아 있습니다. 새 위치 저장을 끝내지 못했습니다: { $e }. 다시 시도: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.remains.at.target.retry.path = 저널은 { $target } 경로에 그대로 남아 있습니다. 다시 시도: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.move.service.installed.but.not.running = 서비스가 설치되어 있지만 실행 중이 아닙니다. 저널을 이동했습니다. 래퍼를 업데이트했습니다.

journal.cli.host.config.run.move.service.not.installed.moved.wrapper = 서비스가 설치되어 있지 않습니다. 저널을 이동했습니다. 래퍼를 업데이트했습니다.

journal.cli.host.config.run.move.wrapper.updated.target.but.service = 래퍼를 { $target } 경로로 업데이트했지만 서비스 시작에 실패했습니다. 직접 다시 시작하세요

journal.cli.host.config.run.switch.cannot.create.path.e = solstone journal config: 거부됨: { $path } 경로를 생성하지 못했습니다: { $e }

journal.cli.host.config.run.switch.cannot.inspect.managed.wrappers = solstone journal config: 거부됨: 관리형 래퍼를 검사하지 못했습니다: { $error }

journal.cli.host.config.run.switch.cannot.lock.managed.wrappers = solstone journal config: 거부됨: 관리형 래퍼를 잠그지 못했습니다: { $error }

journal.cli.host.config.run.switch.could.not.finish.saving.new = 새 저널 위치 저장을 끝내지 못했습니다: { $message }. 다시 시도: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.finish.saving.new.journal.path.switch.yes = 새 저널 위치 저장을 끝내지 못했습니다: { $e }. 다시 시도: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.could.not.stop.service.before = 저널 폴더를 변경하기 전에 서비스를 중지하지 못했습니다

journal.cli.host.config.run.switch.now.at.target.could.not = 내 저널은 이제 { $target } 경로에 있습니다. 서비스 업데이트에 실패했습니다: { $error }. 다시 시도: { $literal_1 } { $path } { $literal_2 } { $literal_3 }

journal.cli.host.config.run.switch.service.installed.but.not.running = 서비스가 설치되어 있지만 실행 중이 아닙니다. 래퍼를 업데이트했습니다.

journal.cli.host.config.run.switch.service.not.installed.wrapper.updated = 서비스가 설치되어 있지 않습니다. 래퍼를 업데이트했습니다.

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service = solstone journal config: 래퍼를 { $target } 경로로 다시 썼지만 저널 서비스 다시 시작을 실행하지 못했습니다 ({ $error }). 직접 다시 시작하세요

journal.cli.host.config.run.switch.wrapper.rewritten.target.but.service.investigate.and.restart.manually = solstone journal config: 래퍼를 { $target } 경로로 다시 썼지만 '{ $literal_1 }' 명령이 종료 코드 { $code } 상태로 종료되었습니다. 원인을 확인하고 직접 다시 시작하세요

journal.cli.host.config.run.switch.wrapper.updated.service.restarted = 래퍼를 업데이트했습니다. 서비스를 다시 시작했습니다.

journal.cli.host.config.run.unsupported.folder.service.action = 지원하지 않는 저널 폴더 서비스 작업

journal.cli.host.config.service.summary.service.installed.and.running.will = 서비스: 설치되어 실행 중. 중지, 이동, 래퍼 다시 쓰기, 다시 시작 예정

journal.cli.host.config.service.summary.service.installed.and.running.will.will.rewrite.wrapper.restart = 서비스: 설치되어 실행 중. 래퍼 다시 쓰기, 다시 시작 예정

journal.cli.host.config.service.summary.service.installed.but.not.running = 서비스: 설치되어 있지만 실행 중이 아님. 이동 및 래퍼 다시 쓰기 예정

journal.cli.host.config.service.summary.service.installed.but.not.running.running.will.rewrite.wrapper = 서비스: 설치되어 있지만 실행 중이 아님. 래퍼 다시 쓰기 예정

journal.cli.host.config.service.summary.service.not.installed.will.move = 서비스: 설치되어 있지 않음. 이동 및 래퍼 다시 쓰기 예정

journal.cli.host.config.service.summary.service.not.installed.will.rewrite = 서비스: 설치되어 있지 않음. 래퍼 다시 쓰기 예정

journal.cli.host.config.show.next.next = 다음: { $next }

journal.cli.host.config.show.source.built.in.default = 기본값 ({ $literal_1 })

journal.cli.host.config.show.source.source.tree.fallback = 소스 트리 대체 경로

journal.cli.host.config.show.source.user.toml = 사용자 설정 ({ $literal_1 })

journal.cli.host.config.state.active = 활성

journal.cli.host.config.state.not.active = 비활성

journal.cli.host.config.usage = usage: { $syntax }{ $line_break }{ $spaces_7 }{ $syntax_4 }{ $line_break }

journal.cli.host.config.wrapper.next.move.path.aside.then.run = { $path } 항목을 따로 옮긴 다음 '{ $literal_1 }' 명령을 실행하세요

journal.cli.host.config.wrapper.refusal.wrapper.not.managed.wrapper.run = solstone journal config: 거부됨: { $wrapper } 파일은 관리형 래퍼가 아닙니다 (먼저 '{ $literal_1 }' 명령으로 래퍼를 설치하세요)

journal.cli.host.contract.build.bundle.browser.schema.bytes.diverged.from = contract: 브라우저 스키마 바이트가 { $literal_1 } 내용과 다릅니다

journal.cli.host.contract.build.bundle.cannot.read.browser.schema.path = contract: 브라우저 스키마 { $path } 파일을 읽지 못했습니다: { $error }

journal.cli.host.contract.build.bundle.invalid.json.schema.path = contract: { $path } 경로의 { $literal_1 } 스키마가 잘못되었습니다: { $error }

journal.cli.host.contract.build.bundle.missing.required.schema.sources.sources = contract: 필수 스키마 소스가 없습니다: { $sources }

journal.cli.host.contract.build.bundle.path.duplicate.format.id.format = contract: { $path }: 중복된 저널 규약 형식 ID '{ $format_id }'

journal.cli.host.contract.build.bundle.path.format.id.must.be = contract: { $path }: { $literal_1 } 값은 문자열이어야 합니다

journal.cli.host.contract.build.bundle.schema.must.be.json.object = contract: 스키마는 { $literal_1 } 객체여야 합니다: { $path }

journal.cli.host.contract.build.help = usage: { $syntax }{ $line_break }{ $line_break }저널 규약 번들을 빌드합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_15 }쓰지 않고 번들이 최신 상태인지 확인{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }규약 체크아웃 또는 설치된 패키지 루트{ $line_break }

journal.cli.host.contract.build.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.check.help = usage: { $syntax }{ $line_break }{ $line_break }번들과 저널 파일을 스키마와 대조하여 확인합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }검증할 추가 저널 루트 (반복 지정 가능){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_11 }규약 체크아웃 또는 설치된 패키지 루트{ $line_break }

journal.cli.host.contract.check.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.classify.breaking.changes.bundle.malformed = solstone journal contract 번들의 형식이 잘못되었습니다

journal.cli.host.contract.classify.breaking.changes.format.removed.format = { $format }: 제거된 형식

journal.cli.host.contract.classify.breaking.changes.format.removed.key.field.field = { $format }: 제거된 키 필드 '{ $field }'

journal.cli.host.contract.classify.breaking.changes.format.removed.producer.path.path = { $format }: 제거된 생성 경로 '{ $path }'

journal.cli.host.contract.discover.schema.sources.path.missing.meta = contract: { $path }: { $contract_meta } 항목이 없습니다

journal.cli.host.contract.fixture.journal.fixture.missing.path = contract: 테스트용(fixture) 저널이 없습니다: { $path }

journal.cli.host.contract.format.errors.invalid.json.schema = 잘못된 { $literal_1 } 스키마: { $error }

journal.cli.host.contract.from.root.package.tree.not.found.path = contract: solstone 패키지 트리를 찾지 못했습니다: { $path }

journal.cli.host.contract.help = usage: { $syntax }{ $line_break }{ $line_break }저널 규약 번들을 빌드하고 검증합니다.{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_15 }규약 번들 빌드{ $line_break }{ $spaces_4 }{ $subcommand_8 }{ $spaces_15 }번들과 저널 파일 확인{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.contract.load.json.invalid.json.in.path = contract: { $path } 경로의 { $literal_1 } 형식이 잘못되었습니다: { $error }

journal.cli.host.contract.metadata.path.allowed.producers.must.be = contract: { $path }: { $literal_1 } 값은 목록이어야 합니다

journal.cli.host.contract.metadata.path.key.fields.must.be = contract: { $path }: { $literal_1 } 값은 목록이어야 합니다

journal.cli.host.contract.metadata.path.missing.metadata.key = contract: { $path }: 규약 메타데이터가 없습니다: { $key }

journal.cli.host.contract.resolve.could.not.inspect.current.executable = contract: 현재 실행 파일을 검사하지 못했습니다: { $error }

journal.cli.host.contract.resolve.from.executable.could.not.locate.installed.package = contract: { $path } 경로에서 설치된 solstone 패키지 또는 소스 체크아웃을 찾지 못했습니다

journal.cli.host.contract.run.build.cannot.create.bundle.directory = contract: 번들 디렉터리를 생성하지 못했습니다: { $error }

journal.cli.host.contract.run.build.cannot.write.path = contract: { $path } 파일을 쓰지 못했습니다: { $error }

journal.cli.host.contract.run.build.path.stale.run.build = { $path } 파일이 최신이 아닙니다. `{ $literal_1 }` 명령을 실행하세요

journal.cli.host.contract.run.build.wrote.path = { $path } 파일을 썼습니다

journal.cli.host.contract.run.check.bundle.artifact.missing.path = contract: 번들 결과물이 없습니다: { $path }

journal.cli.host.contract.run.check.no.covered.files.found.under = contract: { $path } 아래에 규약 대상 파일이 없습니다

journal.cli.host.contract.run.check.tree.not.found.path.expected = contract: 저널 트리를 찾지 못했습니다: { $path } (예상 위치: { $expected })

journal.cli.host.contract.usage = usage: { $syntax }{ $line_break }

journal.cli.host.contract.validate.contract.file.unsupported.file.kind.kind = 지원하지 않는 규약 파일 종류: { $kind }

journal.cli.host.contract.validate.headered.jsonl.headered.jsonl.requires.header.line = { $literal_1 } 형식에는 헤더 줄이 필요합니다

journal.cli.host.contract.validate.headered.jsonl.invalid.utf8 = 잘못된 { $literal_1 }: { $error }

journal.cli.host.contract.validate.headered.jsonl.line.must.be.json.object = 줄은 { $literal_1 } 객체여야 합니다

journal.cli.host.contract.validate.headered.jsonl.missing.schema.definition = 스키마 정의가 없습니다

journal.cli.host.contract.validate.json.invalid.json = 잘못된 { $literal_1 }: { $error }

journal.cli.host.contract.validated = { $quantity ->
    *[other] { $root } 아래의 규약 대상 파일 { $display_count }개를 검증했습니다
    }

journal.cli.host.contract.walk.four.levels.cannot.read.entry = contract: 저널 항목을 읽지 못했습니다: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.path = contract: { $path } 파일을 읽지 못했습니다: { $error }

journal.cli.host.contract.walk.schema.files.cannot.read.schema.entry = contract: 스키마 항목을 읽지 못했습니다: { $error }

journal.cli.host.convey.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } 웹 인터페이스{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }서비스할 포트{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_2 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_4 }디버그 로깅 활성화{ $line_break }

journal.cli.host.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.cortex.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } { $term_4 } 처리 모듈 관리자{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_2 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_4 }디버그 로깅 활성화{ $line_break }

journal.cli.host.cortex.service.cortex.service.failed = cortex 서비스 실패: { $error }

journal.cli.host.cortex.usage = usage: { $syntax }{ $line_break }

journal.cli.host.down.help = usage: { $syntax }{ $line_break }{ $line_break }저널 서비스를 중지합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.facet.candidates.help = usage: { $syntax }{ $line_break }{ $line_break }반복되는 패싯 검토 후보를 저장합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }디버그 로깅 활성화{ $line_break }

journal.cli.host.facet.candidates.recorded = { $quantity ->
    *[other] 패싯 후보 { $display_count }개를 저장/업데이트했습니다.
    }

journal.cli.host.facet.candidates.run.facet.candidates = solstone journal facet-candidates: 오류: { $error }

journal.cli.host.facet.candidates.run.facet.candidates.root.path.not = solstone journal facet-candidates: 오류: 저널 루트 { $path } 경로가 디렉터리가 아닙니다

journal.cli.host.facet.candidates.usage = usage: { $syntax }{ $line_break }

journal.cli.host.grab.help = usage: { $syntax }{ $line_break }{ $line_break }확인된 화면 이미지를 차례로 살펴보고 선택적으로 프레임 이미지를 씁니다.{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_11 }경로 토큰: { $path_tokens }{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_6 }선택한 프레임 이미지를 여기에 씁니다 ({ $extension }, { $extension_12 }, { $extension_13 } 또는{ $line_break }{ $spaces_17 }{ $extension_15 }).{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_8 }기존 출력 경로 교체{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_9 }표 또는 일반 출력 대신 { $term } 출력{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_2 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_4 }디버그 로깅 활성화{ $line_break }

journal.cli.host.grab.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.callosum.clients = { $quantity ->
    *[other] Callosum: 클라이언트 { $clients }개
    }

journal.cli.host.health.ced.ready = ced.cpp 소리 태그 엔진과 모델이 준비되었습니다

journal.cli.host.health.ced.unsupported = ced 설치: 지원하지 않는 플랫폼 { $os }/{ $arch }. ced 소리 태그 자산을 건너뜁니다

journal.cli.host.health.crash.attempts = { $quantity ->
    *[other] { $space_2 }{ $name } 다시 시작 시도 { $attempts }회
    }

journal.cli.host.health.crash.reason = { $quantity ->
    *[other] { $space_2 }{ $name } 다시 시작 시도 { $attempts }회{ $space_2 }{ $reason }
    }

journal.cli.host.health.crashed = { $line_break }비정상 종료됨:{ $line_break }

journal.cli.host.health.heartbeat.ok = 하트비트: 정상{ $line_break }

journal.cli.host.health.heartbeat.stale = { $line_break }하트비트: 오래됨 ({ $stale })

journal.cli.host.health.held = { $space_2 }보류됨 { $partition } { $reason }

journal.cli.host.health.help = usage: { $syntax }{ $line_break }{ $line_break }유지된 슈퍼바이저 서비스 상태를 표시합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }디버그 출력 활성화{ $line_break }

journal.cli.host.health.logs.help = usage: { $syntax }{ $line_break }{ $line_break }운영 서비스 로그를 확인합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_18 }표시할 줄 수 (기본값: 5){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_20 }로그 출력 따라가기{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }{ $argument } 이후(포함)의 행 표시{ $line_break }{ $spaces_2 }{ $option_13 }{ $spaces_8 }특정 서비스의 행 표시{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $argument_16 } 일치 행 표시{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }디버그 출력 활성화{ $line_break }

journal.cli.host.health.logs.usage = usage: { $syntax }{ $line_break }

journal.cli.host.health.media.absent = 미디어 프로세서: 보고 없음

journal.cli.host.health.media.depth.stale = 미디어 프로세서: { $depth }개 대기 중 (오래됨, 마지막 비콘 이후 { $seconds }초)

journal.cli.host.health.media.idle = 미디어 프로세서: 대기 중

journal.cli.host.health.media.pending = 미디어 프로세서: { $depth }개 대기 중

journal.cli.host.health.media.stale = 미디어 프로세서: 오래됨 (마지막 비콘 이후 { $seconds }초)

journal.cli.host.health.not.running = 연결할 수 없습니다: 내 저널이 실행 중이 아닙니다{ $line_break }

journal.cli.host.health.queue = { $space_2 }대기열에 있음 { $name } { $count }

journal.cli.host.health.queue.hold = { $space_2 }대기열 보류 { $reason } { $details }

journal.cli.host.health.rfdetr.assets = RF-DETR 자산을 사용할 수 없어 객체 감지가 일부 작동하지 않습니다. 화면 설명은 계속됩니다. RF-DETR 자산을 확인하거나 복구하려면 `{ $command }` 명령을 실행하세요.

journal.cli.host.health.rfdetr.package = 객체 감지를 사용할 수 없습니다. 내 저널을 복구하거나 다시 설치하세요.

journal.cli.host.health.rfdetr.ready = rf-detr.cpp 객체 감지 엔진과 모델이 준비되었습니다

journal.cli.host.health.rfdetr.unsupported = rf-detr 설치: 지원하지 않는 플랫폼 { $os }/{ $arch }. rf-detr 객체 감지 자산을 건너뜁니다

journal.cli.host.health.runtime = 연결할 수 없습니다: 시스템 상태 런타임을 사용할 수 없습니다: { $message }{ $line_break }

journal.cli.host.health.service.days = { $space_2 }{ $name } pid { $pid }{ $space_2 }가동 시간 { $days }일

journal.cli.host.health.service.days.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }가동 시간 { $days }일 { $hours }시간

journal.cli.host.health.service.days.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }가동 시간 { $days }일 { $hours }시간 { $minutes }분

journal.cli.host.health.service.days.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }가동 시간 { $days }일 { $minutes }분

journal.cli.host.health.service.hours = { $space_2 }{ $name } pid { $pid }{ $space_2 }가동 시간 { $hours }시간

journal.cli.host.health.service.hours.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }가동 시간 { $hours }시간 { $minutes }분

journal.cli.host.health.service.minutes = { $space_2 }{ $name } pid { $pid }{ $space_2 }가동 시간 { $minutes }분

journal.cli.host.health.service.seconds = { $space_2 }{ $name } pid { $pid }{ $space_2 }가동 시간 { $seconds }초

journal.cli.host.health.services = 서비스:{ $line_break }

journal.cli.host.health.socket.encoding = 연결할 수 없습니다: callosum 소켓 경로가 올바른 UTF-8 형식이 아닙니다{ $line_break }

journal.cli.host.health.socket.inspect = 연결할 수 없습니다: callosum 소켓을 검사할 수 없습니다: { $reason }{ $line_break }

journal.cli.host.health.socket.missing = 연결할 수 없습니다: { $path } 경로에서 callosum 소켓을 찾지 못했습니다{ $line_break }

journal.cli.host.health.socket.type = 경로가 Unix 소켓이 아닙니다

journal.cli.host.health.status.error = 연결할 수 없습니다: 슈퍼바이저 상태 오류: { $service }: { $reason }{ $line_break }

journal.cli.host.health.status.invalid = 연결할 수 없습니다: 슈퍼바이저가 { $path } 경로에서 잘못된 상태 페이로드를 보냈습니다

journal.cli.host.health.task.running = { $space_2 }{ $name } { $duration }초

journal.cli.host.health.task.slow = { $space_2 }{ $name } { $duration }초{ $space_2 }느림 (한도 { $limit }초)

journal.cli.host.health.task.stuck = { $space_2 }{ $name } { $duration }초{ $space_2 }멈춤 (한도 { $limit }초)

journal.cli.host.health.tasks = 작업:{ $line_break }

journal.cli.host.health.tasks.empty = 작업: 없음{ $line_break }

journal.cli.host.health.timeout = 슈퍼바이저 상태 대기 시간이 초과되었습니다 (10초){ $line_break }

journal.cli.host.health.timeout.malformed.frames = { $quantity ->
    *[other] 슈퍼바이저 상태 대기 시간이 초과되었습니다 (10초, 형식이 잘못된 프레임 { $count }개 버림){ $line_break }
    }

journal.cli.host.health.usage = usage: { $syntax }{ $line_break }

journal.cli.host.heartbeat.error = { $command }: { $detail }

journal.cli.host.heartbeat.help = usage: { $syntax }{ $line_break }{ $line_break }결정론적 시스템 상태 복구 회차 실행{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_5 }최근 실행 여부와 관계없이 전체 확인 실행{ $line_break }

journal.cli.host.heartbeat.oplog = 하트비트 oplog를 생성하지 못했습니다: { $detail }

journal.cli.host.heartbeat.usage = usage: { $syntax }{ $line_break }

journal.cli.host.hosted.service.hosted.service.admission.refused = 호스팅 { $service } 서비스 진입 심사가 거부되었습니다: { $error }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.day = 가져오기 날짜 안내를 표시하지 못했습니다: { $error }{ $line_break }

journal.cli.host.importer.desktop.run.resolved.could.not.show.import.size = 가져오기 크기를 표시하지 못했습니다: { $error }{ $line_break }

journal.cli.host.install.models.coreml.disclosure.parakeet.assets.downloading.parakeet.tdt = parakeet 자산: { $literal_2 }에서 { $model } { $literal_4 } 모델({ $literal_3 })을 다운로드하는 중입니다. { $literal_1 } 파일을 참조하세요.

journal.cli.host.install.models.help.v2 = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }{ $line_break }{ $term }에서 함께 제공되는 { $argument } 모델(로컬 { $argument_8 } 및 함께 제공되는{ $line_break }{ $term_9 }{ $path } 자산)을 설치하고 검증합니다. 기본 동작은 로컬 { $argument_8 } 결과물을 확인하고{ $line_break }없으면 가져오며, { $flag } 옵션은 다시 가져오고, { $flag_12 } 옵션은 검증만 수행한 뒤{ $line_break }문제가 있으면 0이 아닌 코드로 종료합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_15 }가져오지 않고 함께 제공되는 자산과 로컬 { $argument_8 } 결과물을{ $line_break }{ $spaces_24 }검증합니다.{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_15 }준비 상태를 무시하고 로컬 { $argument_8 } 결과물을 다시 가져와{ $line_break }{ $spaces_24 }검증합니다.{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_7 }저널 준비 상태에 필요한 함께 제공되는 모델만 설치하거나{ $line_break }{ $spaces_24 }검증합니다. 선택 사항인 제공업체는 가져오지 않습니다.{ $line_break }{ $spaces_2 }{ $flag_23 } { $choices }{ $line_break }{ $spaces_24 }설치하거나 검증할 저널 변형. { $literal } 값은 { $literal_27 }{ $path_28 } 환경에서{ $line_break }{ $spaces_24 }{ $argument_26 } 값을 따르고, 그 뒤 { $literal } 방식으로 감지합니다.{ $line_break }

journal.cli.host.install.models.install.required.rfdetr.rf.detr.install.unsupported.platform = { $literal_1 } 설치: 지원하지 않는 플랫폼 { $os }/{ $arch }. { $literal_1 } 객체 감지 자산을 건너뜁니다

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.percent = parakeet 모델 { $model_name }: { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.parakeet.model.model.name.verifying = parakeet 모델 { $model_name }: 다운로드 검증 중

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.download.starting = parakeet 설정: 다운로드 시작 중

journal.cli.host.install.models.install.with.live.progress.parakeet.setup.downloading.required.files = parakeet 설정: 필수 파일 다운로드 중 { $percent }% ({ $received } / { $total } MB)

journal.cli.host.install.models.install.with.live.progress.preparing.parakeet.speech.model.model = parakeet 음성 인식 모델 준비 중: { $model_name }

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.model = { $literal_1 } 확인 실패: { $path } 경로에 모델이 없습니다

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name = { $literal_1 } 확인 실패: { $path } 경로에 { $name } 파일이 없습니다

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.name.not.executable.at.path = { $literal_1 } 확인 실패: { $path } 경로의 { $name } 파일이 실행 가능하지 않습니다

journal.cli.host.install.models.parakeet.ready.parakeet.cpp.check.failed.record = { $literal_1 } 확인 실패: 음성 인식 모델의 설치 기록이 없거나 읽을 수 없거나 { $path } 파일과 일치하지 않습니다. 복구하려면 `{ $install_command }` 명령을 실행하세요.

journal.cli.host.install.models.parakeet.ready.parakeet.model.path.missing = parakeet 모델 경로 없음

journal.cli.host.install.models.parakeet.ready.parakeet.path.missing = parakeet 경로 없음

journal.cli.host.install.models.parakeet.without.download.parakeet.install.unsupported.platform.os = parakeet 설치: 지원하지 않는 플랫폼 { $os }/{ $arch }. 지원 플랫폼: { $literal_1 }, { $literal_2 }

journal.cli.host.install.models.parakeet.without.download.parakeet.speech.recognition.ships.inside = parakeet: windows에서는 음성 인식이 저널 앱 안에 포함되어 있어 다운로드할 항목이 없습니다

journal.cli.host.install.models.ready.line.model.ready.path = 모델 준비됨: { $path }

journal.cli.host.install.models.resolve.variant.invalid.variant.cuda.use.cpu = 잘못된 { $literal_1 }={ $literal_2 }. { $os }/{ $arch } 환경에서는 { $literal_3 } 값을 사용하세요

journal.cli.host.install.models.resolve.variant.invalid.variant.value.use.cpu = 잘못된 { $literal_1 }='{ $value }'. { $literal_3 } 또는 { $literal_2 } 값을 사용하세요

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on = { $os } 환경에서는 { $literal_1 } 변형을 지원하지 않습니다

journal.cli.host.install.models.resolve.variant.variant.coreml.not.supported.on.supported.on.os.arch = { $os }/{ $arch } 환경에서는 { $literal_1 } 변형을 지원하지 않습니다

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on = { $os } 환경에서는 { $literal_1 } 변형을 지원하지 않습니다

journal.cli.host.install.models.resolve.variant.variant.cpu.not.supported.on.supported.on.os.arch = { $os }/{ $arch } 환경에서는 { $literal_1 } 변형을 지원하지 않습니다

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on = { $os } 환경에서는 { $literal_1 } 변형을 지원하지 않습니다

journal.cli.host.install.models.resolve.variant.variant.cuda.not.supported.on.supported.on.os.arch = { $os }/{ $arch } 환경에서는 { $literal_1 } 변형을 지원하지 않습니다

journal.cli.host.install.models.rfdetr.bundled.asset.disclosure.rf.detr.assets.verifying.bundled = rf-detr 자산: 함께 제공되는 { $literal_2 } { $version } 엔진({ $literal_3 })과 { $literal_4 } nano { $literal_5 } 가중치({ $literal_3 })를 검증하는 중입니다. { $literal_1 } 파일을 참조하세요.

journal.cli.host.install.models.rfdetr.repair.object.detection.unavailable.repair.or = 객체 감지를 사용할 수 없습니다. 내 저널을 복구하거나 다시 설치하세요. { $error }

journal.cli.host.install.models.run.inner.speech.install.already.running.wait = 음성 설치가 이미 실행 중입니다. 완료될 때까지 기다리세요

journal.cli.host.install.models.run.inner.with.bundled.asset.verification.failed = 함께 제공되는 자산 검증 실패: { $error }

journal.cli.host.install.models.run.inner.with.observing.parakeet.install.state.suffix = parakeet 설치 확인 중: { $state }{ $suffix }

journal.cli.host.install.models.run.inner.with.parakeet.install.already.running.for = parakeet 설치가 다른 대상을 위해 이미 실행 중입니다

journal.cli.host.install.models.run.inner.with.parakeet.install.failed = parakeet 설치 실패

journal.cli.host.install.models.run.inner.with.timed.out.observing.parakeet.install = parakeet 설치를 확인하는 중 시간이 초과되었습니다

journal.cli.host.install.models.usage = usage: { $syntax }{ $line_break }{ $spaces_30 }{ $syntax_4 }{ $line_break }{ $spaces_30 }{ $syntax_5 }{ $line_break }

journal.cli.host.install.provider.dispatch.message.provider.install.failed = { $provider } 설치 실패

journal.cli.host.install.provider.global.local.model.assets.downloading.llama = 로컬 모델 자산: { $literal_2 }에서 { $literal_4 } 런타임({ $literal_7 }. { $literal_6 } 빌드에는 { $literal_5 } 라이선스 런타임 구성 요소도 포함됨)과 모델({ $literal_3 })을 다운로드하는 중입니다. { $literal_1 } 파일을 참조하세요.

journal.cli.host.install.provider.global.local.thinking.downloads.model.and = 로컬 생각은 필요할 때 { $literal_2 }에서 모델과 비전 프로젝터({ $literal_3 })를 다운로드합니다. 런타임은 저널에 포함되어 있습니다. { $literal_1 } 파일을 참조하세요.

journal.cli.host.install.provider.global.local.thinking.downloads.model.apache = 로컬 생각은 { $literal_2 }에서 모델({ $literal_3 })을 다운로드합니다. { $literal_4 } 런타임은 저널에 포함되어 있습니다. { $literal_1 } 파일을 참조하세요.

journal.cli.host.install.provider.global.parakeet.cpp.and.its.speech = { $literal_2 } 및 음성 인식 모델은 windows에서 저널에 포함되어 있어 설치할 항목이 없습니다. { $literal_1 } 파일을 참조하세요.

journal.cli.host.install.provider.global.parakeet.cpp.can.t.run = { $literal_1 } 엔진은 mac에서 실행할 수 없습니다. mac에서는 대신 { $literal_2 } 모델로 전사합니다.

journal.cli.host.install.provider.global.parakeet.cpp.fetches.speech.model = { $literal_3 } 엔진은 저널에 포함되어 있습니다. 실행하기 전에 내 저널이 { $literal_2 }에서 음성 인식 모델({ $literal_4 })을 이 저널의 제공업체 캐시로 가져옵니다. { $literal_1 } 파일을 참조하세요.

journal.cli.host.install.provider.help = usage: { $syntax }{ $line_break }{ $line_break }제공업체 런타임을 설치하거나 다시 시도합니다.{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }설치할 제공업체: '{ $literal }' 또는 '{ $literal_7 }'.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.install.provider.local.target.sha.local.fingerprint.dispatch.omitted.target = 로컬 지문 전달에 target_fingerprint_sha256 값이 없습니다

journal.cli.host.install.provider.observe.existing.with.different.target = { $provider } 설치가 대상이 다른 설치로 대체되었습니다. 원래 설치의 결과는 알 수 없으며, 상태 출력은 이를 대체한 설치에 관한 것입니다.

journal.cli.host.install.provider.observe.existing.with.provider.install.already.running.for = { $provider } 설치가 다른 대상을 위해 이미 실행 중입니다

journal.cli.host.install.provider.observe.existing.with.target.absent = 현재 상태에 대상이 없어 { $provider } 설치를 더 이상 확인할 수 없습니다. 그 설치의 결과는 알 수 없습니다.

journal.cli.host.install.provider.observe.existing.with.timed.out.observing.provider.install = { $provider } 설치를 확인하는 중 시간이 초과되었습니다

journal.cli.host.install.provider.progress.line.observing.provider.install.state.suffix = { $provider } 설치 확인 중: { $state }{ $suffix }

journal.cli.host.install.provider.run.inner.with.parakeet.already.installed = parakeet이 이미 설치되어 있습니다

journal.cli.host.install.provider.run.inner.with.unsupported.provider.provider.supported.local = 지원하지 않는 제공업체: { $provider }. 지원: { $literal_1 }

journal.cli.host.install.provider.run.local.inner.with.platform.and.target.sha.local.already.installed = local이 이미 설치되어 있습니다

journal.cli.host.install.provider.unavailable.status.error.could.not.read.persisted.provider = 저장된 { $provider } 설치 상태를 읽지 못했습니다: { $error }

journal.cli.host.install.provider.usage = usage: { $syntax }{ $line_break }

journal.cli.host.installation.executable = 현재 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.host.installation.executable.parent = 현재 실행 파일에 상위 디렉터리가 없습니다

journal.cli.host.installation.recovery = 이 설치를 검증하지 못했습니다.{ $line_break }`{ $setup }` 명령을 실행하여 확인하세요. 초기 설정이 성공적으로 끝나면 다시 시도하세요.{ $line_break }세부 정보: { $detail }

journal.cli.host.installation.root = 설치 식별 정보 루트를 { $directory } 경로에서 확인하지 못했습니다

journal.cli.host.logs.count = 잘못된 개수: { $detail }

journal.cli.host.logs.follow.descriptor = { $path } 경로의 목록화 실패: 따라가는 중 oplog 설명자가 변경되었습니다

journal.cli.host.logs.follow.empty = 로그 파일을 찾지 못했습니다.

journal.cli.host.logs.follow.failed = { $path } 경로에서 { $operation } 실패

journal.cli.host.logs.follow.root = { $path } 경로의 목록화 실패: 저널 루트를 사용할 수 없습니다

journal.cli.host.logs.follow.source = { $path } 경로에서 { $operation } 실패: { $source }

journal.cli.host.logs.grep.compile = 정규식 패턴을 컴파일하지 못했습니다

journal.cli.host.logs.grep.invalid = 바이트 오프셋 { $offset }에서 정규식 패턴이 잘못되었습니다

journal.cli.host.logs.grep.unsupported = 바이트 오프셋 { $offset }에서 지원하지 않는 정규식 기능 '{ $family }'

journal.cli.host.logs.health.error = 시스템 상태 로그: { $detail }

journal.cli.host.logs.health.usage = { $command }: 오류: { $detail }

journal.cli.host.logs.service.empty = === 서비스 로그 === (oplog 리프 없음)

journal.cli.host.logs.service.error = 서비스 로그: { $detail }

journal.cli.host.logs.service.heading = === 서비스 로그 ===

journal.cli.host.logs.service.operation = { $operation } 실패: { $source }

journal.cli.host.logs.service.unsupported = 오류: 지원하지 않는 플랫폼 '{ $platform }'

journal.cli.host.logs.since.invalid = 잘못된 시간: '{ $input }'. 예: { $examples }

journal.cli.host.logs.since.overflow = Python 정수가 너무 커서 C 정수로 변환할 수 없습니다

journal.cli.host.main.windows.service.admission.failed = windows 서비스 진입 심사 실패: { $error }

journal.cli.host.malformed.jsonl.warning.solstone.observe.utils.invalid.json.at.line.in = { $literal_warning_solstone_observe_utils }:{ $path } 파일의 { $line }번째 줄에 잘못된 { $literal_json } 형식: { $error }

journal.cli.host.mcp.activity.activity = { $command_solstone_journal_mcp_activity }: { $error }

journal.cli.host.mcp.activity.activity.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_activity } 명령은 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.activity.activity.unknown.outcome = { $command_solstone_journal_mcp_activity }: 알 수 없는 결과: { $value }

journal.cli.host.mcp.activity.activity.unknown.tool = { $command_solstone_journal_mcp_activity }: 알 수 없는 도구: { $value }

journal.cli.host.mcp.activity.bytes = { $space_4 }바이트:{ $space_3 }{ $byte_count }

journal.cli.host.mcp.activity.created = { $space_4 }생성:     { $created }

journal.cli.host.mcp.activity.help = usage: { $syntax }{ $line_break }{ $spaces_37 }{ $syntax_4 }{ $line_break }{ $spaces_37 }{ $syntax_5 }{ $line_break }{ $line_break }연결이 요청한 내용과 각 요청의 처리 결과를 표시합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }베어러 토큰 연결만 (레이블 기준){ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }{ $term } 연결만 (클라이언트 ID 기준){ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }{ $flag } 옵션과 함께 사용. 하나의 클라이언트 ID에 부여된 권한이 여러 개일 때 지정{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_10 }이 도구로의 요청만{ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_4 }이 방식으로 끝난 요청만{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_2 }이 날짜부터{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_4 }이 날짜까지(포함){ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_12 }최대 N개 요청, 1~1000 (기본값: 20){ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_15 }{ $term_25 } 출력{ $line_break }

journal.cli.host.mcp.activity.no.match = { $examined_quantity ->
    *[other] 조사한 항목 { $examined }개에서 일치하는 결과가 없습니다. 이전 항목이 더 있을 수 있습니다.
    }

journal.cli.host.mcp.activity.no.recorded.mcp.activity.matches = 기록된 { $literal_mcp } 활동 중 일치하는 항목이 없습니다.

journal.cli.host.mcp.activity.origin = { $space_4 }출처:{ $space_2 }   { $origin }

journal.cli.host.mcp.activity.raise.limit.or.narrow.day.from.day.to.to.see = 더 보려면 { $literal_limit } 값을 높이거나 { $literal_day_from }/{ $literal_day_to } 범위를 좁히세요.

journal.cli.host.mcp.activity.reason = { $space_4 }이유:{ $space_2 }   { $reason }

journal.cli.host.mcp.activity.record = { $space_4 }항목:{ $space_2 }   { $day }/{ $segment }

journal.cli.host.mcp.activity.request = { $space_4 }요청:     { $rendered }

journal.cli.host.mcp.activity.request.arguments.exceeded.the.record.bound.and.were.not.stored = { $space_4 }요청:     (인수가 항목 한도를 초과하여 저장되지 않았습니다)

journal.cli.host.mcp.activity.request.legacy = { $space_4 }요청:     (스키마 1: 기록되지 않음)

journal.cli.host.mcp.activity.result = { $count_quantity ->
    *[other] { $space_4 }결과:{ $space_2 }   결과 { $count }개, 다이제스트 { $digest }
    }

journal.cli.host.mcp.activity.result.targets = { $count_quantity ->
    *[other] { $space_4 }결과:{ $space_2 }   결과 { $count }개, 다이제스트 { $digest }, 대상 { $targets }
    }

journal.cli.host.mcp.activity.result.truncated = { $count_quantity ->
    *[other] { $space_4 }결과:{ $space_2 }   결과 { $count }개, 다이제스트 { $digest }, 대상 { $targets }, ...
    }

journal.cli.host.mcp.activity.schema.connection = (스키마 1: 기록된 연결 없음)

journal.cli.host.mcp.activity.shown.complete = { $shown_quantity ->
    *[other] 조사한 항목 { $examined }개 중 { $shown }개 표시. { $counts }
    }

journal.cli.host.mcp.activity.shown.partial = { $shown_quantity ->
    *[other] 조사한 항목 { $examined }개 중 { $shown }개 표시 (이전 항목이 더 있을 수 있습니다). { $counts }
    }

journal.cli.host.mcp.activity.unreadable = { $count_quantity ->
    *[other] 범위 안의 항목 { $count }개를 구문 분석하지 못해 위 개수에 포함되지 않았습니다.
    }

journal.cli.host.mcp.connect.clients.footer = 안내가 표시되면 브라우저에서 페어링 코드를 입력하고 권한을 선택하세요.

journal.cli.host.mcp.connect.clients.heading = 이 컴퓨터에서 코딩 에이전트 연결:

journal.cli.host.mcp.connect.help = usage: { $syntax }{ $line_break }{ $line_break }로컬 코딩 에이전트 연결 방법을 표시하고 로컬 { $term } 준비 상태를 확인합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $json_option }{ $spaces_8 }기계가 읽을 수 있는 { $json_term } 출력{ $line_break }

journal.cli.host.mcp.connect.local.config.error = 로컬 { $term }: { $url } (저널 구성을 읽지 못했습니다)

journal.cli.host.mcp.connect.local.disabled = 로컬 { $term }: { $url } (에이전트 화면에서 꺼짐)

journal.cli.host.mcp.connect.local.listening = 로컬 { $term }: { $url } (연결 대기 중)

journal.cli.host.mcp.connect.local.not.running = 로컬 { $term }: { $url } (실행 중이 아님. { $up_cmd } 명령으로 내 저널을 시작하거나 저널 앱을 여세요.)

journal.cli.host.mcp.connect.local.port.in.use = 로컬 { $term }: { $url } (포트 { $port }번이 다른 프로그램에서 사용 중)

journal.cli.host.mcp.connect.local.unreachable = 로컬 { $term }: { $url } (실행 중으로 보고되었지만 응답하지 않았습니다)

journal.cli.host.mcp.connect.not.compiled = { $cmd } 명령은 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.connect.pairing.closed = 페어링 유효 시간: 끝남. 페어링 코드를 받으려면 내 저널의 에이전트 화면을 여세요:

journal.cli.host.mcp.connect.pairing.locked = 페어링 유효 시간: 시도가 너무 많아 잠겼습니다. 새 페어링 코드를 받으려면 내 저널의 에이전트 화면을 여세요:

journal.cli.host.mcp.connect.pairing.open = 페어링 유효 시간: 남아 있음 (만료: { $expires_at })

journal.cli.host.mcp.connect.pairing.other.door = 페어링 유효 시간: 현재 페어링 코드는 다른 연결 경로용입니다. 로컬 페어링 코드를 받으려면 내 저널의 에이전트 화면을 여세요:

journal.cli.host.mcp.connect.pairing.unavailable = 페어링 유효 시간: 확인할 수 없음 ({ $oauth_term } 저장소를 읽지 못했습니다)

journal.cli.host.mcp.connect.remote.heading = 기타 활성 { $term } 연결 경로:

journal.cli.host.mcp.connect.uninitialized = 내 저널이 이 컴퓨터에 아직 설정되지 않았습니다. 먼저 { $setup_cmd } 명령을 실행하세요.

journal.cli.host.mcp.help = usage: { $syntax }{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $line_break }하위 명령:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } 엔드포인트 실행{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }이 컴퓨터의 에이전트용 연결 실행{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term } 엔드포인트 상태 표시{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term } 베어러 토큰 관리{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }에이전트 페어링 코드 관리{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }등록된 { $term_16 } 클라이언트 관리{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }연결 권한 관리{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }연결이 요청한 내용과 각 요청의 처리 결과 표시{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }포트를 열지 않고 { $term } 읽기 1회 호출{ $line_break }

journal.cli.host.mcp.help.v2 = usage: { $syntax }{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $line_break }하위 명령:{ $line_break }{ $spaces_2 }{ $subcommand_0 }{ $spaces_15 }로컬 코딩 에이전트 연결 방법을 표시하고 로컬 { $term } 준비 상태 확인{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } 엔드포인트 실행{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_12 }이 컴퓨터의 에이전트용 연결 실행{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_16 }{ $term } 엔드포인트 상태 표시{ $line_break }{ $spaces_2 }{ $subcommand_12 }{ $spaces_17 }{ $term } 베어러 토큰 관리{ $line_break }{ $spaces_2 }{ $subcommand_14 }{ $spaces_15 }에이전트 페어링 코드 관리{ $line_break }{ $spaces_2 }{ $subcommand_15 }{ $spaces_17 }등록된 { $term_16 } 클라이언트 관리{ $line_break }{ $spaces_2 }{ $subcommand_17 }{ $spaces_12 }연결 권한 관리{ $line_break }{ $spaces_2 }{ $subcommand_18 }{ $spaces_14 }연결이 요청한 내용과 각 요청의 처리 결과 표시{ $line_break }{ $spaces_2 }{ $subcommand_20 }{ $spaces_17 }포트를 열지 않고 { $term } 읽기 1회 호출{ $line_break }

journal.cli.host.mcp.local.door.help = usage: { $syntax }{ $line_break }{ $line_break }이 컴퓨터의 에이전트용 연결을 실행합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.mcp.local.door.local.door.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_local_door } 명령은 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.local.door.mcp.local.door.failed = mcp local-door 실패: { $class }

journal.cli.host.mcp.oauth.error.detail = { $command_solstone_journal_mcp } { $command } { $operation }: { $error }

journal.cli.host.mcp.oauth.help = usage: { $syntax }{ $line_break }{ $line_break }등록된 { $term } 클라이언트를 관리합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $line_break }하위 명령:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }등록된 { $term } 클라이언트 목록 표시{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_6 }등록된 { $term } 클라이언트의 접근 권한 철회{ $line_break }

journal.cli.host.mcp.oauth.list.help = usage: { $syntax }{ $line_break }{ $line_break }등록된 { $term } 클라이언트 목록을 표시합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.mcp.oauth.oauth.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_oauth } 명령은 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.oauth.oauth.revoke.no.such.oauth.client = { $command_solstone_journal_mcp_oauth_revoke }: 해당 { $literal_oauth } 클라이언트가 없습니다

journal.cli.host.mcp.oauth.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }등록된 { $term } 클라이언트의 접근 권한을 철회합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_13 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_2 }접근 권한을 철회할 클라이언트{ $line_break }

journal.cli.host.mcp.oauth.revoked.oauth.client = { $literal_oauth } 클라이언트 { $client_id }의 접근 권한을 철회했습니다.

journal.cli.host.mcp.pairing.at.expires.at = { $expires_at }에 만료됩니다.

journal.cli.host.mcp.pairing.at.it.works.only.at.your.own.domain = 내 도메인에서만 작동합니다.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer = 이 컴퓨터에 있는 에이전트에서만 작동합니다.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.this.computer.to = 이 컴퓨터에 있는 에이전트에서만 작동합니다. 다른 방법으로 에이전트를 연결하려면 { $literal_door } lan, { $literal_solstone_me } 또는 호스트 이름을 사용하세요.

journal.cli.host.mcp.pairing.at.it.works.only.for.an.agent.on.your.network = 내 네트워크에 있는 에이전트에서만 작동합니다.

journal.cli.host.mcp.pairing.at.it.works.only.through.solstone.me = { $literal_solstone_me } 경로를 통해서만 작동합니다.

journal.cli.host.mcp.pairing.at.pairing.generate.no.hostname.is.set.up.for.this.journal = { $command_solstone_journal_mcp_pairing_generate }: 이 저널에 설정된 호스트 이름이 없습니다. 먼저 에이전트 화면에서 설정하세요.

journal.cli.host.mcp.pairing.at.pairing.generate.this.journal.s.config.could.not.be.read = { $command_solstone_journal_mcp_pairing_generate }: 이 저널의 구성을 읽지 못했습니다.

journal.cli.host.mcp.pairing.at.pairing.revoke.no.active.pairing.code.to.revoke = { $command_solstone_journal_mcp_pairing_revoke }: 철회할 활성 페어링 코드가 없습니다

journal.cli.host.mcp.pairing.at.revoked.the.active.pairing.code = 활성 페어링 코드를 철회했습니다.

journal.cli.host.mcp.pairing.at.save.this.now.it.will.not.be.shown.again.and = 지금 저장하세요. 다시 표시되지 않으며 복구할 수 없습니다:

journal.cli.host.mcp.pairing.generate.help = usage: { $syntax }{ $line_break }{ $line_break }에이전트용 페어링 코드를 생성합니다. 10분간 유효하며 한 번만 사용할 수 있습니다. 한 번만 표시됩니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $flag } { $choices }{ $line_break }{ $spaces_24 }코드가 작동하는 위치 (기본값: { $literal }, 이 컴퓨터의 에이전트){ $line_break }

journal.cli.host.mcp.pairing.generated = 페어링 코드를 생성했습니다. 10분간 유효하며 한 번만 사용할 수 있습니다.

journal.cli.host.mcp.pairing.help = usage: { $syntax }{ $line_break }{ $line_break }에이전트 페어링 코드를 관리합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $line_break }하위 명령:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_4 }페어링 코드 생성{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_6 }현재 페어링 코드 철회{ $line_break }

journal.cli.host.mcp.pairing.pairing.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_pairing } 명령은 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.pairing.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }현재 페어링 코드를 철회합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.mcp.permission.categories = 범주:       { $categories }

journal.cli.host.mcp.permission.clear.help = usage: { $syntax }{ $line_break }{ $line_break }한 연결의 권한을 지웁니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }베어러 토큰 연결 (레이블 기준){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }{ $term } 연결 (클라이언트 ID 기준){ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag } 옵션과 함께 사용. 하나의 클라이언트 ID에 부여된 권한이 여러 개일 때 지정{ $line_break }

journal.cli.host.mcp.permission.cleared.permission.for.connection = 연결 { $connection }의 권한을 지웠습니다.

journal.cli.host.mcp.permission.connection = 연결:       { $connection }

journal.cli.host.mcp.permission.generation = 세대:       { $generation }

journal.cli.host.mcp.permission.help = usage: { $syntax }{ $line_break }{ $line_break }연결 권한을 관리합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $line_break }하위 명령:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_8 }모든 연결 또는 한 연결의 권한 표시{ $line_break }{ $spaces_2 }{ $subcommand_7 }{ $spaces_9 }한 연결의 권한 설정{ $line_break }{ $spaces_2 }{ $subcommand_9 }{ $spaces_7 }한 연결의 권한 지우기{ $line_break }

journal.cli.host.mcp.permission.list.facets.v2 = { $state ->
        [paused] { $connection }{ $tab }세대: { $generation }{ $tab }상태: 일시 중지됨{ $tab }읽기: 패싯 ({ $facets })
        [active] { $connection }{ $tab }세대: { $generation }{ $tab }상태: 활성{ $tab }읽기: 패싯 ({ $facets })
       *[unknown] { $connection }{ $tab }세대: { $generation }{ $tab }상태: 알 수 없음{ $tab }읽기: 패싯 ({ $facets })
    }

journal.cli.host.mcp.permission.list.none.v2 = { $state ->
        [paused] { $connection }{ $tab }세대: { $generation }{ $tab }상태: 일시 중지됨{ $tab }읽기 권한 없음
        [active] { $connection }{ $tab }세대: { $generation }{ $tab }상태: 활성{ $tab }읽기 권한 없음
       *[unknown] { $connection }{ $tab }세대: { $generation }{ $tab }상태: 알 수 없음{ $tab }읽기 권한 없음
    }

journal.cli.host.mcp.permission.list.tiles.off = 타일: 꺼짐

journal.cli.host.mcp.permission.list.tiles.on = 타일: 켜짐

journal.cli.host.mcp.permission.list.tiles.only = { $connection }{ $tab }타일: 켜짐 (읽기 및 제안)

journal.cli.host.mcp.permission.list.tiles.only.unreadable = { $connection }{ $tab }타일: 읽을 수 없음

journal.cli.host.mcp.permission.list.tiles.unreadable = 타일: 읽을 수 없음

journal.cli.host.mcp.permission.list.whole.v2 = { $state ->
        [paused] { $connection }{ $tab }세대: { $generation }{ $tab }상태: 일시 중지됨{ $tab }읽기: { $literal_whole_journal }
        [active] { $connection }{ $tab }세대: { $generation }{ $tab }상태: 활성{ $tab }읽기: { $literal_whole_journal }
       *[unknown] { $connection }{ $tab }세대: { $generation }{ $tab }상태: 알 수 없음{ $tab }읽기: { $literal_whole_journal }
    }

journal.cli.host.mcp.permission.no.mcp.connection.permissions.configured = 설정된 { $literal_mcp } 연결 권한이 없습니다.

journal.cli.host.mcp.permission.no.permission.was.configured.for.connection = 연결 { $connection }에 설정된 권한이 없습니다.

journal.cli.host.mcp.permission.permission.clear = { $command_solstone_journal_mcp_permission_clear }: { $error }

journal.cli.host.mcp.permission.permission.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_permission } 관리 기능이 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.permission.permission.no.permission.configured = 권한:       설정된 권한 없음

journal.cli.host.mcp.permission.permission.set = { $command_solstone_journal_mcp_permission_set }: { $error }

journal.cli.host.mcp.permission.permission.set.choose.a.category.from = { $command_solstone_journal_mcp_permission_set }: { $categories }에서 범주를 선택하세요

journal.cli.host.mcp.permission.permission.set.choose.places.precision = { $command_solstone_journal_mcp_permission_set }: { $levels }에서 장소 상세 수준을 선택하세요

journal.cli.host.mcp.permission.permission.set.places.precision.requires.places = { $command_solstone_journal_mcp_permission_set }: { $flag } 옵션에는 { $category_flag } 옵션이 필요합니다

journal.cli.host.mcp.permission.permission.show = { $command_solstone_journal_mcp_permission_show }: { $error }

journal.cli.host.mcp.permission.places.precision = 장소 상세 수준: { $precision }

journal.cli.host.mcp.permission.read.no.read.permission.configured = 읽기:{ $space_7 }설정된 읽기 권한 없음

journal.cli.host.mcp.permission.scope.facets = 읽기 범위:  패싯 ({ $facets })

journal.cli.host.mcp.permission.scope.whole = 읽기 범위:  { $literal_whole_journal }

journal.cli.host.mcp.permission.set.facet.requires.category = { $command_solstone_journal_mcp_permission_set }: { $flag_facet } 옵션에는 { $flag_preset } 옵션 또는 최소 하나의 { $flag_category } 옵션이 필요합니다

journal.cli.host.mcp.permission.set.help.places.precision = { $spaces_2 }{ $option }{ $spaces_2 }{ $flag } 설정 시 위치 상세 수준: { $values } (기본값: { $default }){ $line_break }

journal.cli.host.mcp.permission.set.help.tiles = { $spaces_2 }{ $opt_preset }{ $spaces_5 }{ $val_everyday } 또는 { $val_everything } 적용 (사용 가능한 경우 타일 포함){ $line_break }{ $spaces_2 }{ $opt_tiles }{ $spaces_13 }타일 파일 읽기와 타일 제안 허용 ({ $flag_preset } 또는 { $opt_tiles } 옵션을 전달하지 않으면 꺼짐. { $sub_set } 명령마다 기존 권한을 교체함){ $line_break }{ $spaces_2 }{ $opt_no_tiles }{ $spaces_10 }{ $flag_preset } 또는 { $flag_category } 사용 시 타일 끄기 (모든 권한을 제거하려면 { $sub_clear } 사용){ $line_break }

journal.cli.host.mcp.permission.set.help.v3 = usage: { $syntax }{ $line_break }{ $spaces_43 }{ $syntax_4 }{ $line_break }{ $spaces_43 }{ $syntax_5 }{ $line_break }{ $line_break }한 연결의 권한을 설정합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_8 }베어러 토큰 연결 (레이블 기준){ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }{ $term } 연결 (클라이언트 ID 기준){ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_2 }{ $flag } 옵션과 함께 사용. 하나의 클라이언트 ID에 부여된 권한이 여러 개일 때 지정{ $line_break }{ $spaces_2 }{ $option_16 }{ $spaces_2 }이 연결이 읽을 수 있는 종류 (각 종류마다 반복 지정){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_8 }저널 읽기 시 이름으로 지정한 이 패싯만 허용. 추가 지정 시 반복 (기본값: 저널 전체){ $line_break }

journal.cli.host.mcp.permission.set.mcp.read.permission.for.connection.generation = 연결 { $connection }의 { $literal_mcp } 읽기 권한을 설정했습니다 (세대 { $generation }).

journal.cli.host.mcp.permission.set.preset.conflict = { $command_solstone_journal_mcp_permission_set }: { $flag_preset } 옵션은 { $flag_category } 또는 { $flag_places_precision } 옵션과 함께 사용할 수 없습니다

journal.cli.host.mcp.permission.set.preset.invalid = { $command_solstone_journal_mcp_permission_set }: { $values }에서 프리셋을 선택하세요

journal.cli.host.mcp.permission.set.tiles.only = 연결 { $connection }의 { $literal_mcp } 타일 권한을 설정했습니다.

journal.cli.host.mcp.permission.set.tiles.unavailable = { $command_solstone_journal_mcp_permission_set }: 타일 권한 기능이 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.permission.show.help = usage: { $syntax }{ $line_break }{ $line_break }모든 연결 또는 한 연결의 권한을 표시합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_8 }베어러 토큰 연결 (레이블 기준){ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_4 }{ $term } 연결 (클라이언트 ID 기준){ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_2 }{ $flag } 옵션과 함께 사용. 하나의 클라이언트 ID에 부여된 권한이 여러 개일 때 지정{ $line_break }

journal.cli.host.mcp.permission.status = { $state ->
        [paused] 상태:       일시 중지됨
        [active] 상태:       활성
       *[unknown] 상태:       알 수 없음
    }

journal.cli.host.mcp.permission.tiles.off = 타일: 꺼짐

journal.cli.host.mcp.permission.tiles.on = 타일: 켜짐 (읽기 및 제안)

journal.cli.host.mcp.permission.tiles.unreadable = 타일: 읽을 수 없음 (꺼짐으로 처리)

journal.cli.host.mcp.probe.help = usage: { $syntax }{ $line_break }{ $spaces_34 }{ $flag } { $argument } { $flag_6 } { $term }{ $line_break }{ $line_break }포트를 열지 않고 연결로서 { $term_8 } 읽기 1회를 호출합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_11 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_8 }베어러 토큰 연결 (레이블 기준){ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_4 }{ $term_16 } 연결 (클라이언트 ID 기준){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_2 }{ $flag_18 } 옵션과 함께 사용. 하나의 클라이언트 ID에 부여된 권한이 여러 개일 때 지정{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_10 }호출할 도구{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_5 }도구의 인수 ({ $term } 객체){ $line_break }

journal.cli.host.mcp.service.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } 엔드포인트를 실행합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.mcp.service.mcp.service.failed = mcp service 실패: { $class }

journal.cli.host.mcp.service.service.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_service } 명령은 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.status.capability.compiled.in.true = 기능 컴파일 포함: true

journal.cli.host.mcp.status.capability.disabled = 기능: 비활성화됨

journal.cli.host.mcp.status.capability.enabled = 기능: 활성화됨

journal.cli.host.mcp.status.capability.error = 기능: 오류

journal.cli.host.mcp.status.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } 엔드포인트 상태를 표시합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.mcp.status.lan.disabled = LAN 연결 경로: 포트 { $port }에서 꺼짐

journal.cli.host.mcp.status.lan.enabled = LAN 연결 경로: 포트 { $port }에서 활성화됨

journal.cli.host.mcp.status.local.disabled = 로컬 연결 경로: { $resource } 경로에서 비활성화됨

journal.cli.host.mcp.status.local.enabled = 로컬 연결 경로: { $resource } 경로에서 활성화됨

journal.cli.host.mcp.status.mcp.capability.config.status.only.this.does.not.report.service = { $literal_mcp } 기능/구성 상태만 표시합니다. 서비스 가동 여부는 보고하지 않습니다.

journal.cli.host.mcp.status.status.could.not.read.bearer.token.ledger = { $command_solstone_journal_mcp_status }: 베어러 토큰 기록부를 읽지 못했습니다: { $error }

journal.cli.host.mcp.status.status.could.not.read.mcp.capability.configuration = { $command_solstone_journal_mcp_status }: { $literal_mcp } 기능 구성을 읽지 못했습니다: { $error }

journal.cli.host.mcp.status.status.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_status } 명령은 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.status.status.mcp.capability.configuration.is.invalid = { $command_solstone_journal_mcp_status }: { $literal_mcp } 기능 구성이 잘못되었습니다: { $error }

journal.cli.host.mcp.status.token.count = 토큰 개수: { $count }

journal.cli.host.mcp.status.token.unavailable = 토큰 개수: 확인할 수 없음

journal.cli.host.mcp.token.create.help = usage: { $syntax }{ $line_break }{ $line_break }연결용 베어러 토큰을 생성합니다. 토큰은 한 번만 표시됩니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }토큰을 사용할 연결 이름{ $line_break }

journal.cli.host.mcp.token.created.bearer.token.for.label = 레이블 { $label }용 베어러 토큰을 생성했습니다.

journal.cli.host.mcp.token.grant.before.the.agent.connects.an.agent.that.connected.first = 에이전트가 연결하기 전에 권한을 부여하세요. 먼저 연결한 에이전트는 다시 연결할 때까지 이전 도구 목록을 유지합니다.

journal.cli.host.mcp.token.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } 베어러 토큰을 관리합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $line_break }하위 명령:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_6 }연결용 베어러 토큰 생성{ $line_break }{ $spaces_2 }{ $subcommand_8 }{ $spaces_8 }토큰 목록 표시{ $line_break }{ $spaces_2 }{ $subcommand_10 }{ $spaces_6 }토큰 철회{ $line_break }

journal.cli.host.mcp.token.list.help = usage: { $syntax }{ $line_break }{ $line_break }각 토큰의 레이블과 생성 시각을 표시합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.mcp.token.revoke.help = usage: { $syntax }{ $line_break }{ $line_break }레이블에 연결된 베어러 토큰을 철회합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }철회할 토큰의 레이블{ $line_break }

journal.cli.host.mcp.token.revoked.bearer.token.for.label = 레이블 { $label }용 베어러 토큰을 철회했습니다.

journal.cli.host.mcp.token.save.this.token.now.it.will.not.be.shown.again = 이 토큰을 지금 저장하세요. 다시 표시되지 않으며 복구할 수 없습니다:

journal.cli.host.mcp.token.token.management.is.not.compiled.into.this.build = { $command_solstone_journal_mcp_token } 관리 기능이 이 빌드에 컴파일되어 있지 않습니다

journal.cli.host.mcp.token.until.you.grant.it.read.access.an.agent.using.this = 권한을 설정하기 전까지 이 토큰을 사용하는 에이전트에는 { $literal_save_memory } 및 { $literal_recall_memory } 도구만 표시됩니다. 저널 읽기에 일상적인 프리셋을 적용하고 사용 가능할 때 타일 읽기 및 제안을 추가하려면 (저널 읽기를 특정 패싯으로 제한하려면 { $literal_facet } NAME 추가. 타일은 여전히 저널 전체에 적용됨):

journal.cli.host.mcp.usage = usage: { $syntax }{ $line_break }

journal.cli.host.mcp.usage.v2 = usage: { $syntax }{ $line_break }

journal.cli.host.navigate.error.is.no.longer.supported.put.facet.selection.in.the.destination.url.for = { $command }: 오류: { $option } 옵션은 더 이상 지원하지 않습니다. 패싯 선택은 대상 { $term } 안에 넣으세요. 예: { $path }

journal.cli.host.navigate.help = usage: { $syntax }{ $line_break }{ $line_break }브라우저를 지정한 경로로 이동합니다.{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_18 }이동할 { $term } 경로.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.navigate.print.navigation.navigate.path = 이동: { $path }

journal.cli.host.navigate.run.navigate.callosum.socket.unavailable.path = solstone journal navigate: 오류: { $literal_1 } 소켓을 사용할 수 없습니다: { $path }

journal.cli.host.navigate.run.navigate.failed.encode.callosum.request = solstone journal navigate: 오류: { $literal_1 } 요청 인코딩 실패: { $error }

journal.cli.host.navigate.usage = usage: { $syntax }{ $line_break }

journal.cli.host.open.help = usage: { $syntax }{ $line_break }{ $line_break }일회용 링크로 브라우저에서 내 저널을 엽니다.{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_10 }열 페이지 (기본값: /){ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_4 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_3 }브라우저를 여는 대신 일회용 링크 출력{ $line_break }

journal.cli.host.open.mint.could.not.make.link = 내 저널이 링크를 만들지 못했습니다: { $error }

journal.cli.host.open.mint.could.not.make.link.try = 내 저널이 링크를 만들지 못했습니다. 다시 시도하세요.

journal.cli.host.open.mint.response.from.could.not.be = 내 저널의 응답을 읽지 못했습니다. 다시 시도하세요.

journal.cli.host.open.run.browser.could.not.be.opened = 여기에서 브라우저를 열지 못했습니다. { $literal_1 } 옵션을 붙여 이 명령을 다시 실행하고 출력된 링크를 1분 안에 여세요.

journal.cli.host.open.run.open.it.from.another.computer = 다른 컴퓨터에서 열려면 먼저 { $literal_1 } 연결을 통해 저널 포트를 포워딩하고 해당 터미널을 열어 두세요:

journal.cli.host.open.run.open.url.path = 내 저널 열기: { $url }{ $path }

journal.cli.host.open.socket.linux.down.isn.t.running.for.this = 이 컴퓨터의 이 계정에서 내 저널이 실행 중이 아니므로 열 수 없습니다. { $literal_1 } 명령으로 시작하세요.

journal.cli.host.open.socket.linux.old.running.older.than.this.command = 실행 중인 저널이 이 명령보다 이전 버전입니다. { $literal_1 } 명령 후 { $literal_2 } 명령으로 다시 시작하고 다시 시도하세요.

journal.cli.host.open.socket.mac.down.isn.t.running.for.this = 이 컴퓨터의 이 계정에서 내 저널이 실행 중이 아니므로 열 수 없습니다. 시작하려면 저널 앱을 여세요.

journal.cli.host.open.socket.mac.old.running.older.than.this.command = 실행 중인 저널이 이 명령보다 이전 버전입니다. 저널 앱을 종료했다가 다시 연 뒤 다시 시도하세요.

journal.cli.host.open.socket.windows.down.isn.t.running.for.this = 이 컴퓨터의 이 계정에서 내 저널이 실행 중이 아니므로 열 수 없습니다. 저널 앱에서 시작한 뒤 다시 시도하세요.

journal.cli.host.open.socket.windows.old.running.older.than.this.command = 실행 중인 저널이 이 명령보다 이전 버전입니다. 저널 앱에서 다시 시작한 뒤 다시 시도하세요.

journal.cli.host.open.usage = usage: { $syntax }{ $line_break }

journal.cli.host.parser.convey.argument.journal.expected.one.argument = { $command }: 오류: 인수 { $flag }: 인수 1개가 필요합니다

journal.cli.host.parser.convey.argument.port.expected.one.argument = { $command }: 오류: 인수 { $flag }: 인수 1개가 필요합니다

journal.cli.host.parser.convey.argument.port.invalid.int.value = { $command }: 오류: 인수 { $flag }: 잘못된 정수 값

journal.cli.host.parser.convey.argument.port.invalid.int.value.value = { $command }: 오류: 인수 { $flag }: 잘못된 정수 값: '{ $value }'

journal.cli.host.parser.convey.argument.port.must.be.between.n1.and.n65535 = { $command }: 오류: 인수 { $flag }: 1~65535 사이여야 합니다

journal.cli.host.parser.convey.the.following.arguments.are.required.port = { $command }: 오류: 다음 인수가 필요합니다: { $flag }

journal.cli.host.parser.convey.unrecognized.arguments.arguments = { $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.host.parser.cortex.unrecognized.arguments.arguments = { $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.host.parser.direct.port.value.argument.direct.port.invalid.int.value.value = { $command }: 오류: 인수 { $flag }: 잘못된 정수 값: '{ $value }'

journal.cli.host.parser.direct.port.value.argument.direct.port.must.be.between.n1.and.n65535 = { $command }: 오류: 인수 { $flag }: 1~65535 사이여야 합니다

journal.cli.host.parser.grab.argument.out.expected.one.argument = { $command }: 오류: 인수 { $flag }: 인수 1개가 필요합니다

journal.cli.host.parser.grab.path.tokens.must.be.valid.unicode = { $command }: 오류: 경로 토큰은 올바른 Unicode여야 합니다

journal.cli.host.parser.grab.unrecognized.arguments.arguments = { $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.host.parser.mcp.activity.expected.argument.after.name = { $command }: 오류: { $name } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.activity.limit.must.be.between.n1.and.n1000 = { $command }: 오류: { $flag } 값은 1~1000 사이여야 합니다

journal.cli.host.parser.mcp.activity.must.be.nonempty.name = { $command }: 오류: { $name } 값은 비워 둘 수 없습니다

journal.cli.host.parser.mcp.activity.unknown.option.accepted.token.oauth.created.tool.outcome.day.from.day.to.limit.json.other = { $command }: 오류: 알 수 없는 옵션 { $other }. 허용 옵션: { $flag }, { $flag_2 }, { $flag_3 }, { $flag_4 }, { $flag_5 }, { $flag_6 }, { $flag_7 }, { $flag_8 }, { $flag_9 }

journal.cli.host.parser.mcp.connect.unexpected.arg = { $command }: 오류: { $subcommand }의 인식할 수 없는 인수: { $value }

journal.cli.host.parser.mcp.invalid.mcp.command.value = { $command }: 오류: 잘못된 { $term } 명령: { $value }

journal.cli.host.parser.mcp.oauth.client.id.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: 오류: client-id 값은 올바른 { $term } 형식이어야 하며 비워 둘 수 없습니다

journal.cli.host.parser.mcp.oauth.client.id.expected.exactly.one.client.id.client.id.argument = { $command }: 오류: { $flag } { $argument } 인수가 정확히 1개 필요합니다

journal.cli.host.parser.mcp.oauth.client.id.the.following.arguments.are.required.client.id.client.id = { $command }: 오류: 다음 인수가 필요합니다: { $flag } { $argument }

journal.cli.host.parser.mcp.oauth.invalid.mcp.oauth.command.value = { $command }: 오류: 잘못된 { $term } oauth 명령: { $value }

journal.cli.host.parser.mcp.oauth.the.following.arguments.are.required.list.revoke = { $command }: 오류: 다음 인수가 필요합니다: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.expected.optional.door.local.lan.solstone.me.hostname.argument = { $command }: 오류: 추가할 수 있는 인수는 { $syntax } 형식뿐이며 생략할 수 있습니다

journal.cli.host.parser.mcp.pairing.invalid.mcp.pairing.command.value = { $command }: 오류: 잘못된 { $term } pairing 명령: { $value }

journal.cli.host.parser.mcp.pairing.the.following.arguments.are.required.generate.revoke = { $command }: 오류: 다음 인수가 필요합니다: { $literal }, { $literal_2 }

journal.cli.host.parser.mcp.pairing.unknown.door.choose.one.of.local.lan.solstone.me.hostname = { $command }: 오류: 알 수 없는 연결 경로. 다음 중 하나를 선택하세요: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }

journal.cli.host.parser.mcp.permission.invalid.mcp.permission.command.value = { $command }: 오류: 잘못된 { $term } permission 명령: { $value }

journal.cli.host.parser.mcp.permission.set.at.least.one.category.is.required = { $command }: 오류: { $flag } 옵션이 최소 1개 필요합니다

journal.cli.host.parser.mcp.permission.set.category.must.be.nonempty = { $command }: 오류: category 값은 비워 둘 수 없습니다

journal.cli.host.parser.mcp.permission.set.category.must.be.valid.utf.n8.and.nonempty = { $command }: 오류: category 값은 올바른 { $term } 형식이어야 하며 비워 둘 수 없습니다

journal.cli.host.parser.mcp.permission.set.choice.required = { $command }: 오류: { $flag_preset }, { $flag_category } 최소 1개, 또는 { $flag_tiles } 옵션을 전달하세요

journal.cli.host.parser.mcp.permission.set.expected.argument.after.category = { $command }: 오류: { $flag } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.permission.set.expected.argument.after.facet = { $command }: 오류: { $flag } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.permission.set.expected.argument.after.places.precision = { $command }: 오류: { $flag } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.permission.set.expected.argument.after.preset = { $command }: 오류: { $flag } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.nonempty = { $command }: 오류: 패싯 이름은 비워 둘 수 없습니다

journal.cli.host.parser.mcp.permission.set.facet.name.must.be.valid.utf.n8.and.nonempty = { $command }: 오류: 패싯 이름은 올바른 { $term } 형식이어야 하며 비워 둘 수 없습니다

journal.cli.host.parser.mcp.permission.set.notiles.alone = { $command }: 오류: { $flag_no_tiles } 옵션에는 { $flag_preset } 옵션 또는 { $flag_category } 옵션 최소 1개가 필요합니다. 모든 권한을 제거하려면 { $sub_clear } 명령을 사용하세요

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.nonempty = { $command }: 오류: 장소 상세 수준은 비워 둘 수 없습니다

journal.cli.host.parser.mcp.permission.set.places.precision.must.be.valid.utf.n8.and.nonempty = { $command }: 오류: 장소 상세 수준은 올바른 { $term } 형식이어야 하며 비워 둘 수 없습니다

journal.cli.host.parser.mcp.permission.set.places.precision.repeated = { $command }: 오류: { $flag } 옵션은 한 번만 지정할 수 있습니다

journal.cli.host.parser.mcp.permission.set.preset.nonempty = { $command }: 오류: 프리셋 값은 올바른 { $term } 형식이어야 하며 비워 둘 수 없습니다

journal.cli.host.parser.mcp.permission.set.preset.repeated = { $command }: 오류: { $flag } 옵션은 한 번만 지정할 수 있습니다

journal.cli.host.parser.mcp.permission.set.tiles.conflict = { $command }: 오류: { $flag_tiles } 옵션과 { $flag_no_tiles } 옵션은 함께 사용할 수 없습니다

journal.cli.host.parser.mcp.permission.the.following.arguments.are.required.show.set.clear = { $command }: 오류: 다음 인수가 필요합니다: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.mcp.probe.arguments.is.required = { $command }: 오류: { $flag } 옵션이 필요합니다

journal.cli.host.parser.mcp.probe.expected.argument.after.arguments = { $command }: 오류: { $flag } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.probe.expected.argument.after.tool = { $command }: 오류: { $flag } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.probe.tool.is.required = { $command }: 오류: { $flag } 옵션이 필요합니다

journal.cli.host.parser.mcp.required.v2 = { $command }: 오류: 다음 인수가 필요합니다: { $literal_0 }, { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.target.created.cannot.be.used.with.token = { $command }: 오류: { $flag } 옵션은 { $flag_2 } 옵션과 함께 사용할 수 없습니다

journal.cli.host.parser.mcp.target.created.timestamp.must.be.nonempty = { $command }: 오류: 생성 타임스탬프는 비워 둘 수 없습니다

journal.cli.host.parser.mcp.target.created.timestamp.must.be.valid.utf.n8.and.nonempty = { $command }: 오류: 생성 타임스탬프는 올바른 { $term } 형식이어야 하며 비워 둘 수 없습니다

journal.cli.host.parser.mcp.target.expected.argument.after.created = { $command }: 오류: { $flag } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.target.expected.argument.after.oauth = { $command }: 오류: { $flag } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.target.expected.argument.after.token = { $command }: 오류: { $flag } 다음에 인수가 필요합니다

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.nonempty = { $command }: 오류: oauth client-id 값은 비워 둘 수 없습니다

journal.cli.host.parser.mcp.target.oauth.client.id.must.be.valid.utf.n8.and.nonempty = { $command }: 오류: oauth client-id 값은 올바른 { $term } 형식이어야 하며 비워 둘 수 없습니다

journal.cli.host.parser.mcp.target.one.of.token.or.oauth.is.required = { $command }: 오류: { $flag } 또는 { $flag_2 } 중 하나가 필요합니다

journal.cli.host.parser.mcp.target.specify.either.token.or.oauth.not.both = { $command }: 오류: { $flag } 또는 { $flag_2 } 중 하나만 지정하세요

journal.cli.host.parser.mcp.target.token.label.must.be.nonempty = { $command }: 오류: 토큰 레이블은 비워 둘 수 없습니다

journal.cli.host.parser.mcp.target.token.label.must.be.valid.utf.n8.and.nonempty = { $command }: 오류: 토큰 레이블은 올바른 { $term } 형식이어야 하며 비워 둘 수 없습니다

journal.cli.host.parser.mcp.target.unexpected.argument.option = { $command }: 오류: 예기치 않은 인수: { $option }

journal.cli.host.parser.mcp.the.following.arguments.are.required.service.local.door.status.token.pairing.oauth.permission.activity.probe = { $command }: 오류: 다음 인수가 필요합니다: { $literal }, { $literal_2 }, { $literal_3 }, { $literal_4 }, { $literal_5 }, { $literal_6 }, { $literal_7 }, { $literal_8 }, { $literal_9 }

journal.cli.host.parser.mcp.token.invalid.mcp.token.command.value = { $command }: 오류: 잘못된 { $term } token 명령: { $value }

journal.cli.host.parser.mcp.token.label.expected.exactly.one.label.label.argument = { $command }: 오류: { $flag } { $argument } 인수가 정확히 1개 필요합니다

journal.cli.host.parser.mcp.token.label.label.must.be.valid.utf.n8.and.nonempty = { $command }: 오류: 레이블은 올바른 { $term } 형식이어야 하며 비워 둘 수 없습니다

journal.cli.host.parser.mcp.token.label.the.following.arguments.are.required.label.label = { $command }: 오류: 다음 인수가 필요합니다: { $flag } { $argument }

journal.cli.host.parser.mcp.token.the.following.arguments.are.required.create.list.revoke = { $command }: 오류: 다음 인수가 필요합니다: { $literal }, { $literal_2 }, { $literal_3 }

journal.cli.host.parser.schedule.unrecognized.arguments.arguments = { $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.host.parser.spl.invalid.choice.choose.from.service.value = { $command }: 오류: 잘못된 선택: { $value } ({ $literal } 중에서 선택)

journal.cli.host.parser.spl.the.following.arguments.are.required.service = { $command }: 오류: 다음 인수가 필요합니다: { $literal }

journal.cli.host.parser.spl.unrecognized.arguments.arguments = { $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.host.parser.supervisor.argument.direct.port.cannot.be.repeated = { $command }: 오류: 인수 { $flag }: 반복할 수 없습니다

journal.cli.host.parser.supervisor.argument.direct.port.expected.one.argument = { $command }: 오류: 인수 { $flag }: 인수 1개가 필요합니다

journal.cli.host.parser.supervisor.argument.direct.port.invalid.int.value = { $command }: 오류: 인수 { $flag }: 잘못된 정수 값

journal.cli.host.parser.validate.day.day.must.be.eight.digits.yyyymmdd.got.value = { $command }: 오류: 날짜는 8자리 숫자({ $argument })여야 합니다. 입력값: { $value }

journal.cli.host.process.admission = 저널 프로세스 진입 심사 실패: { $error }

journal.cli.host.read.error.error.solstone.observe.utils.error.reading = { $literal_error_solstone_observe_utils }:{ $path } 파일을 읽는 중 오류 발생: { $error }

journal.cli.host.render.oauth.store.error.no.active.pairing.code = { $command_solstone_journal_mcp } { $command } { $operation }: 활성 페어링 코드가 없습니다

journal.cli.host.render.oauth.store.error.no.such.oauth.client = { $command_solstone_journal_mcp } { $command } { $operation }: 해당 { $literal_oauth } 클라이언트가 없습니다

journal.cli.host.render.supervisor.host.outcome.supervisor.failed.to.boot = 슈퍼바이저 부팅 실패: { $reason }

journal.cli.host.render.supervisor.host.outcome.supervisor.lifecycle.shutdown.failed.cause.readiness.self.heartbeat.identity = 슈퍼바이저 수명 주기 종료 실패: cause={ $cause }, readiness={ $readiness }, self_heartbeat={ $self_heartbeat }, identity={ $identity }

journal.cli.host.render.token.store.error.token = { $command_solstone_journal_mcp_token } { $operation }: { $error }

journal.cli.host.render.token.store.error.token.a.bearer.token.already.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: 레이블 { $label }용 베어러 토큰이 이미 있습니다

journal.cli.host.render.token.store.error.token.invalid.label = { $command_solstone_journal_mcp_token } { $operation }: 잘못된 레이블: { $error }

journal.cli.host.render.token.store.error.token.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp_token } { $operation }: 레이블 { $label }용 베어러 토큰이 없습니다

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.oauth.store = { $command_solstone_journal_mcp }: oauth 저장소 조회 실패: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.failed.to.query.token.store = { $command_solstone_journal_mcp }: 토큰 저장소 조회 실패: { $e }

journal.cli.host.resolve.connection.key.solstone.journal.mcp.multiple.oauth.grants.matched.client.id.specify = { $command_solstone_journal_mcp }: { $literal_client_id } { $client_id } 값에 부여된 { $literal_oauth } 권한이 여러 개입니다. { $literal_created } { $timestamp_arg } 값을 지정하세요

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.bearer.token.exists.for.label = { $command_solstone_journal_mcp }: 레이블 { $label }용 베어러 토큰이 없습니다

journal.cli.host.resolve.connection.key.solstone.journal.mcp.no.oauth.grant.found.matching.client.id = { $command_solstone_journal_mcp }: { $literal_client_id } { $client_id } 값에 부여된 { $literal_oauth } 권한이 없습니다

journal.cli.host.schedule.help = usage: { $syntax }{ $line_break }{ $line_break }예약된 작업을 표시합니다{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }디버그 로깅 활성화{ $line_break }

journal.cli.host.schedule.usage = usage: { $syntax }{ $line_break }

journal.cli.host.sense.help = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }{ $line_break }들어오는 파일이나 특정 날짜의 파일을 처리합니다{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_13 }상시 대기 대신 특정 날짜({ $argument } 형식)의 파일 처리{ $line_break }{ $spaces_2 }{ $option_12 }{ $spaces_2 }세부 화면 설명 최대 동시 작업 수 ({ $flag } 사용 시, 기본값: 1).{ $line_break }{ $spaces_2 }{ $flag_14 } { $choices }{ $line_break }{ $spaces_24 }기존 화면 또는 오디오 출력 중 원본이 여기에 남아 있는 것을 삭제하고 다시 처리 ({ $flag } 필요){ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_5 }특정 구간으로 필터링 ({ $argument_19 } 형식, { $flag } 필요){ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_7 }특정 스트림으로 필터링 ({ $flag } 필요){ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_13 }변경하지 않고 처리할 항목(또는 { $flag_14 } 사용 시 삭제할 항목) 표시{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_9 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_11 }디버그 로깅 활성화{ $line_break }

journal.cli.host.sense.help.unfinished = { $spaces_2 }{ $option }{ $spaces_10 }{ $flag } { $kinds } 사용 시, 아직 전사문이나 설명이 없는 항목을 마저 처리하고 나머지는 유지

journal.cli.host.sense.sense.batch.failed = sense 일괄 처리 실패: { $error }

journal.cli.host.sense.sense.parent.loss.admission.failed = sense 상위 프로세스 종료 진입 심사 실패: { $error }

journal.cli.host.sense.service.sense.service.failed = sense 서비스 실패: { $class }

journal.cli.host.sense.usage = usage: { $syntax }{ $line_break }{ $spaces_20 }{ $syntax_4 }{ $line_break }{ $spaces_20 }{ $syntax_5 }{ $line_break }

journal.cli.host.service.argument.port = 오류: 예기치 않은 인수 '{ $text }'. 포트는 { $flag } { $port } 형식으로 전달하세요

journal.cli.host.service.argument.range = 오류: 예기치 않은 인수 '{ $text }'. 1~65535 사이의 포트를 { $flag } { $argument } 형식으로 전달하세요

journal.cli.host.service.argument.unexpected = 오류: 예기치 않은 인수 '{ $text }'. 포트는 { $flag } { $argument } 형식으로 전달하세요

journal.cli.host.service.conflicting.absent.systemd.state = 충돌하는 { $systemd } 부재 상태

journal.cli.host.service.could.not.clear.the.service.s.ready.state = 서비스의 준비 상태를 지우지 못했습니다: { $error }

journal.cli.host.service.could.not.find.the.solstone.installation.from = { $path } 경로에서 { $solstone } 설치를 찾지 못했습니다

journal.cli.host.service.could.not.resolve.journal = 저널을 확인하지 못했습니다

journal.cli.host.service.could.not.resolve.the.solstone.executable = { $solstone } 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.host.service.could.not.verify.the.saved.installation = 저장된 설치를 검증하지 못했습니다: { $error }

journal.cli.host.service.could.not.verify.the.solstone.installation = { $solstone } 설치를 검증하지 못했습니다: { $error }

journal.cli.host.service.could.not.verify.the.solstone.setup.storage = { $solstone } setup 저장소를 검증하지 못했습니다: { $error }

journal.cli.host.service.couldn.t.confirm.that.the.service.uses.this.journal = 서비스가 이 저널을 사용하는지 확인하지 못했습니다. 저장된 위치를 업데이트하려면 '{ $setup }' 명령을 실행하세요.

journal.cli.host.service.create.service.directory = 서비스 디렉터리를 생성하지 못했습니다: { $source }

journal.cli.host.service.create.service.health.directory = 서비스 시스템 상태 디렉터리를 생성하지 못했습니다: { $source }

journal.cli.host.service.duplicate.systemd.property = 중복된 { $systemd } 속성: { $key }

journal.cli.host.service.entry.is.not.a.regular.file = 항목이 일반 파일이 아닙니다

journal.cli.host.service.error.details = 오류: { $detail }

journal.cli.host.service.executable.parent = 서비스 실행 파일에 상위 디렉터리가 없습니다

journal.cli.host.service.incomplete.systemd.property.set = 불완전한 { $systemd } 속성 집합

journal.cli.host.service.inspect.launchd.directory = { $launchd } 디렉터리를 검사하지 못했습니다: { $error }

journal.cli.host.service.inspect.service.directory = 서비스 디렉터리를 검사하지 못했습니다: { $error }

journal.cli.host.service.inspect.service.health.directory = 서비스 시스템 상태 디렉터리를 검사하지 못했습니다: { $error }

journal.cli.host.service.inspect.service.journal.root = 서비스 저널 루트를 검사하지 못했습니다: { $error }

journal.cli.host.service.installation.changed.while.waiting.for.the.new.journal.folder = 새 저널 폴더를 기다리는 동안 설치가 변경되었습니다

journal.cli.host.service.launchd.accepted.the.unload.request.but.the.service.is = { $launchd }에서 내리기 요청을 수락했지만 서비스가 여전히 존재합니다

journal.cli.host.service.launchd.directory.is.not.a.real.directory = { $launchd } 디렉터리가 실제 디렉터리가 아닙니다

journal.cli.host.service.launchd.observation.was.not.utf = { $launchd } 확인 결과가 올바른 UTF-8 형식이 아닙니다

journal.cli.host.service.launchd.omitted.or.malformed.arguments = { $launchd }에서 인수를 누락했거나 형식이 잘못되었습니다

journal.cli.host.service.launchd.omitted.the.runtime.state = { $launchd }에서 런타임 상태를 누락했습니다

journal.cli.host.service.malformed.systemd.property = 형식이 잘못된 { $systemd } 속성

journal.cli.host.service.manager.disable.service = 서비스 비활성화 실패: { $result }

journal.cli.host.service.manager.disable.stale.service = 오래된 서비스 비활성화 실패: { $result }

journal.cli.host.service.manager.enable.service = 서비스 활성화 실패: { $result }

journal.cli.host.service.manager.load.installed.service = 설치된 서비스 불러오기 실패: { $result }

journal.cli.host.service.manager.load.service = 서비스 불러오기 실패: { $result }

journal.cli.host.service.manager.load.service.after.changing.journal.folder = 저널 폴더 변경 후 서비스 불러오기 실패: { $result }

journal.cli.host.service.manager.reload.service.after.changing.journal.folder = 저널 폴더 변경 후 서비스 다시 불러오기 실패: { $result }

journal.cli.host.service.manager.reload.systemd = systemd 다시 불러오기 실패: { $result }

journal.cli.host.service.manager.reload.systemd.for.route.repair = 경로 복구용 systemd 다시 불러오기 실패: { $result }

journal.cli.host.service.manager.request.launchd.unload = launchd 내리기 요청 실패: { $result }

journal.cli.host.service.manager.restart.service = 서비스 다시 시작 실패: { $result }

journal.cli.host.service.manager.restart.service.for.route.repair = 경로 복구용 서비스 다시 시작 실패: { $result }

journal.cli.host.service.manager.start.after.changing.journal.folder = 저널 폴더 변경 후 시작 실패: { $result }

journal.cli.host.service.manager.start.service = 서비스 시작 실패: { $result }

journal.cli.host.service.manager.stop.service = 서비스 중지 실패: { $result }

journal.cli.host.service.manager.stop.service.before.changing.journal.folder = 저널 폴더 변경 전 서비스 중지 실패: { $result }

journal.cli.host.service.manager.stop.service.before.restart = 다시 시작 전 서비스 중지 실패: { $result }

journal.cli.host.service.manager.stop.stale.service = 오래된 서비스 중지 실패: { $result }

journal.cli.host.service.manager.unload.stale.launchd.service = 오래된 launchd 서비스 내리기 실패: { $result }

journal.cli.host.service.manager.unload.stale.service = 오래된 서비스 내리기 실패: { $result }

journal.cli.host.service.metadata = 메타데이터: { $error }

journal.cli.host.service.open.your.journal = 내 저널 열기: { $url }

journal.cli.host.service.open.your.journal.solstone.journal.open = 내 저널 열기: { $open }

journal.cli.host.service.port.invalid = 오류: 잘못된 포트: '{ $value }'

journal.cli.host.service.preserved.service.unit = 서비스 유닛 { $path } 파일을 보존했습니다

journal.cli.host.service.read = 읽기 실패: { $error }

journal.cli.host.service.ready.timeout = 서비스가 120초 안에 준비 상태가 되지 않았습니다

journal.cli.host.service.recheck.stale.launchd.unit = 오래된 { $launchd } 유닛 재확인 실패: { $error }

journal.cli.host.service.refused.agent.other = `{ $command }` 명령이 실행되지 않았습니다: 백그라운드 실행 항목이 내 저널이 관리하는 항목이 아닙니다. 내 저널은 이를 변경하지 않았습니다.

journal.cli.host.service.refused.agent.program = `{ $command }` 명령이 실행되지 않았습니다: 백그라운드 실행 항목의 프로그램이 저널 실행 프로그램이 아닙니다. 내 저널은 이를 변경하지 않았습니다.

journal.cli.host.service.refused.file = `{ $command }` 명령이 실행되지 않았습니다: { $path } 파일은 내 저널이 만든 서비스 파일이 아닙니다. 내 저널은 이를 변경하지 않았습니다.

journal.cli.host.service.refused.restart.agent = 의도한 설정이라면 `{ $step }` 명령으로 서비스를 직접 다시 시작하세요.

journal.cli.host.service.refused.restart.unit = 의도한 설정이라면 `{ $step }` 명령으로 서비스를 직접 다시 시작하고, `{ $check }` 명령으로 실행 중인 빌드를 확인하세요.

journal.cli.host.service.refused.run = 의도한 설정이라면 `{ $step }` 명령을 직접 실행하세요.

journal.cli.host.service.refused.unit.dropin = `{ $command }` 명령이 실행되지 않았습니다: 유닛에 내 저널이 쓰지 않은 drop-in이 있습니다. 내 저널은 이를 변경하지 않았습니다.

journal.cli.host.service.refused.unit.file = `{ $command }` 명령이 실행되지 않았습니다: 유닛 파일이 내 저널이 관리하는 파일이 아닙니다. 내 저널은 이를 변경하지 않았습니다.

journal.cli.host.service.refused.unit.launcher = `{ $command }` 명령이 실행되지 않았습니다: 유닛의 { $exec_start } 항목이 저널 실행 프로그램이 아닙니다. 내 저널은 이를 변경하지 않았습니다.

journal.cli.host.service.refused.unit.name = `{ $command }` 명령이 실행되지 않았습니다: 이 이름으로 다른 유닛이 응답합니다. 내 저널은 이를 변경하지 않았습니다.

journal.cli.host.service.refused.unit.state = `{ $command }` 명령이 실행되지 않았습니다: 유닛이 예상하지 않은 상태입니다. 내 저널은 이를 변경하지 않았습니다.

journal.cli.host.service.remove.service.unit = 서비스 유닛을 제거하지 못했습니다: { $error }

journal.cli.host.service.remove.stale.launchd.unit = 오래된 { $launchd } 유닛을 제거하지 못했습니다: { $error }

journal.cli.host.service.removed = { $path } 항목을 제거했습니다

journal.cli.host.service.removed.stale.launchd.plist = 오래된 { $launchd } plist { $path } 파일을 제거했습니다

journal.cli.host.service.removed.stale.service.registration = 오래된 서비스 등록을 제거했습니다

journal.cli.host.service.route.repair.service.launcher.is.not.an.executable.regular = 경로 복구 서비스 실행 프로그램이 실행 가능한 일반 파일이 아닙니다

journal.cli.host.service.route.repair.service.launcher.is.unavailable = 경로 복구 서비스 실행 프로그램을 사용할 수 없습니다: { $error }

journal.cli.host.service.route.repair.service.unit.has.an.invalid.command.tail = 경로 복구 서비스 유닛에 잘못된 명령 뒷부분이 있습니다

journal.cli.host.service.route.repair.service.unit.has.an.invalid.execstart = 경로 복구 서비스 유닛의 { $exec_start } 항목이 잘못되었습니다

journal.cli.host.service.route.repair.service.unit.has.no.execstart = 경로 복구 서비스 유닛에 { $exec_start } 항목이 없습니다

journal.cli.host.service.route.repair.service.unit.is.not.utf = 경로 복구 서비스 유닛이 올바른 UTF-8 형식이 아닙니다

journal.cli.host.service.run.solstone.journal.setup.or.solstone.journal.service.install = 설치하려면 '{ $setup }' 또는 '{ $install }' 명령을 실행하세요.

journal.cli.host.service.scan.launchd.directory = { $launchd } 디렉터리를 스캔하지 못했습니다: { $error }

journal.cli.host.service.scan.launchd.entry = { $launchd } 항목을 스캔하지 못했습니다: { $error }

journal.cli.host.service.service.became.active.during.the.journal.folder.change = 저널 폴더 변경 중 서비스가 활성 상태가 되었습니다

journal.cli.host.service.service.command.output.exceeded.kib = 서비스 명령 출력이 256 KiB를 초과했습니다

journal.cli.host.service.service.command.output.failed = 서비스 명령 출력 실패: { $error }

journal.cli.host.service.service.command.spawn.failed = 서비스 명령 실행 실패: { $error }

journal.cli.host.service.service.command.timed.out = 서비스 명령 시간이 초과되었습니다

journal.cli.host.service.service.command.wait.failed = 서비스 명령 대기 실패: { $error }

journal.cli.host.service.service.directory.contains.unsafe.component = 서비스 디렉터리에 안전하지 않은 구성 요소가 들어 있습니다

journal.cli.host.service.service.directory.escaped.home = 서비스 디렉터리가 홈 디렉터리를 벗어났습니다

journal.cli.host.service.service.enabled = 서비스 활성화됨

journal.cli.host.service.service.health.path.is.not.a.real.directory = 서비스 시스템 상태 디렉터리 경로가 실제 디렉터리가 아닙니다

journal.cli.host.service.service.home = 서비스 홈: { $error }

journal.cli.host.service.service.install.could.not.resolve.journal = 서비스 설치: 저널을 확인하지 못했습니다

journal.cli.host.service.service.install.current.executable.has.no.directory = 서비스 설치: 현재 실행 파일에 디렉터리가 없습니다

journal.cli.host.service.service.install.invalid.installation.identity.arguments = 서비스 설치: 잘못된 설치 식별 정보 인수: { $error }

journal.cli.host.service.service.install.requires.installation.identity.arguments = 서비스 설치에는 설치 식별 정보 인수가 필요합니다

journal.cli.host.service.service.installed = 서비스: 설치됨

journal.cli.host.service.service.journal.root.is.not.a.real.directory = 서비스 저널 루트 경로가 실제 디렉터리가 아닙니다

journal.cli.host.service.service.launcher.is.not.an.executable.regular.file = 서비스 실행 프로그램이 실행 가능한 일반 파일이 아닙니다

journal.cli.host.service.service.launcher.is.unavailable = 서비스 실행 프로그램을 사용할 수 없습니다: { $error }

journal.cli.host.service.service.loaded.into.launchd = 서비스를 { $launchd }에 불러왔습니다

journal.cli.host.service.service.lock = 서비스 잠금 실패: { $error }

journal.cli.host.service.service.management.is.supported.only.on.linux.and.mac = 서비스 관리는 linux와 mac에서만 지원합니다

journal.cli.host.service.service.not.installed = 서비스: 설치되지 않음

journal.cli.host.service.service.not.installed.run.solstone.journal.service.install.first = 서비스가 설치되어 있지 않습니다. 먼저 '{ $install }' 명령을 실행하세요.

journal.cli.host.service.service.path.is.not.utf = 서비스 경로가 올바른 UTF-8 형식이 아닙니다

journal.cli.host.service.service.registration.has.no.matching.managed.file = 서비스 등록에 일치하는 관리형 파일이 없습니다

journal.cli.host.service.service.registration.has.no.valid.port = 서비스 등록에 유효한 포트가 없습니다

journal.cli.host.service.service.restarted = 서비스를 다시 시작했습니다

journal.cli.host.service.service.started = 서비스를 시작했습니다

journal.cli.host.service.service.stderr.reader.panicked = 서비스 stderr 리더에서 패닉이 발생했습니다

journal.cli.host.service.service.stderr.unavailable = 서비스 stderr를 사용할 수 없습니다

journal.cli.host.service.service.stdout.reader.panicked = 서비스 stdout 리더에서 패닉이 발생했습니다

journal.cli.host.service.service.stdout.unavailable = 서비스 stdout을 사용할 수 없습니다

journal.cli.host.service.service.stopped = 서비스를 중지했습니다

journal.cli.host.service.service.stopped.but.its.ready.state.could.not.be = 서비스는 중지되었지만 준비 상태를 지우지 못했습니다: { $error }

journal.cli.host.service.service.unit.changed.before.publication.nothing.was.written = 반영 전에 서비스 유닛이 변경되었습니다. 아무것도 쓰지 않았습니다

journal.cli.host.service.service.unit.changed.during.operation.preserved.replacement = 작업 중 서비스 유닛이 변경되었습니다. 교체된 파일을 보존했습니다

journal.cli.host.service.service.unit.has.no.parent = 서비스 유닛에 상위 디렉터리가 없습니다

journal.cli.host.service.service.unit.has.no.trusted.home.ancestor = 서비스 유닛에 신뢰할 수 있는 홈 상위 디렉터리가 없습니다

journal.cli.host.service.service.unit.publication.failed = 서비스 유닛 반영 실패: { $error }

journal.cli.host.service.service.unit.published.with.uncertain.durability = 서비스 유닛을 반영했지만 내구성이 불확실합니다: { $other }

journal.cli.host.service.service.was.not.installed = 서비스가 설치되어 있지 않았습니다

journal.cli.host.service.sign.in.invalid = 오류: { $flag } 옵션은 { $literal } 또는 { $literal_3 } 값을 받습니다

journal.cli.host.service.stale.launchd.plist.changed.during.cleanup.preserved = 정리 중 오래된 { $launchd } plist가 변경되었습니다. { $path } 파일을 보존했습니다

journal.cli.host.service.state.running = 상태: 실행 중 ({ $manager })

journal.cli.host.service.state.stopped = 상태: 중지됨

journal.cli.host.service.subcommand.unknown = 알 수 없는 하위 명령: { $value }. 사용 가능: { $literal }

journal.cli.host.service.systemd.observation.was.not.utf = { $systemd } 확인 결과가 올바른 UTF-8 형식이 아닙니다

journal.cli.host.service.the.previous.service.did.not.stop.before.replacement = 이전 서비스가 교체 전에 멈추지 않았습니다

journal.cli.host.service.the.solstone.executable.has.no.containing.directory = { $solstone } 실행 파일에 상위 디렉터리가 없습니다

journal.cli.host.service.unchecked.file = `{ $command }` 명령이 { $path } 경로의 서비스 파일을 확인하지 못했습니다: { $cause }

journal.cli.host.service.unchecked.registration = `{ $command }` 명령이 서비스 등록을 확인하지 못했습니다: { $cause }

journal.cli.host.service.unit.exceeds.mib = 유닛 크기가 1 MiB를 초과합니다

journal.cli.host.service.unit.path.has.no.trusted.home.ancestor = 유닛 경로에 신뢰할 수 있는 홈 상위 디렉터리가 없습니다

journal.cli.host.service.unrecognized.systemd.active.substate.pair = 인식할 수 없는 { $systemd } active/substate 쌍

journal.cli.host.service.unsafe.service.directory = 안전하지 않은 서비스 디렉터리: { $path }

journal.cli.host.service.usage = 사용법: { $syntax }{ $line_break }{ $spaces_7 } { $syntax_4 }{ $spaces_2 }(기본값: 5015, { $term } 전용){ $line_break }{ $spaces_7 } { $syntax_7 }{ $spaces_2 }(다시 시작. 설치되어 있지 않으면 { $flag } 무시){ $line_break }{ $spaces_7 } { $syntax_9 }{ $spaces_29 }(시작 + 상태. 서비스가 설치되어 있어야 함){ $line_break }{ $spaces_7 } { $syntax_11 }{ $spaces_27 }(중지){ $line_break }

journal.cli.host.service.windows.only = 이 서비스 명령은 Windows에서만 사용할 수 있습니다

journal.cli.host.service.wrote = { $path } 파일을 썼습니다

journal.cli.host.settings.bind = convey{ $line_break }{ $space_2 }바인드:{ $space_14 }{ $address }

journal.cli.host.settings.convey.error.argument.convey.command.invalid.choice.choose.from.status = { $command }: 오류: 인수 { $literal }: 잘못된 선택: '{ $value }' ({ $literal_3 } 중에서 선택)

journal.cli.host.settings.convey.help = usage: { $syntax }{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_4 }convey 바인드 및 대시보드 { $term } 상태 표시{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.settings.convey.usage = usage: { $syntax }{ $line_break }

journal.cli.host.settings.error.argument.section.invalid.choice.choose.from.convey = { $command }: 오류: 인수 { $literal }: 잘못된 선택: '{ $value }' ({ $literal_3 } 중에서 선택)

journal.cli.host.settings.error.unrecognized.arguments = { $command }: 오류: 인식할 수 없는 인수: { $value }

journal.cli.host.settings.help = usage: { $syntax }{ $line_break }{ $line_break }로컬 저널 설정을 관리합니다{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_7 }convey 설정 관리{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_2 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_11 }{ $spaces_4 }디버그 로깅 활성화{ $line_break }

journal.cli.host.settings.open = 열기 명령:{ $space_6 }{ $command }

journal.cli.host.settings.port.read = 오류: { $path }: { $detail }

journal.cli.host.settings.status.help = usage: { $syntax }{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_5 }{ $spaces_6 }기계가 읽을 수 있는 상태 출력.{ $line_break }

journal.cli.host.settings.url = 대시보드 URL:{ $space_5 }{ $url }

journal.cli.host.settings.usage = usage: { $syntax }{ $line_break }

journal.cli.host.setup.error = { $literal }: 오류: { $detail }

journal.cli.host.setup.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $spaces_21 }{ $syntax_8 }{ $line_break }{ $spaces_21 }{ $syntax_9 } ({ $term } 전용){ $line_break }

journal.cli.host.spl.help = usage: { $syntax }{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }디버그 로깅 활성화{ $line_break }

journal.cli.host.spl.service.spl.service.failed = spl 서비스 실패: { $class }

journal.cli.host.spl.usage = usage: { $syntax }{ $line_break }

journal.cli.host.start.help = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }{ $line_break }저널 시스템 상태를 확인합니다{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } 포트 (0 = 사용 가능한 포트 자동 선택){ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }자정 일일 처리 실행 비활성화{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 } 서버 시작 안 함 (디버깅 시 직접{ $line_break }{ $spaces_21 }실행){ $line_break }{ $spaces_2 }{ $option_18 }{ $spaces_11 }비공개 네트워크 릴레이 시작 안 함{ $line_break }{ $spaces_2 }{ $option_20 }{ $spaces_8 }{ $term } 웹 앱 시작 안 함{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_6 }예약 엔진 초기화 및 실행 안 함{ $line_break }{ $spaces_2 }{ $option_23 }{ $spaces_4 }직접 상위 프로세스가 계속 실행 중이어야 함{ $line_break }{ $spaces_2 }{ $option_25 }{ $spaces_2 }일반 저널 확인 대신 이 경로를 저널 루트로{ $line_break }{ $spaces_21 }사용.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }페어링된 기기 연결 경로 포트 (기본값: 7657){ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_6 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_29 }{ $spaces_8 }디버그 로깅 활성화{ $line_break }

journal.cli.host.start.usage = usage: { $syntax }{ $line_break }{ $spaces_21 }{ $syntax_4 }{ $line_break }{ $spaces_21 }{ $syntax_5 }{ $line_break }{ $spaces_21 }{ $syntax_6 }{ $line_break }{ $spaces_21 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.admission.wait.active = 최근 저널 활동을 찾은 뒤 다른 { $brand } 시작 작업이 대기 중입니다.{ $break_line }해당 대기 작업이 활성 상태여서 이번 시작은 계속되지 않았습니다.{ $break_line }잠시 기다린 다음 다시 시도하세요.

journal.cli.host.supervisor.admission.wait.terminal = 다른 실행의 최근 하트비트가 있습니다.{ $break_line }해당 하트비트가 남아 있어 solstone 앱이 시작되지 않았습니다.{ $break_line }잠시 기다린 다음 다시 시도하세요.

journal.cli.host.supervisor.admission.wait.unverifiable = 시작 상태를 확인하지 못했습니다.{ $break_line }잠시 기다린 다음 다시 시도하세요.

journal.cli.host.supervisor.already.running = 내 저널이 이미 실행 중입니다.{ $break_line }{ $break_line }실행 중인 저널에 영향을 주지 않도록 이번 시작은 진행하지 않았습니다. 별도 조치는 필요하지 않습니다.{ $break_line }

journal.cli.host.supervisor.binding.home = 홈: { $error }

journal.cli.host.supervisor.binding.installation.root = 설치 루트: { $error }

journal.cli.host.supervisor.binding.journal.token = 저널 토큰: { $error }

journal.cli.host.supervisor.binding.owner.storage = 소유 항목 저장소: { $error }

journal.cli.host.supervisor.binding.root.token = 루트 토큰: { $error }

journal.cli.host.supervisor.binding.saved.binding = 저장된 설치 연결: { $error }

journal.cli.host.supervisor.binding.unreadable = 저장된 설치 연결을 불러오지 못했습니다

journal.cli.host.supervisor.help = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }{ $line_break }저널 시스템 상태를 확인합니다{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $subcommand }{ $spaces_15 }{ $term } 포트 (0 = 사용 가능한 포트 자동 선택){ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_9 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_14 }{ $spaces_9 }자정 일일 처리 실행 비활성화{ $line_break }{ $spaces_2 }{ $option_15 }{ $spaces_8 }{ $term_17 } 서버 시작 안 함 (디버깅 시 직접{ $line_break }{ $spaces_21 }실행){ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_11 }비공개 네트워크 릴레이 시작 안 함{ $line_break }{ $spaces_2 }{ $option_21 }{ $spaces_8 }{ $term } 웹 앱 시작 안 함{ $line_break }{ $spaces_2 }{ $option_22 }{ $spaces_6 }예약 엔진 초기화 및 실행 안 함{ $line_break }{ $spaces_2 }{ $option_24 }{ $spaces_2 }일반 저널 확인 대신 이 경로를 저널 루트로{ $line_break }{ $spaces_21 }사용.{ $line_break }{ $spaces_2 }{ $flag } { $argument }{ $line_break }{ $spaces_21 }페어링된 기기 연결 경로 포트 (기본값: 7657){ $line_break }{ $spaces_2 }{ $option_27 }{ $spaces_6 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_28 }{ $spaces_8 }디버그 로깅 활성화{ $line_break }

journal.cli.host.supervisor.journal.program.folder = 다시 설치하거나 제거하면 이 프로그램 폴더가 삭제됩니다. 폴더 바깥에 저널 위치를 선택하세요. 저널이 이미 그 안에 있다면 저널 앱을 종료하세요. 초기 설정을 완료했다면 `{ $stop }` 명령을 실행한 뒤 `{ $uninstall }` 명령을 실행하고 성공할 때까지 기다리세요. 다시 설치하거나 제거하기 전에 저널 폴더 전체를 프로그램 폴더 바깥으로 옮긴 다음 `{ $setup }` 명령에서 { $path } 부분을 새 위치로 바꿔 선택하세요.

journal.cli.host.supervisor.journal.token.mismatch = 이 설치를 검증하지 못했습니다.{ $line_break }`{ $setup }` 명령을 실행하여 확인하세요. 초기 설정이 성공적으로 끝나면 다시 시도하세요.{ $line_break }세부 정보: 저장된 설치 연결이 다른 저널의 것입니다

journal.cli.host.supervisor.lifecycle.redirect = { $supervisor } 명령은 서버 실행 명령입니다 (포트를 받음). 수명 주기 작업은 { $service_verb } 명령을 사용하세요. 혹시 { $requested } 명령을 입력하려던 것입니까?

journal.cli.host.supervisor.recovery.closing = 이번 시작을 계속하지 못했습니다.{ $line_break }{ $line_break }이전 실행이 아직 종료 중입니다. 잠시 기다린 다음 다시 시도하세요.{ $line_break }{ $line_break }내 기억은 변경되지 않았습니다.{ $line_break }

journal.cli.host.supervisor.recovery.coordinator.retirement.unverified = 세부 정보: 보조 프로세스가 중지되었는지 확인하지 못했습니다

journal.cli.host.supervisor.recovery.coordinator.stopped.before.ready = 세부 정보: 보조 프로세스가 준비되기 전에 중지되었습니다

journal.cli.host.supervisor.recovery.identity.establishment = 세부 정보: 보조 프로세스를 식별하지 못했습니다

journal.cli.host.supervisor.recovery.initial.admission.handshake = 세부 정보: 보조 프로세스가 제시간에 응답하지 않았습니다

journal.cli.host.supervisor.recovery.launch = 세부 정보: 보조 프로세스를 시작하지 못했습니다

journal.cli.host.supervisor.recovery.retry = 이번 시작을 계속하지 못했습니다.{ $line_break }{ $line_break }잠시 기다린 다음 다시 시도하세요.{ $line_break }{ $line_break }내 기억은 변경되지 않았습니다.{ $line_break }

journal.cli.host.supervisor.supervisor.runtime.unavailable = 슈퍼바이저 런타임을 사용할 수 없습니다: { $error }

journal.cli.host.supervisor.supervisor.service.capture.unavailable = 슈퍼바이저 서비스 출력 확보를 사용할 수 없습니다: { $error }

journal.cli.host.supervisor.usage = usage: { $syntax }{ $line_break }{ $spaces_26 }{ $syntax_4 }{ $line_break }{ $spaces_26 }{ $syntax_5 }{ $line_break }{ $spaces_26 }{ $syntax_6 }{ $line_break }{ $spaces_26 }{ $syntax_7 }{ $line_break }

journal.cli.host.supervisor.your.journal.can.t.start.because.another.account.on.this = 이 컴퓨터의 다른 계정이 저널을 실행 중이어서 내 저널을 시작할 수 없습니다. 한 컴퓨터에서는 한 번에 저널 하나만 실행되므로 해당 계정이 저널을 중지하거나 로그아웃하면 시작할 수 있습니다.

journal.cli.host.supervisor.your.journal.can.t.start.because.port.on.this.computer = 이 컴퓨터의 포트 { $port }번이 이미 사용 중이어서 내 저널을 시작할 수 없습니다. 주로 다른 계정에서 실행 중인 저널이 사용합니다. 이 컴퓨터에서는 한 번에 저널 하나만 실행할 수 있습니다.

journal.cli.host.thinking.chatgpt.help = usage: { $syntax }{ $line_break }{ $line_break }{ $term } 로그인, 토큰 및 모델 목록을 관리합니다.{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_14 }브라우저 { $term_9 }를 통해 { $term }에 로그인{ $line_break }{ $spaces_4 }{ $subcommand_10 }{ $spaces_13 }로그아웃 및 활성 { $term } 자격 증명 철회{ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_15 }현재 { $term } 인증 상태 표시{ $line_break }{ $spaces_4 }{ $subcommand_14 }{ $spaces_15 }{ $term }에서 사용 가능한 모델 목록 표시{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.thinking.chatgpt.models.help = usage: { $syntax }{ $line_break }{ $line_break }사용 가능한 { $term } 모델 목록을 표시합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }저널 루트{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }기계가 읽을 수 있는 { $term_11 } 출력{ $line_break }

journal.cli.host.thinking.chatgpt.models.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.help = usage: { $syntax }{ $line_break }{ $line_break }브라우저 { $term_4 }를 통해 { $term }에 로그인합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_8 }{ $spaces_8 }저널 루트{ $line_break }{ $spaces_2 }{ $option_10 }{ $spaces_10 }기본 브라우저를 자동으로 열지 않음{ $line_break }

journal.cli.host.thinking.chatgpt.sign.in.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.help = usage: { $syntax }{ $line_break }{ $line_break }로그아웃하고 활성 { $term } 자격 증명을 철회합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }저널 루트{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_14 }저장된 자격 증명 파일과 등록 제거{ $line_break }

journal.cli.host.thinking.chatgpt.sign.out.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.status.help = usage: { $syntax }{ $line_break }{ $line_break }현재 { $term } 인증 상태를 표시합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_8 }저널 루트{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_16 }기계가 읽을 수 있는 { $term_11 } 출력{ $line_break }

journal.cli.host.thinking.chatgpt.status.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.chatgpt.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.credential.chatgpt.auth.server.temporarily.unavailable = { $literal_1 } 인증 서버를 일시적으로 사용할 수 없습니다 (429 또는 5xx)

journal.cli.host.thinking.credential.chatgpt.credential.store.busy = { $literal_1 } 자격 증명 저장소가 사용 중입니다

journal.cli.host.thinking.credential.chatgpt.request.was.by.auth = { $literal_1 } 요청이 인증 서버에서 거부되었습니다

journal.cli.host.thinking.credential.chatgpt.request.was.code = { $literal_1 } 요청이 거부되었습니다: { $code }

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload = { $literal_1 } 서버가 형식이 잘못된 페이로드를 반환했습니다 ({ $field } 누락 또는 잘못됨)

journal.cli.host.thinking.credential.chatgpt.server.returned.malformed.payload.server.returned.malformed.payload = { $literal_1 } 서버가 형식이 잘못된 페이로드를 반환했습니다

journal.cli.host.thinking.credential.chatgpt.store.unavailable = 지금은 내 저널의 { $literal_1 } 로그인 정보를 열 수 없습니다. 잠시 후 다시 시도하세요. 문제가 계속되면 이 컴퓨터의 키 저장소(linux의 키 모음 등)가 실행 중이고 잠금 해제되어 있는지 확인하세요.

journal.cli.host.thinking.credential.chatgpt.token.grant.was.received = 서버에서 { $literal_1 } 토큰을 발급받았지만 디스크에 저장하지 못했습니다

journal.cli.host.thinking.credential.i.o.during.credential.operation = 자격 증명 작업 중 I/O 오류 발생: { $msg }

journal.cli.host.thinking.credential.network.communicating.with.chatgpt.auth = { $literal_1 } 인증 서버와 통신하는 중 네트워크 오류가 발생했습니다

journal.cli.host.thinking.credential.path.credential.storage.unreadable.or = { $path }: 자격 증명 저장소를 읽을 수 없거나 손상되었습니다. '{ $literal_1 }' 명령을 실행하세요

journal.cli.host.thinking.credential.this.chatgpt.account.isn.t = 이 { $literal_1 } 계정은 대상이 아닙니다

journal.cli.host.thinking.help = usage: { $syntax }{ $line_break }{ $line_break }저널 생각 방식을 선택하거나 { $term } 인증을 관리합니다.{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_4 }{ $subcommand }{ $spaces_13 }생각 방식 설정 ({ $literal }, { $literal_10 } 또는 { $literal_11 }){ $line_break }{ $spaces_4 }{ $subcommand_12 }{ $spaces_14 }{ $term } 로그인 및 토큰 관리{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.thinking.run.chatgpt.saved.unlogged = 변경 내용을 저장했지만 내 저널이 로그 항목을 확인하지 못했습니다.

journal.cli.host.thinking.run.chatgpt.sign.in.account.mismatch.run.thinking.chatgpt = 계정 불일치: '{ $literal_1 }' 명령을 실행하세요

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.failed.outcome = { $literal_1 } 로그인 실패: { $outcome }

journal.cli.host.thinking.run.chatgpt.sign.in.chatgpt.sign.in.required.run = { $literal_2 } 로그인이 필요합니다: '{ $literal_1 }' 명령을 실행하세요

journal.cli.host.thinking.run.chatgpt.sign.in.signed.in.chatgpt.successfully = { $literal_1 }에 성공적으로 로그인했습니다.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt = { $literal_1 }에서 로그아웃했습니다.

journal.cli.host.thinking.run.chatgpt.sign.out.signed.out.chatgpt.complete.sign = { $literal_1 }에서 로그아웃했습니다.{ $line_break }로그아웃을 완료하려면 { $literal_1 } 계정 설정에서 solstone 연결을 해제하세요.

journal.cli.host.thinking.run.chatgpt.status.plan.usage.declined = 요금제 사용: 거부됨

journal.cli.host.thinking.run.chatgpt.status.status.not.signed.in = 상태: 로그인되지 않음

journal.cli.host.thinking.run.chatgpt.status.status.signed.in = 상태: 로그인됨

journal.cli.host.thinking.set.lane.help = usage: { $syntax }{ $line_break }{ $line_break }저널 생각 방식을 설정합니다 ({ $literal }에서 사용).{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $spaces_2 }{ $choices }{ $line_break }{ $spaces_24 }활성화할 생각 방식.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_9 }{ $spaces_3 }{ $argument } 제공업체: { $literal_12 }, { $literal_13 }, { $literal_14 }, { $literal_15 } 또는 { $literal_16 }{ $line_break }{ $spaces_2 }{ $option_17 }{ $spaces_9 }클라우드 { $argument } 모델 이름{ $line_break }{ $spaces_2 }{ $option_19 }{ $spaces_8 }저널 루트{ $line_break }

journal.cli.host.thinking.set.lane.usage = usage: { $syntax }{ $line_break }

journal.cli.host.thinking.usage = usage: { $syntax }{ $line_break }

journal.cli.host.top.failure = { $command_solstone_journal } top: { $error }

journal.cli.host.top.help = usage: { $syntax }{ $line_break }{ $line_break }서비스, 관찰값, 작업 및 두뇌 활동을 대화형 화면으로 표시합니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_5 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $spaces_2 }{ $option_6 }{ $spaces_2 }자세한 출력 활성화{ $line_break }{ $spaces_2 }{ $option_7 }{ $spaces_4 }디버그 출력 활성화{ $line_break }

journal.cli.host.top.usage = usage: { $syntax }{ $line_break }

journal.cli.host.up.help = usage: { $syntax }{ $line_break }{ $line_break }설치된 저널 서비스가 실행 중이 아니면 시작한 다음 준비될 때까지 기다립니다.{ $line_break }{ $line_break }옵션:{ $line_break }{ $spaces_2 }{ $option }{ $spaces_2 }이 도움말 메시지를 표시하고 종료{ $line_break }

journal.cli.host.usage.commands = 사용법:{ $line_break }{ $commands }

journal.cli.host.warm.development = GAP은 개발 레이아웃의 같은 수준 항목 중 빌드되지 않아 실행되지 않은 항목을 뜻합니다. 이름과 함께 보고되지만 warm을 실패 처리하지 않습니다.

journal.cli.host.warm.inventory = Warm은 호스트 maturin { $bindings } 패키징 리프에 선언된 네이티브 바이너리 { $count }개를 확인합니다.

journal.cli.host.warm.linux.dynamic = Linux에서 { $solstone_core_speakers_analyze } 및 { $solstone_core_vad_analyze } 바이너리는 함께 제공되는 { $onnx } 라이브러리를 동적으로 불러오고, { $solstone_core_vulkan_probe } 바이너리는 호스트 { $vulkan } 로더를 동적으로 불러옵니다. Warm은 시작 여부뿐 아니라 로더 확인까지 검증합니다. { $solstone_core_describe } 바이너리는 여기에서 정적 또는 동적으로 단정하지 않으며, 휠 검증에서는 동적 링크된 { $ffmpeg }만 금지합니다.

journal.cli.host.warm.linux.static = Linux에서 { $solstone_core }, { $solstone_core_journal }, { $solstone_retention }, { $solstone_core_sol }, { $solstone_core_depict } 바이너리는 정적 링크된 musl입니다. Warm은 이들이 시작되어 자체 코드에 도달하는지 확인하며, 동적 로더 확인은 검증할 필요가 없습니다.

journal.cli.host.warm.mac = macOS에서 모든 Mach-O는 { $library } 라이브러리를 링크합니다. 이는 비어 있지 않지만 Linux와 다릅니다. warm은 여기에서 서명, 격리(quarantine) 및 { $dyld } 실패를 드러냅니다.

journal.cli.host.warm.platforms = 플랫폼 제한 warm 행: { $rows }. 적용 대상에 이 호스트가 포함되지 않으면 해당 없음(NOT APPLICABLE)으로 보고하며 warm을 실패 처리하지 않습니다.

journal.cli.host.warm.repair.development = { $space_2 }복구: 구성된 개발 환경에서 이 크레이트를 빌드하세요.

journal.cli.host.warm.repair.execution = { $space_2 }복구: 보고된 호스트 실행 실패를 복구한 다음, 필요하면 소유 호스트 도구를 다시 설치하세요.

journal.cli.host.warm.repair.missing = { $space_2 }복구: 이 환경을 만든 설치 프로그램 제품군으로 소유 호스트 도구를 다시 설치하거나 업그레이드하세요.

journal.cli.host.warm.repair.platform = { $space_2 }복구: 이 플랫폼에서는 복구가 필요하지 않습니다.

journal.cli.host.warm.row.development = GAP { $binary }: { $path } 파일이 개발 실행 파일 옆에 없습니다

journal.cli.host.warm.row.executable = 불러올 수 없음 { $binary }: 현재 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.host.warm.row.exit = 실행됨 { $binary }: 종료 코드 { $code } 반환

journal.cli.host.warm.row.library = 불러올 수 없음 { $binary }: 공유 라이브러리 { $library } 파일을 불러오지 못했습니다

journal.cli.host.warm.row.missing = 누락 { $binary }: { $path } 파일이 실행 중인 실행 파일 옆에 없습니다

journal.cli.host.warm.row.no.code = 불러올 수 없음 { $binary }: 종료 코드 없이 종료되었습니다

journal.cli.host.warm.row.platform = 해당 없음 { $binary }: Linux 전용 바이너리는 이 플랫폼에 해당하지 않습니다

journal.cli.host.warm.row.signal = 불러올 수 없음 { $binary }: { $signal }번 신호로 종료되었습니다

journal.cli.host.warm.row.spawn = 불러올 수 없음 { $binary }: { $path } 파일 실행 실패: { $error }

journal.cli.host.warm.summary = { $quantity ->
    *[other] 요약: 실행 { $ran }개, 누락 { $missing }개, 불러올 수 없음 { $cannot_load }개, GAP { $gaps }개, 해당 없음 { $not_applicable }개.
    }

journal.cli.host.warm.unresolved = { $space_2 }확인되지 않은 라이브러리: { $library }

journal.cli.host.windows.service.adopted.installation.has.no.journal.path = 넘겨받은 설치에 저널 경로가 없습니다

journal.cli.host.windows.service.background.service.is.not.installed = 백그라운드 서비스가 설치되어 있지 않습니다

journal.cli.host.windows.service.background.service.stopped = 백그라운드 서비스가 중지되었습니다

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.changed.run = 내 저널의 백그라운드 지원을 변경하지 못했습니다.{ $break_line }`{ $command_solstone_journal_service_status }` 명령을 실행하여 확인하세요.{ $break_line }세부 정보: { $reason }

journal.cli.host.windows.service.background.support.for.your.journal.couldn.t.be.checked.try = 내 저널의 백그라운드 지원을 확인하지 못했습니다.{ $break_line }잠시 후 다시 시도하세요. 계속 실패하면 아래 세부 정보를 지원 요청에 포함하세요.{ $break_line }세부 정보: { $reason }

journal.cli.host.windows.service.before.uninstall.deadline.is.out.of.range = 제거 전 제한 시간이 범위를 벗어났습니다

journal.cli.host.windows.service.cannot.identify.one.running.service.task = 실행 중인 단일 서비스 작업을 식별하지 못했습니다

journal.cli.host.windows.service.cannot.resolve.task.artifact.directory = 작업 결과물 디렉터리를 확인하지 못했습니다

journal.cli.host.windows.service.clean.uninstall.requires.an.adopted.installation.identity = 완전 제거에는 넘겨받은 설치 식별 정보가 필요합니다

journal.cli.host.windows.service.could.not.clear.prior.update.intent = 이전 업데이트 처리 요청을 지우지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.clear.windows.sign.in.resume = { $literal_windows } 로그인 후 재개 설정을 지우지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.consume.update.intent = 업데이트 처리 요청을 처리하지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.inspect.current.executable = 현재 실행 파일을 검사하지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.load.installation.binding = 설치 연결을 불러오지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.locate.owner.base = 홈 디렉터리를 찾지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.prepare.windows.sign.in.resume = { $literal_windows } 로그인 후 재개를 준비하지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.read.update.intent.record = 업데이트 처리 요청 기록을 읽지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.resolve.identity.root.from.executable.directory = 실행 파일 디렉터리에서 식별 정보 루트를 확인하지 못했습니다

journal.cli.host.windows.service.could.not.resolve.root.token = 루트 토큰을 확인하지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.resolve.uninstall.root = 제거 루트를 확인하지 못했습니다

journal.cli.host.windows.service.could.not.retrieve.user.sid = 사용자 { $literal_sid } 값을 가져오지 못했습니다: { $error }

journal.cli.host.windows.service.could.not.write.update.intent.record = 업데이트 처리 요청 기록을 쓰지 못했습니다: { $error }

journal.cli.host.windows.service.direct.worker.stop.request.direct.worker.observation = 직접 작업자 중지 요청: { $termination }. 직접 작업자 확인 결과: { $observed }

journal.cli.host.windows.service.error.invalid.port = 오류: 잘못된 포트: '{ $port }'

journal.cli.host.windows.service.installation.identity.census.is.unreadable = 설치 식별 정보 전체 집계를 읽을 수 없습니다

journal.cli.host.windows.service.installation.provider.location.is.unavailable = 설치 제공업체 위치를 사용할 수 없습니다

journal.cli.host.windows.service.installed.command.contains.invalid.text = 설치된 명령에 유효하지 않은 텍스트가 있습니다

journal.cli.host.windows.service.installed.task.action.did.not.match.its.readback = 설치된 작업 동작이 다시 읽은 내용과 일치하지 않습니다

journal.cli.host.windows.service.is.registered.expected = { $registered } 항목이 등록되어 있습니다 (예상: { $expected })

journal.cli.host.windows.service.it.belongs.to.a.different.installation.of.the.journal = 저널의 다른 설치에 속합니다

journal.cli.host.windows.service.it.is.registered.to.another.account = 다른 계정에 등록되어 있습니다

journal.cli.host.windows.service.it.runs.the.journal.at.expected = 예상 위치인 { $journal } 대신 { $registered } 경로의 저널을 실행합니다

journal.cli.host.windows.service.journal = 저널: { $error }

journal.cli.host.windows.service.journal.path.contains.invalid.text = 저널 경로에 유효하지 않은 텍스트가 있습니다

journal.cli.host.windows.service.native.process.birth.changed = 네이티브 프로세스 생성 정보가 변경되었습니다

journal.cli.host.windows.service.native.process.birth.is.missing = 네이티브 프로세스 생성 정보가 없습니다

journal.cli.host.windows.service.native.process.pid.is.invalid = 네이티브 프로세스 PID가 잘못되었습니다

journal.cli.host.windows.service.native.windows.directory.is.unavailable = 네이티브 { $literal_windows } 디렉터리를 사용할 수 없습니다

journal.cli.host.windows.service.no.reason = windows에서 이유를 제공하지 않았습니다.

journal.cli.host.windows.service.scheduler.returned.no.task.run.instance = 스케줄러가 작업 실행 인스턴스를 반환하지 않았습니다

journal.cli.host.windows.service.scheduler.rpc.may.have.changed.state.re.inspection.required = 스케줄러 RPC로 인해 상태가 변경되었을 수 있습니다. 다시 검사해야 합니다: { $reason }. { $observation }

journal.cli.host.windows.service.selected.journal.differs.from.the.saved.installation.binding = 선택한 저널이 저장된 설치 연결과 다릅니다

journal.cli.host.windows.service.service.exited.abnormally.cleanup.remains.unverified = 서비스가 비정상 종료되었습니다. 정리가 검증되지 않은 상태로 남아 있습니다

journal.cli.host.windows.service.service.forwarder.admission.is.invalid = 서비스 전달자 진입 심사가 잘못되었습니다

journal.cli.host.windows.service.service.installation.guard.differs.from.the.saved.binding = 서비스 설치 보호 장치가 저장된 연결과 다릅니다

journal.cli.host.windows.service.service.readiness.has.no.exact.native.identity = 서비스 준비 상태에 정확한 네이티브 식별 정보가 없습니다

journal.cli.host.windows.service.service.readiness.has.no.installed.forwarder.admission = 서비스 준비 상태에 설치된 전달자 진입 심사가 없습니다

journal.cli.host.windows.service.service.readiness.identity.changed = 서비스 준비 상태 식별 정보가 변경되었습니다

journal.cli.host.windows.service.service.run.exited.during.admission = 실행 진입 심사 중 서비스가 종료되었습니다

journal.cli.host.windows.service.service.scheduler.instance.does.not.match.its.admitted.forwarder = 서비스 스케줄러 인스턴스가 진입 심사를 통과한 전달자와 일치하지 않습니다

journal.cli.host.windows.service.service.stop.deadline.elapsed.cleanup.remains.unverified = 서비스 중지 제한 시간이 지났습니다. 정리가 검증되지 않은 상태로 남아 있습니다

journal.cli.host.windows.service.service.task.changed.during.run.admission = 실행 진입 심사 중 서비스 작업이 변경되었습니다

journal.cli.host.windows.service.service.task.changed.during.start = 시작 중 서비스 작업이 변경되었습니다

journal.cli.host.windows.service.service.task.changed.during.stop = 중지 중 서비스 작업이 변경되었습니다

journal.cli.host.windows.service.service.task.changed.while.recording.its.state = 상태를 기록하는 중 서비스 작업이 변경되었습니다

journal.cli.host.windows.service.service.task.deletion.was.not.observed = 서비스 작업 삭제가 확인되지 않았습니다

journal.cli.host.windows.service.service.task.differs.from.the.current.installation.binding = 서비스 작업이 현재 설치 연결과 다릅니다

journal.cli.host.windows.service.service.task.instance.changed.during.stop = 중지 중 서비스 작업 인스턴스가 변경되었습니다

journal.cli.host.windows.service.service.task.instance.changed.while.retaining.native.handles = 네이티브 핸들을 유지하는 중 서비스 작업 인스턴스가 변경되었습니다

journal.cli.host.windows.service.service.task.is.absent.and.its.forwarder.cleanup.cannot.be = 서비스 작업이 없으며 전달자 정리를 검증할 수 없습니다

journal.cli.host.windows.service.service.task.is.not.installed = 서비스 작업이 설치되어 있지 않습니다

journal.cli.host.windows.service.stop.before.switching = 다른 폴더로 전환하기 전에 내 저널을 중지하세요

journal.cli.host.windows.service.stopped.background.support.for.your.journal.starts.again.when.you = 중지됨: 다음 로그인 시 내 저널의 백그라운드 지원이 다시 시작됩니다.

journal.cli.host.windows.service.stopped.background.support.for.your.journal.stays.off.until.you = 중지됨: 내 저널의 백그라운드 지원은 직접 시작하거나 저널 앱을 열 때까지 꺼진 상태로 유지됩니다.

journal.cli.host.windows.service.supervisor.readiness.not.ready = 슈퍼바이저 준비 상태: 준비되지 않음

journal.cli.host.windows.service.supervisor.readiness.ready = 슈퍼바이저 준비 상태: 준비됨

journal.cli.host.windows.service.switch.changed = 전환 중 내 저널의 폴더 설정이 변경되었습니다. 다시 시도하기 전에 사용할 폴더를 확인하세요.

journal.cli.host.windows.service.switch.check.folder = { $previous } 경로에서 { $target } 경로로의 전환을 확인하지 못했습니다. 사용할 폴더를 확인한 다음 다시 선택해 보세요. 그래도 되지 않으면 지원팀에 문의하세요.

journal.cli.host.windows.service.switch.config.unreadable = 저장된 저널 설정을 읽지 못했습니다: { $error }

journal.cli.host.windows.service.switch.folder.missing = 해당 저널 폴더가 없습니다

journal.cli.host.windows.service.switch.folder.unwritable = windows에서 { $path } 폴더에 파일을 저장할 수 없으므로 해당 위치에서 저널을 실행할 수 없습니다. 현재 { $current } 폴더의 저널을 계속 사용 중입니다. 해당 폴더에 파일을 저장할 권한을 확보한 다음 다시 시도하세요.

journal.cli.host.windows.service.switch.restart = { $target } 폴더의 저널이 아직 중지되지 않았습니다. 폴더를 전환하기 전에 컴퓨터를 다시 시작하세요.

journal.cli.host.windows.service.switch.returned.not.started = { $target } 폴더의 저널이 시작되지 않아 { $previous } 폴더의 저널로 되돌아왔지만, 그 저널도 시작되지 않았습니다. 잠시 기다린 다음 내 저널을 시작하세요.

journal.cli.host.windows.service.switch.returned.running = { $target } 폴더의 저널이 시작되지 않아 { $previous } 폴더의 저널로 되돌아왔으며 실행 중입니다.

journal.cli.host.windows.service.switch.returned.stopped = { $target } 폴더의 저널이 시작되지 않아 { $previous } 폴더의 저널로 되돌아왔습니다. 전환하기 전과 마찬가지로 여전히 중지된 상태입니다.

journal.cli.host.windows.service.switch.rollback.failed = 내 저널이 사용하는 폴더를 확인하지 못했습니다 ({ $error })

journal.cli.host.windows.service.switch.stayed = 내 저널은 여전히 { $target } 폴더로 설정되어 있습니다. { $previous } 폴더로 돌아가려면 몇 분 기다린 다음 다시 전환해 보세요.

journal.cli.host.windows.service.systemroot.is.unavailable = SystemRoot를 사용할 수 없습니다

journal.cli.host.windows.service.task = 작업: { $task }

journal.cli.host.windows.service.task.control.deadline.elapsed.before.spawn = 실행 전 작업 제어 제한 시간이 지났습니다

journal.cli.host.windows.service.task.control.exchange.failed = 작업 제어 교환 실패: { $error }

journal.cli.host.windows.service.task.control.exchange.failed.worker.channel.closed = 작업 제어 교환 실패: 작업자 채널이 닫혔습니다

journal.cli.host.windows.service.task.control.exchange.timed.out = 작업 제어 교환 시간이 초과되었습니다

journal.cli.host.windows.service.task.control.input.exceeds.its.byte.limit = 작업 제어 입력이 바이트 제한을 초과했습니다

journal.cli.host.windows.service.task.control.output.exceeds.its.byte.limit = 작업 제어 출력이 바이트 제한을 초과했습니다

journal.cli.host.windows.service.task.control.spawn.failed = 작업 제어 실행 실패: { $error }

journal.cli.host.windows.service.task.control.stdio.missing = 작업 제어 표준 I/O가 없습니다

journal.cli.host.windows.service.task.control.worker.exited = 작업 제어 작업자가 종료되었습니다

journal.cli.host.windows.service.task.operation.returned.inconsistent.evidence = 작업 처리 결과로 일관되지 않은 근거가 반환되었습니다

journal.cli.host.windows.service.task.operation.returned.invalid.json = 작업 처리 결과로 잘못된 { $literal_json } 형식이 반환되었습니다

journal.cli.host.windows.service.task.profile.unconfirmed = 저장된 서비스 작업 프로파일을 확인하지 못했습니다

journal.cli.host.windows.service.task.request.is.not.a.json.object = 작업 요청이 { $literal_json } 객체가 아닙니다

journal.cli.host.windows.service.task.xml.readback.missing = 작업 XML 다시 읽기 내용이 없습니다

journal.cli.host.windows.service.the.installed.solstone.exe.facade.is.unavailable = 설치된 solstone.exe 파일이 없습니다

journal.cli.host.windows.service.the.registered.task.has.no.readable.definition = 등록된 작업에 읽을 수 있는 정의가 없습니다

journal.cli.host.windows.service.update.intent.record.is.invalid = 업데이트 처리 요청 기록이 잘못되었습니다

journal.cli.host.windows.service.windows.run.key.was.not.opened = { $literal_windows } Run 키를 열지 못했습니다

journal.cli.host.windows.service.windows.service.action.contains.non.unicode.text = windows 서비스 동작에 Unicode가 아닌 텍스트가 포함되어 있습니다

journal.cli.host.windows.service.windows.service.action.differs.from.the.complete.saved.binding = windows 서비스 동작이 저장된 전체 연결과 다릅니다

journal.cli.host.windows.service.windows.service.binding.unavailable = windows 서비스 연결을 사용할 수 없습니다

journal.cli.host.windows.service.windows.sign.in.resume.command.exceeds.the.run.key.limit = { $literal_windows } 로그인 후 재개 명령이 Run 키 제한을 초과했거나 경로가 잘못되었습니다

journal.cli.host.windows.service.windows.sign.in.resume.failed.windows.error = { $literal_windows } 로그인 후 재개 { $action } 실패 ({ $literal_windows } 오류 { $code })

journal.cli.host.windows.service.windows.sign.in.resume.registry.readback.differed = { $literal_windows } 로그인 후 재개 레지스트리 다시 읽기 내용이 다릅니다

journal.cli.host.windows.service.your.journal.didn.t.report.ready.so.the.start.can = 내 저널이 준비 상태를 보고하지 않아 시작을 확인할 수 없습니다. 원인을 보려면 `{ $command_solstone_journal_service } logs` 명령을 실행하세요

journal.cli.host.windows.service.your.journal.is.ready = 내 저널이 준비되었습니다

journal.cli.share.activities = { $facet }의 { $day } 활동 목록을 읽지 못했습니다: { $detail }

journal.cli.share.activity.missing = { $facet }의 { $day }에 '{ $activity }' 활동이 없습니다

journal.cli.share.activity.unmatched = 활동 '{ $activity }' 항목이 { $person } 님과 일치하지 않습니다

journal.cli.share.facets = 패싯 목록을 표시하지 못했습니다: { $detail }

journal.cli.share.failure = { $command }: { $detail }

journal.cli.share.help.match = usage: { $syntax }{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }개체 ID 또는 사람의 고유 이름/별칭{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }읽을 날짜{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }이 패싯만 (기본값: 모든 패싯)

journal.cli.share.help.package = usage: { $syntax }{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $person_option }{ $gap_3 }개체 ID 또는 사람의 고유 이름/별칭{ $line_break }{ $indent_2 }{ $day_option }{ $gap_4 }활동 날짜{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_5 }활동 패싯{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_5 }활동 ID

journal.cli.share.help.root = usage: { $syntax }{ $line_break }{ $line_break }연결된 사람과 함께한 활동을 찾고 공유될 내용을 미리 봅니다.{ $line_break }두 하위 명령 모두 저널을 읽기만 합니다.{ $line_break }{ $line_break }명령:{ $line_break }{ $match_command }사람과 일치하는 해당 날짜의 활동 목록 ({ $json } 줄 단위){ $line_break }{ $package_command }일치하는 활동 하나의 범위 지정 요약 패키지 출력

journal.cli.share.parse.argument = { $command }: 오류: 인식할 수 없는 인수 '{ $argument }'

journal.cli.share.parse.duplicate = { $command }: 오류: { $flag } 옵션을 두 번 이상 지정했습니다

journal.cli.share.parse.encoding = { $command }: 오류: 인수는 올바른 { $encoding } 형식이어야 합니다

journal.cli.share.parse.missing = { $command }: 오류: 하위 명령이 필요합니다

journal.cli.share.parse.required = { $command }: 오류: { $option } 옵션이 필요합니다

journal.cli.share.parse.unknown = { $command }: 오류: 알 수 없는 하위 명령 '{ $argument }'

journal.cli.share.parse.value = { $command }: 오류: { $flag } 옵션에는 값이 필요합니다

journal.cli.share.provider.activity.unavailable = 활동 요약을 사용할 수 없습니다: { $detail }

journal.cli.share.provider.child.cleanup = { $primary } (정리: { $cleanup })

journal.cli.share.provider.child.exit = 종료 코드 { $code }

journal.cli.share.provider.child.exit.signal = 종료 코드 { $code }, 신호 { $signal }

journal.cli.share.provider.child.invalid = 잘못된 하위 응답 ({ $status }): { $detail }. { $stdin_closed_early_field }{ $early }. { $stdout_field }{ $out }. { $stderr_field }{ $err }

journal.cli.share.provider.child.process = 프로세스 I/O 실패: { $primary }. { $status_field }{ $status }. { $stdin_closed_early_field }{ $early }. { $stdout_field }{ $out }. { $stderr_field }{ $err }

journal.cli.share.provider.child.process.cleanup = 프로세스 I/O 실패: { $primary }. { $status_field }{ $status }. { $stdin_closed_early_field }{ $early }. { $stdout_field }{ $out }. { $stderr_field }{ $err }. { $cleanup_field }{ $cleanup }

journal.cli.share.provider.child.protocol = 프로토콜 { $reason } ({ $status }): { $detail }. { $stdin_closed_early_field }{ $early }. { $stdout_field }{ $out }. { $stderr_field }{ $err }

journal.cli.share.provider.child.signal = 신호 { $signal }

journal.cli.share.provider.child.status.unknown = 상태 알 수 없음

journal.cli.share.provider.child.truncated = { $bytes } [잘림]

journal.cli.share.provider.child.unavailable = 확인할 수 없음

journal.cli.share.provider.child.unexpected = 예기치 않은 하위 프로세스 ({ $status }). { $stdin_closed_early_field }{ $early }. { $stdout_field }{ $out }. { $stderr_field }{ $err }

journal.cli.share.provider.entities.read = 개체 목록을 읽지 못했습니다: { $detail }

journal.cli.share.provider.entity.invalid = 저널 개체 { $entity } 항목을 불러오지 못했습니다: { $detail }

journal.cli.share.provider.matching = { $entity } 대상 { $facet }/{ $day }/{ $activity } 일치 항목 확인 중

journal.cli.share.provider.model.unconfigured = 아직 선택한 모델이 없습니다. 생각 화면에서 하나를 선택하세요.

journal.cli.share.provider.person.absent = 이 저널에는 '{ $query }' 이름의 사람이 없습니다

journal.cli.share.provider.person.ambiguous = '{ $query }' 이름이 두 명 이상의 사람을 가리킵니다 ({ $people }). 개체 ID를 사용하세요

journal.cli.share.provider.presence.unavailable = 함께 있음 확인을 사용할 수 없습니다: { $detail }

journal.cli.share.provider.segment.unavailable = 구간 요약을 사용할 수 없습니다: { $detail }

journal.cli.share.provider.talent.invalid = 처리 모듈 '{ $talent }' 항목이 잘못된 { $json } 형식을 반환했습니다: { $error }

journal.cli.share.provider.talent.prepare = 처리 모듈 '{ $talent }': { $detail }

journal.cli.share.provider.talent.timeout.numeric = 구성 '{ $talent }'에 숫자가 아닌 { $timeout_s_field } 값이 선언되어 있습니다

journal.cli.share.provider.talent.timeout.range = 구성 '{ $talent }'의 { $timeout_s_field } 값이 지원 범위를 벗어났습니다

journal.cli.share.provider.talent.tokens = 처리 모듈 '{ $talent }'에 { $max_output_tokens_field } 선언이 없습니다

journal.cli.share.provider.talent.type = 지원하지 않는 처리 모듈 유형: { $kind }

journal.cli.share.provider.talent.unfinished = 처리 모듈 '{ $talent }' 항목이 완료되지 않았습니다: { $outcome }

journal.cli.share.startup.failed = { $command } 실패: { $detail }

journal.cli.share.startup.runtime.current = 작업자 실행 파일을 확인하지 못했습니다: { $error }

journal.cli.share.startup.runtime.parent = 작업자 실행 파일에 상위 디렉터리가 없습니다: { $path }

journal.cli.share.startup.runtime.root = 실행 파일 디렉터리에서 설치 루트를 확인하지 못했습니다: { $path }

journal.cli.share.startup.sibling.missing = { $command } 실패: 같은 수준의 실행 파일 { $path } 없음

journal.cli.share.startup.sibling.parent = { $command } 실패: 현재 실행 파일에 상위 디렉터리가 없습니다

journal.cli.share.transport.child.inspect = 종료 전 하위 프로세스를 검사하지 못했습니다: { $detail }

journal.cli.share.transport.child.reap = 하위 프로세스를 정리하지 못했습니다: { $detail }

journal.cli.share.transport.child.retry = 하위 프로세스 정리를 다시 시도하지 못했습니다: { $detail }

journal.cli.share.transport.child.terminate = 하위 프로세스를 종료하지 못했습니다: { $detail }

journal.cli.share.transport.collector = { $pipe } 수집기: { $detail }

journal.cli.share.transport.collector.panic = { $pipe } 수집기: 스레드 패닉

journal.cli.share.transport.field.array = { $field } 필드는 배열 또는 null이어야 합니다

journal.cli.share.transport.field.boolean = { $field } 필드는 불린이어야 합니다

journal.cli.share.transport.field.optional = { $field } 필드는 문자열 또는 null이어야 합니다

journal.cli.share.transport.field.string = { $field } 필드는 문자열이어야 합니다

journal.cli.share.transport.field.strings = { $field } 필드는 문자열만 포함해야 합니다

journal.cli.share.transport.object = 항목은 { $json } 객체여야 합니다

journal.cli.share.transport.outcome = 지원하지 않는 응답 결과입니다

journal.cli.share.transport.pipe.missing = 와이어 { $pipe } 파이프를 사용할 수 없습니다

journal.cli.share.transport.request.empty = { $contents } 값은 비워 둘 수 없습니다

journal.cli.share.transport.request.overflow = { $overflow } 기능은 첫 번째 내용 부분이 텍스트여야 합니다

journal.cli.share.transport.schema = 지원하지 않는 항목 스키마입니다

journal.cli.share.transport.stdout.limit = { $stdout } 출력이 { $limit }바이트에서 잘렸습니다

journal.cli.share.transport.usage = { $usage } 필드는 필수입니다

journal.cli.share.transport.worker.channel = 파이프 작업자 완료 채널 오류: { $detail }

journal.cli.share.transport.worker.join = { $pipe } 작업자 스레드 종료 대기 실패: 스레드 패닉

journal.cli.share.transport.worker.start = { $pipe } 작업자를 시작하지 못했습니다: { $detail }

journal.cli.share.transport.writer = { $stdin } 쓰기 스레드 오류: { $detail }

journal.cli.share.transport.writer.panic = { $stdin } 쓰기 스레드 패닉

journal.cli.share.usage.match = usage: { $syntax }

journal.cli.share.usage.package = usage: { $syntax }

journal.cli.share.usage.root = usage: { $syntax }

journal.cli.streams.arguments = usage: { $syntax }{ $break }{ $command }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.streams.empty = 스트림을 찾지 못했습니다

journal.cli.streams.header.day = 마지막 날짜

journal.cli.streams.header.name = 이름

journal.cli.streams.header.segment = 마지막 구간

journal.cli.streams.header.sequence = 순번

journal.cli.streams.header.type = 유형

journal.cli.streams.help = usage: { $syntax }{ $paragraph }스트림 식별 정보를 검사하고 관리합니다{ $paragraph }위치 인수:{ $break }{ $indent }{ $name_input }{ $name_space }검사할 스트림 이름 (생략 시 모든 스트림 표시){ $paragraph }옵션:{ $break }{ $indent }{ $help_input }{ $help_space }이 도움말 메시지를 표시하고 종료{ $break }{ $indent }{ $rebuild_input }{ $rebuild_space }구간별 표시에서 스트림 상태 다시 만들기{ $break }{ $indent }{ $verbose_input }{ $verbose_space }자세한 출력 활성화{ $break }{ $indent }{ $debug_input }{ $debug_space }디버그 로깅 활성화

journal.cli.streams.inspect.malformed = 스트림 { $path } 경로를 읽지 못했습니다: 형식이 잘못된 항목

journal.cli.streams.inspect.not.found = 스트림을 찾지 못했습니다: { $name }

journal.cli.streams.list.error = 스트림 목록을 표시하지 못했습니다: { $error }

journal.cli.streams.marker.sequence = 읽을 수 없는 표시 { $path }: 잘못된 순번

journal.cli.streams.marker.unreadable = 읽을 수 없는 표시 { $path }: 표시를 읽지 못했습니다

journal.cli.streams.rebuild.empty = { $segment_quantity ->
    *[other] 스트림을 찾지 못했습니다 (구간 { $segments }개 스캔함)
}

journal.cli.streams.rebuild.result = { $stream_quantity ->
    *[other] { $segment_quantity ->
        *[other] 구간 { $segments }개에서 스트림 { $streams }개를 다시 만들었습니다:
    }
}

journal.cli.streams.record.malformed = 스트림 항목 { $path } 경로를 읽지 못했습니다: 형식이 잘못된 항목

journal.cli.streams.repair.ahead = { $stream }: 스트림 상태 순번이 표시보다 앞서 있습니다. 변경하지 않았습니다

journal.cli.streams.repair.locked = { $stream }: { $path } 경로를 잠그지 못했습니다. 변경하지 않았습니다

journal.cli.streams.repair.malformed = { $stream }: { $path } 경로에 형식이 잘못된 스트림 항목이 있습니다. 변경하지 않았습니다

journal.cli.streams.repair.missing = { $stream }: { $path } 경로에 스트림 항목이 없습니다. 변경하지 않았습니다

journal.cli.streams.repair.write.failed = { $stream }: { $path } 경로 쓰기 실패: 원자적 반영 실패

journal.cli.streams.segments.error = 구간 목록을 표시하지 못했습니다: { $error }

journal.cli.streams.supervisor = 저널이 실행 중이 아닙니다. '{ $command }' 명령으로 시작하고 다시 시도하세요.

journal.cli.talent.compose.facet.missing = 패싯 '{ $facet }' 항목을 찾지 못했습니다

journal.cli.talent.compose.prompt.path.has.no.parent = 처리 모듈 { $talent }: 프롬프트 경로에 상위 디렉터리가 없습니다

journal.cli.talent.compose.prompt.path.is.missing = 처리 모듈 { $talent }: 프롬프트 경로가 없습니다

journal.cli.talent.compose.schema.directory.is.unavailable = 처리 모듈 { $talent }: 스키마 디렉터리를 사용할 수 없습니다: { $error }

journal.cli.talent.compose.schema.file.could.not.be.read = 처리 모듈 { $talent }: 스키마 파일을 읽지 못했습니다: { $error }

journal.cli.talent.compose.schema.file.is.not.a.valid.json.schema = 처리 모듈 { $talent }: 스키마 파일이 올바른 { $schema_format } 형식이 아닙니다: { $path }

journal.cli.talent.compose.schema.file.is.not.valid.json = 처리 모듈 { $talent }: 스키마 파일이 올바른 { $json } 형식이 아닙니다: { $path }

journal.cli.talent.compose.schema.file.not.found.cause = 처리 모듈 { $talent }: 스키마 파일을 찾지 못했습니다: { $error }

journal.cli.talent.compose.schema.file.not.found.path = 처리 모듈 { $talent }: 스키마 파일을 찾지 못했습니다: { $path }

journal.cli.talent.compose.schema.must.be.a.string.got = 처리 모듈 { $talent }: 스키마는 문자열이어야 합니다 ({ $type_name } 수신): { $value }

journal.cli.talent.compose.schema.path.escapes.talent.directory = 처리 모듈 { $talent }: 스키마 경로가 처리 모듈 디렉터리를 벗어났습니다: { $path }

journal.cli.talent.compose.schema.path.must.be.relative = 처리 모듈 { $talent }: 스키마 경로는 상대 경로여야 합니다: { $path }

journal.cli.talent.compose.schema.path.must.not.contain = 처리 모듈 { $talent }: 스키마 경로에는 '..' 항목을 포함할 수 없습니다: { $path }

journal.cli.talent.compose.settings = 저널 구성을 읽지 못했습니다: { $detail }

journal.cli.talent.config.access.retired = 프롬프트 '{ $talent }' 항목이 지원이 끝난 { $access_tier } 필드를 설정합니다

journal.cli.talent.config.activities = 활동 예약 프롬프트 '{ $talent }' 항목에는 비어 있지 않은 { $activities } 목록이 필요합니다 (일치할 활동 유형 또는 모든 유형의 경우 { $all_types }).

journal.cli.talent.config.budget.invalid = 프롬프트 '{ $talent }'의 { $max_output_tokens } 값 { $value } 형식이 잘못되었습니다. 함께 제공되는 모델에서 측정한 양의 정수가 필요합니다.

journal.cli.talent.config.budget.required = 프롬프트 '{ $talent }'에 필수 { $max_output_tokens } 필드가 없습니다. 함께 제공되는 모델에서 최대 출력을 측정하고 1.5배 값을 256의 배수로 올림하여 선언하세요.

journal.cli.talent.config.budget.retired = 프롬프트 '{ $talent }' 항목이 지원이 끝난 { $thinking_budget } 필드를 선언합니다. 생각 설정은 소유자 본인의 모델에 대해 생각 화면에서만 지정합니다.

journal.cli.talent.config.cwd.retired = 프롬프트 '{ $talent }' 항목이 지원이 끝난 { $cwd } 필드를 설정합니다

journal.cli.talent.config.frontmatter = { $path } 파일의 프런트매터를 구문 분석하지 못했습니다

journal.cli.talent.config.output.required = 프롬프트 '{ $talent }' 항목은 type={ $generate }이지만 필수 { $output } 필드가 없습니다.

journal.cli.talent.config.priority = 예약 프롬프트 '{ $talent }'에 필수 { $priority } 필드가 없습니다. { $schedule } 값이 있는 모든 프롬프트는 우선순위를 명시해야 합니다.

journal.cli.talent.config.read = { $path } 파일을 읽지 못했습니다: { $error }

journal.cli.talent.config.stat = { $path } 파일 상태를 확인하지 못했습니다: { $error }

journal.cli.talent.config.stem = 처리 모듈 파일 이름에 { $encoding } 기본 이름이 없습니다: { $path }

journal.cli.talent.config.type.invalid = 프롬프트 '{ $talent }'의 유형 { $value } 값이 잘못되었습니다. 예상값: { $generate }.

journal.cli.talent.config.type.required = 프롬프트 '{ $talent }'에 output이 있지만 필수 { $type } 필드가 없습니다.

journal.cli.talent.daily.accepted.response = 수락된 응답이 없습니다

journal.cli.talent.daily.accepted.result = 수락된 일일 결과가 없습니다

journal.cli.talent.daily.artifact.before = 충돌: 프롬프트 준비 후 필수 결과물이 변경되었습니다

journal.cli.talent.daily.artifact.changed = 충돌: 준비 후 필수 출력이 변경되었습니다

journal.cli.talent.daily.artifact.snapshot = 고정된 필수 결과물 스냅샷이 없습니다

journal.cli.talent.daily.artifact.snapshot.invalid = 잘못된 고정 결과물 스냅샷: { $error }

journal.cli.talent.daily.attempt.day = 일일 시도 날짜가 없습니다

journal.cli.talent.daily.attempt.day.invalid = 잘못된 일일 시도 날짜

journal.cli.talent.daily.attempt.mismatch = 일일 { $key } 불일치

journal.cli.talent.daily.attempt.token = 일일 시도 토큰이 없습니다

journal.cli.talent.daily.commit.observer = 개체 사실 상태가 필요합니다

journal.cli.talent.daily.commit.suggest = 개체 제안 상태가 필요합니다

journal.cli.talent.daily.commit.text = 텍스트 출력이 필요합니다

journal.cli.talent.daily.facet.changed = 충돌: 프롬프트 준비 후 이 항목이 속한 패싯이 변경되었습니다

journal.cli.talent.daily.facet.identity = 고정된 패싯 식별 정보가 없습니다

journal.cli.talent.daily.facet.path = 잘못된 패싯 출력 경로

journal.cli.talent.daily.maintenance.changed = 충돌: 프롬프트 준비 후 일일 시간이 변경되었습니다

journal.cli.talent.daily.maintenance.output = 잘못된 유지 관리 출력: { $error }

journal.cli.talent.daily.maintenance.primary = 유지 관리 출력에 primary 값이 없습니다

journal.cli.talent.daily.maintenance.snapshot = 고정된 일일 시간 스냅샷이 없습니다

journal.cli.talent.daily.observer.changed = 충돌: 프롬프트 준비 후 관찰값이 변경되었습니다

journal.cli.talent.daily.observer.conflict = 충돌: { $error }

journal.cli.talent.daily.observer.entity.gone = 충돌: 관찰값 개체가 사라졌습니다

journal.cli.talent.daily.observer.validation = 유효성 검사: { $error }

journal.cli.talent.daily.output.outside = 일일 출력이 저널 밖에 있습니다

journal.cli.talent.daily.output.path = 잘못된 일일 출력 경로

journal.cli.talent.daily.owner.alias.claimed = 충돌: 준비 후 승격 별칭이 선점되었습니다

journal.cli.talent.daily.owner.alias.target.detached = 충돌: 별칭 대상이 더 이상 연결되어 있지 않습니다

journal.cli.talent.daily.owner.identity.blocked.facet = 충돌: 이 패싯에서 승격 이름이 숨겨져 있습니다

journal.cli.talent.daily.owner.identity.blocked.hidden = 충돌: 개체가 숨겨져 있어 이름을 변경하지 않았습니다

journal.cli.talent.daily.owner.identity.blocked.identity = 충돌: 승격 식별 정보가 숨겨져 있습니다

journal.cli.talent.daily.owner.identity.changed = 충돌: 준비 후 승격 식별 정보가 변경되었습니다

journal.cli.talent.daily.owner.identity.deleted = 충돌: 준비 후 승격 식별 정보가 삭제되었습니다

journal.cli.talent.daily.owner.identity.disappeared = 충돌: 승격 식별 정보가 사라졌습니다

journal.cli.talent.daily.owner.identity.map.group.lost = 충돌: 승격 { $name } 항목이 { $directory } 경로와 일치하지만 그 경로의 식별 정보 맵 그룹이 없어졌습니다

journal.cli.talent.daily.owner.identity.merged = 충돌: 준비 후 승격 식별 정보가 합쳐져 없어졌습니다

journal.cli.talent.daily.owner.identity.moved = 충돌: 준비 후 승격 식별 정보가 이동했습니다

journal.cli.talent.daily.owner.identity.unreadable = 충돌: 승격 { $name } 항목에서 만든 개체 ID { $slug } 항목의 식별 정보 { $directory } 경로를 읽을 수 없습니다

journal.cli.talent.daily.owner.merge.proposals.changed = 충돌: 준비 후 합칠 후보가 변경되었습니다

journal.cli.talent.daily.owner.name.matches.multiple = 충돌: 승격 { $name } 항목이 이름으로 식별 정보 { $count }개와 일치합니다

journal.cli.talent.daily.owner.no.usable.entity.id = 충돌: 승격 { $name } 항목에 사용할 수 있는 개체 ID가 없습니다

journal.cli.talent.daily.owner.owning.facet.changed.absent = 충돌: 이 항목이 속한 패싯이 더 이상 존재하지 않습니다

journal.cli.talent.daily.owner.owning.facet.changed.invalid = 충돌: 이 항목이 속한 패싯에 유효한 고정 식별 정보가 없습니다

journal.cli.talent.daily.owner.owning.facet.changed.replaced = 충돌: 준비 후 이 항목이 속한 패싯이 교체되었습니다

journal.cli.talent.daily.owner.principal.grant.refused.exists = 충돌: 저널 소유자가 이미 존재하므로 이 사람은 소유자로 표시되지 않습니다

journal.cli.talent.daily.owner.principal.grant.refused.name = 충돌: 설정된 소유자 이름이 더 이상 이 사람과 일치하지 않습니다

journal.cli.talent.daily.owner.principal.settings = 저널 설정을 읽지 못해 이 사람을 소유자로 표시하지 않았습니다

journal.cli.talent.daily.owner.promoted.entity.blocked.hidden = 충돌: 승격된 개체가 숨겨져 있습니다

journal.cli.talent.daily.owner.promoted.entity.blocked.name = 충돌: 승격된 개체 { $name } 항목이 숨겨져 있습니다

journal.cli.talent.daily.owner.relationship.changed = 충돌: 준비 후 승격 관계가 변경되었습니다

journal.cli.talent.daily.owner.relationship.occupied = 충돌: 승격 { $name } 항목에 관계 디렉터리 { $relationship_dir } 경로가 필요하지만 이미 사용 중입니다

journal.cli.talent.daily.packet.absent = 일일 시도에 고정된 패킷이 없습니다

journal.cli.talent.daily.packet.digest = 일일 패킷 다이제스트 불일치

journal.cli.talent.daily.packet.scope = 일일 패킷 범위 불일치

journal.cli.talent.daily.packet.talent = 일일 패킷 처리 모듈 불일치

journal.cli.talent.daily.parse.entities = entities 값은 배열이어야 합니다

journal.cli.talent.daily.parse.output = 출력을 JSON으로 구문 분석하지 못했습니다: { $error }

journal.cli.talent.daily.publication.plan = 반영하려면 유지된 생성 결과와 정확한 준비 계획이 필요합니다

journal.cli.talent.daily.publication.record = 반영 항목이 없습니다

journal.cli.talent.daily.response.malformed = 유지된 일일 응답의 형식이 잘못되었습니다

journal.cli.talent.daily.retry.scope = 일일 재시도 범위가 변경되었습니다

journal.cli.talent.daily.review.aliases = 검토 승격에 별칭이 없습니다

journal.cli.talent.daily.review.eligibility = 고정된 검토 자격 정보가 없습니다

journal.cli.talent.daily.review.hints = 고정된 검토 힌트가 없습니다

journal.cli.talent.daily.review.inputs = 고정된 검토 진입 심사 입력이 없습니다

journal.cli.talent.daily.review.merges = 검토 출력에 merges 배열이 없습니다

journal.cli.talent.daily.review.name = 고정된 후보에 이름이 없습니다

journal.cli.talent.daily.review.owner = 고정된 검토 소유 항목 상태가 없습니다

journal.cli.talent.daily.review.promotion = 고정된 승격 소유 항목 상태가 없습니다

journal.cli.talent.daily.review.promotion.changed = 충돌: 프롬프트 준비 후 승격 소유 항목 상태가 변경되었습니다

journal.cli.talent.daily.review.promotions = 검토 출력에 promotions 배열이 없습니다

journal.cli.talent.daily.review.proposals = 고정된 제안 상태가 없습니다

journal.cli.talent.daily.review.proposals.changed = 충돌: 프롬프트 준비 후 합칠 후보가 변경되었습니다

journal.cli.talent.daily.review.type = 고정된 후보에 유형이 없습니다

journal.cli.talent.daily.type = 지원하지 않는 처리 모듈 유형: { $kind }

journal.cli.talent.daily.validation.aliases = 유효성 검사: 승격된 검토 후보에는 aliases 배열이 포함되어야 합니다

journal.cli.talent.daily.validation.json = 유효성 검사: 잘못된 { $shape } JSON: { $error }

journal.cli.talent.daily.validation.maintenance.missing = 유효성 검사: 유지 관리 primary 값이 없습니다

journal.cli.talent.daily.validation.maintenance.time = 유효성 검사: 유지 관리 primary 값은 HH:MM 형식이어야 합니다

journal.cli.talent.daily.validation.merges = 유효성 검사: 검토 merges 값은 배열이어야 합니다

journal.cli.talent.daily.validation.observer = 유효성 검사: entities:entity_observer에는 entities 배열이 필요합니다

journal.cli.talent.daily.validation.promotions = 유효성 검사: 검토 promotions 값은 배열이어야 합니다

journal.cli.talent.daily.validation.suggest = 유효성 검사: suggest entities 값은 배열이어야 합니다

journal.cli.talent.daily.write.contract = 지원하지 않는 일일 쓰기 규약: { $talent }

journal.cli.talent.error.list.choice = usage: { $syntax }{ $line_break }{ $program }: 오류: 인수 { $flag }: 잘못된 선택: '{ $value }' ({ $choices } 중에서 선택)

journal.cli.talent.error.list.unknown = usage: { $syntax }{ $line_break }{ $program }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.talent.error.list.value = usage: { $syntax }{ $line_break }{ $program }: 오류: 인수 { $flag }: 인수 1개가 필요합니다

journal.cli.talent.error.log.required = usage: { $syntax }{ $line_break }{ $program }: 오류: 다음 인수가 필요합니다: { $arguments }

journal.cli.talent.error.logs.count = usage: { $syntax }{ $line_break }{ $program }: 오류: 인수 { $count_options }: 잘못된 정수 값: '{ $value }'

journal.cli.talent.error.logs.value = usage: { $syntax }{ $line_break }{ $program }: 오류: 인수 { $flag }: 인수 1개가 필요합니다

journal.cli.talent.error.passages.required = usage: { $syntax }{ $line_break }{ $program }: 오류: 다음 인수가 필요합니다: { $arguments }

journal.cli.talent.error.passages.unknown = usage: { $syntax }{ $line_break }{ $program }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.talent.error.passages.value = usage: { $syntax }{ $line_break }{ $program }: 오류: 인수 { $flag }: 인수 1개가 필요합니다

journal.cli.talent.error.root.choice = usage: { $syntax }{ $line_break }{ $program }: 오류: 인수 { $subcommand }: 잘못된 선택: '{ $value }' ({ $choices } 중에서 선택)

journal.cli.talent.error.root.encoding = usage: { $syntax }{ $line_break }{ $program }: 오류: 인수가 올바른 { $encoding } 형식이 아닙니다

journal.cli.talent.error.root.unknown = usage: { $syntax }{ $line_break }{ $program }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.talent.error.show.required = usage: { $syntax }{ $line_break }{ $program }: 오류: 다음 인수가 필요합니다: { $arguments }

journal.cli.talent.error.show.unknown = usage: { $syntax }{ $line_break }{ $program }: 오류: 인식할 수 없는 인수: { $arguments }

journal.cli.talent.error.show.value = usage: { $syntax }{ $line_break }{ $program }: 오류: 인수 { $flag }: 인수 1개가 필요합니다

journal.cli.talent.facet.malformed = { $path } 파일의 데이터가 잘못되었습니다

journal.cli.talent.facet.malformed.line = { $path } 파일의 { $line }번째 줄 데이터가 잘못되었습니다

journal.cli.talent.facet.object = 패싯 선언이 객체가 아닙니다: { $path }

journal.cli.talent.floor.invalid.budget = { $budget } 값이 없거나 잘못되었습니다

journal.cli.talent.floor.mismatch = { $entries ->
    *[other] { $sources ->
        *[other] 항목 개수 불일치: 항목 { $entries }개를 구문 분석했지만 항목 소스는 { $sources }개입니다
    }
}

journal.cli.talent.help.list = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $syntax_continuation_5 }{ $line_break }                        예약 유형으로 필터링{ $line_break }{ $syntax_continuation_7 }{ $line_break }                        출처로 필터링{ $line_break }{ $indent_2 }{ $disabled_option }{ $gap_12 }비활성화된 프롬프트 포함{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl } 형식으로 출력

journal.cli.talent.help.log = usage: { $syntax }{ $line_break }{ $line_break }위치 인수:{ $line_break }  { $id }에이전트 ID{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_2 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $json_option }{ $gap_6 }원시 { $jsonl } 출력{ $line_break }{ $indent_2 }{ $full_option }{ $gap_6 }이벤트 세부 정보 펼치기

journal.cli.talent.help.logs = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }{ $line_break }위치 인수:{ $line_break }  { $agent }특정 에이전트로 필터링{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $syntax_continuation_9 }{ $line_break }                        표시할 실행 개수 (기본값: 20){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }이 날짜의 실행만 표시{ $line_break }{ $indent_2 }{ $daily_option }{ $gap_15 }일일 예약 실행만 표시{ $line_break }{ $indent_2 }{ $errors_option }{ $gap_14 }오류가 발생한 실행만 표시{ $line_break }{ $indent_2 }{ $summary_option }{ $gap_13 }그룹별 요약 표시

journal.cli.talent.help.passages = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }                           name{ $line_break }{ $line_break }활동 처리 모듈이 읽는 소스에서 대목을 원문 그대로 복사합니다.{ $line_break }짧은 소스 단위는 모델 호출 없이 전체를 유지하고, 긴 단위는{ $line_break }복사할 내용을 고르기 위해 완료 호출 1회를 사용합니다. 대목은 저널에{ $line_break }쓰이지 않으며, 완료 호출 사용량은 다른 호출과 똑같이 로그에 남습니다.{ $line_break }{ $line_break }위치 인수:{ $line_break }  { $name }활동 처리 모듈 이름 (예: work 또는 conversation){ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $json } 형식으로 대목 문서 출력{ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }활동 날짜{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }활동 패싯{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }활동 ID

journal.cli.talent.help.root = usage: { $syntax }{ $line_break }{ $line_break }처리 모듈 프롬프트 구성을 검사합니다{ $line_break }{ $line_break }위치 인수:{ $line_break }{ $syntax_continuation_5 }{ $line_break }    { $list }예약별로 그룹화된 프롬프트 목록 표시{ $line_break }    { $show }특정 프롬프트의 세부 정보 표시{ $line_break }    { $passages }활동 소스에서 소스 대목 복사{ $line_break }    { $logs }최근 처리 모듈 실행 로그 표시{ $line_break }    { $log }에이전트 실행 이벤트 표시{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $verbose_option }{ $gap_9 }자세한 출력 활성화{ $line_break }{ $indent_2 }{ $debug_option }{ $gap_11 }디버그 로깅 활성화

journal.cli.talent.help.show = usage: { $syntax }{ $line_break }{ $syntax_continuation_1 }{ $line_break }{ $syntax_continuation_2 }{ $line_break }                           name{ $line_break }{ $line_break }위치 인수:{ $line_break }  { $name }프롬프트 이름{ $line_break }{ $line_break }옵션:{ $line_break }{ $indent_2 }{ $help_option }{ $gap_12 }이 도움말 메시지를 표시하고 종료{ $line_break }{ $indent_2 }{ $json_option }{ $gap_16 }{ $jsonl } 형식으로 출력{ $line_break }{ $indent_2 }{ $prompt_option }{ $gap_14 }전체 프롬프트 맥락 표시 (시험 실행 모드){ $line_break }{ $indent_2 }{ $day_option }{ $gap_8 }프롬프트 맥락 날짜{ $line_break }{ $indent_2 }{ $segment_option }{ $gap_2 }구간 예약 프롬프트의 구간{ $line_break }{ $indent_2 }{ $facet_option }{ $gap_10 }다중 패싯 프롬프트의 패싯{ $line_break }{ $indent_2 }{ $activity_option }{ $gap_9 }활동 예약 프롬프트의 활동 ID{ $line_break }{ $indent_2 }{ $query_option }{ $gap_10 }도구 에이전트용 샘플 쿼리{ $line_break }{ $indent_2 }{ $full_option }{ $gap_16 }자르지 않고 전체 내용 표시

journal.cli.talent.hook.briefing.date.overflow = 브리핑 날짜가 범위를 초과했습니다

journal.cli.talent.hook.briefing.failed = 아침 브리핑 사전 훅 실패: { $error }

journal.cli.talent.hook.budget = 준비된 요청이 함께 제공되는 모델의 입력 한도에 맞지 않습니다

journal.cli.talent.hook.daily.lookback = 일일 예약 이전 조회 범위가 { $range } 밖입니다

journal.cli.talent.hook.day.invalid = 잘못되었거나 구문 분석할 수 없는 날짜: '{ $day }'

journal.cli.talent.hook.day.missing = 날짜가 없습니다

journal.cli.talent.hook.document.stream = 문서 가져오기 구간이 아닙니다

journal.cli.talent.hook.entity.minimum = 개체 패킷({ $entity }) 크기가 최소 { $count }자입니다. 한도는 { $maximum }자입니다

journal.cli.talent.hook.entity.name = 개체 이름이 없습니다

journal.cli.talent.hook.entity.size = 개체 패킷({ $entity }) 크기가 { $count }자입니다. 한도는 { $maximum }자입니다

journal.cli.talent.hook.facet.missing = 패싯이 없습니다

journal.cli.talent.hook.facet.read = 패싯 { $facet } 항목을 읽지 못했습니다: { $error }

journal.cli.talent.hook.facets.list = 패싯 목록을 표시하지 못했습니다: { $error }

journal.cli.talent.hook.facts.size = 개체 사실 맥락 크기가 { $count }자입니다. 한도는 { $maximum }자입니다

journal.cli.talent.hook.failure = { $phase } 훅 '{ $stage }' (처리 모듈 '{ $talent }'): { $detail }

journal.cli.talent.hook.identities.read = 개체 식별 정보를 읽지 못했습니다: { $error }

journal.cli.talent.hook.identity.object = 개체 식별 정보가 객체가 아닙니다: { $path }

journal.cli.talent.hook.lookup.control = 잘못된 경로 구성 요소 '{ $candidate }': 이름에 제어 문자가 포함되어 있습니다

journal.cli.talent.hook.lookup.dotcomponent = 잘못된 경로 구성 요소 '{ $candidate }': { $dot } 및 { $parent } 이름은 사용할 수 없습니다

journal.cli.talent.hook.lookup.empty = 잘못된 경로 구성 요소 '{ $candidate }': 이름이 비어 있습니다

journal.cli.talent.hook.lookup.kind = { $path } 경로가 디렉터리가 아닙니다 ({ $kind })

journal.cli.talent.hook.lookup.layout = 직접 레이아웃에는 "{ $default_stream }" 스트림이 필요합니다 (입력값: { $stream })

journal.cli.talent.hook.lookup.rootorprefix = 잘못된 경로 구성 요소 '{ $candidate }': 이름은 단일 상대 구성 요소여야 합니다

journal.cli.talent.hook.lookup.separator = 잘못된 경로 구성 요소 '{ $candidate }': 이름에 경로 구분자가 포함되어 있습니다

journal.cli.talent.hook.possible.no.prompt = 처리 모듈에 프롬프트가 없습니다

journal.cli.talent.hook.resolution.absent = 해결된 모호성 { $ambiguity } 항목이 이 해결 호출에 없는 개체 { $entity } 항목을 가리킵니다

journal.cli.talent.hook.resolution.hidden = 해결된 모호성 { $ambiguity } 항목이 숨겨진 개체 { $entity } 항목을 가리킵니다

journal.cli.talent.hook.review.changed = 준비 중 검토 입력이 변경되었습니다

journal.cli.talent.hook.stream.layout = 직접 레이아웃에는 "{ $default_stream }" 스트림이 필요합니다 (입력값: "{ $stream }")

journal.cli.talent.hook.suggest.size = 개체 제안 맥락 크기가 { $count }자입니다. 한도는 { $maximum }자입니다

journal.cli.talent.hook.suggestions.array = 제안 JSON에 { $entities } 배열이 없습니다

journal.cli.talent.hook.suggestions.json = { $path } 파일의 제안 JSON이 잘못되었습니다: { $error }

journal.cli.talent.hook.suggestions.missing = 제안 결과물이 없습니다: { $path }

journal.cli.talent.hook.sunday = 요청 날짜({ $day })가 일요일이 아닙니다

journal.cli.talent.hook.transcript.bytes = 전사문 바이트가 올바른 UTF-8 형식이 아닙니다

journal.cli.talent.hook.transcript.read = 전사문 { $file } 파일을 읽지 못했습니다: { $error }

journal.cli.talent.hook.transcript.utf8 = 전사문 { $file } 파일이 올바른 UTF-8 형식이 아닙니다: { $error }

journal.cli.talent.hook.week.incomplete = { $end }에 끝나는 주가 오늘 { $today } 이전까지 완료되지 않았습니다

journal.cli.talent.last.age = { $age } 전

journal.cli.talent.last.age.duration = { $age } 전 ({ $duration })

journal.cli.talent.list.empty = 필터와 일치하는 프롬프트가 없습니다.

journal.cli.talent.list.group.activity = 활동:

journal.cli.talent.list.group.cadence = 주기:

journal.cli.talent.list.group.daily = 일일:

journal.cli.talent.list.group.segment = 구간:

journal.cli.talent.list.group.unscheduled = 예약 없음:

journal.cli.talent.list.group.weekly = 주간:

journal.cli.talent.list.header.last = 최근 실행

journal.cli.talent.list.header.name = 이름

journal.cli.talent.list.header.tags = 태그

journal.cli.talent.list.header.title = 제목

journal.cli.talent.list.tag.disabled = 비활성화됨

journal.cli.talent.list.tag.fail = 실패

journal.cli.talent.list.visible = { $count ->
    *[other] 프롬프트 { $count }개 (비활성화 숨김 { $hidden }개, { $disabled_flag } 사용)
    }

journal.cli.talent.log.event.thinking = 생각

journal.cli.talent.log.event.tool = 도구

journal.cli.talent.log.event.updated = 업데이트됨

journal.cli.talent.log.missing = 처리 모듈 실행을 찾지 못했습니다: { $run }

journal.cli.talent.log.tokens = { $result } [입력 { $input }/출력 { $output }]

journal.cli.talent.logs.day.invalid = 잘못된 { $day_flag } 형식: { $day }. 예상 형식: { $day_format }.

journal.cli.talent.logs.total = 합계

journal.cli.talent.outcome.facet.write = FacetEntityWriteError: { $error }

journal.cli.talent.outcome.object = 결과가 JSON 객체가 아닙니다

journal.cli.talent.outcome.observation.write = ObservationWriteError: { $error }

journal.cli.talent.outcome.observer.entities = entities 값이 목록이 아닙니다

journal.cli.talent.outcome.observer.parse = 결과를 JSON으로 구문 분석하지 못했습니다

journal.cli.talent.outcome.review.arrays = 결과에 예상한 배열이 없습니다

journal.cli.talent.outcome.review.candidate = EntityReviewCandidateError: { $error }

journal.cli.talent.outcome.review.parse = 잘못된 JSON

journal.cli.talent.passages.generate = 소스 대목이 generate에 연결하지 못했습니다: { $error }

journal.cli.talent.passages.generate.missing = 소스 대목이 generate에 연결하지 못했습니다: 같은 수준의 실행 파일 { $path } 없음

journal.cli.talent.passages.generate.parent = 소스 대목이 generate에 연결하지 못했습니다: 현재 실행 파일에 상위 디렉터리가 없습니다

journal.cli.talent.passages.incomplete = 일부 소스 단위에 대목이 없습니다. 각 단위의 결과를 확인하세요

journal.cli.talent.passages.unavailable = 소스 대목을 사용할 수 없습니다: { $detail }

journal.cli.talent.passages.unit.failed = # 단위 { $index } · { $kind } · 대목 없음: { $reason }

journal.cli.talent.passages.unit.failed.time = # 단위 { $index } · { $kind } · { $time } · 대목 없음: { $reason }

journal.cli.talent.passages.unit.not.attempted = # 단위 { $index } · { $kind } · 시도하지 않음

journal.cli.talent.passages.unit.not.attempted.time = # 단위 { $index } · { $kind } · { $time } · 시도하지 않음

journal.cli.talent.passages.unit.passages = { $count ->
    *[other] # 단위 { $index } · { $kind } · 대목 { $count }개
    }

journal.cli.talent.passages.unit.passages.time = { $count ->
    *[other] # 단위 { $index } · { $kind } · { $time } · 대목 { $count }개
    }

journal.cli.talent.passages.verbatim = 소스 원문 그대로:

journal.cli.talent.path.absolute = 저널 경로는 상대 경로여야 합니다

journal.cli.talent.path.backslash = 저널 경로에는 슬래시(/)를 사용해야 합니다

journal.cli.talent.path.component = 저널 경로에 잘못된 구성 요소가 포함되어 있습니다

journal.cli.talent.path.day = 날짜는 { $day_format } 형식이어야 합니다

journal.cli.talent.path.empty = 저널 경로는 비워 둘 수 없습니다

journal.cli.talent.path.escape = { $relative } 경로가 저널 루트를 벗어났습니다 (확인된 경로: { $path })

journal.cli.talent.path.unreadable = 저널 경로를 읽을 수 없습니다

journal.cli.talent.prepare.configuration.name.declares.an.invalid.mobile.local.timeout = 구성 '{ $name }'에 잘못된 { $timeout } 값이 선언되어 있습니다

journal.cli.talent.prepare.invalid.config.must.have.type.day.or.prompt = 잘못된 구성: { $type }, { $day } 또는 { $prompt } 필드가 있어야 합니다

journal.cli.talent.prepare.invalid.config.segment.or.span.requires.day = 잘못된 구성: { $segment } 또는 { $span } 필드에는 { $day } 필드가 필요합니다

journal.cli.talent.prepare.invalid.talent.type.kind = 잘못된 처리 모듈 유형 '{ $kind }'

journal.cli.talent.prepare.memory.incomplete = 비공개 기억 맥락이 불완전합니다

journal.cli.talent.prepare.request.field.field.is.retired = 요청 필드 '{ $field }' 항목은 지원이 끝났습니다

journal.cli.talent.prepare.request.overrides.field.for.talent.name.are.not.allowed = 처리 모듈 '{ $name }'의 '{ $field }' 요청 재정의는 허용되지 않습니다 ({ $declared } != { $requested })

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed = '{ $field }' 요청 재정의는 허용되지 않습니다. 생각 제공업체와 모델은 생각 화면에서만 설정합니다

journal.cli.talent.prepare.request.overrides.for.field.are.not.allowed.budget = '{ $field }' 요청 재정의는 허용되지 않습니다. 처리 모듈 한도는 각 모듈 고유 설정입니다

journal.cli.talent.prepare.segment.missing = { $count ->
    *[other] 구간 디렉터리를 찾지 못했습니다: { $segments }
    }

journal.cli.talent.prepare.talent.name.declares.field.in.frontmatter = 처리 모듈 '{ $name }'의 프런트매터에 '{ $field }' 필드가 선언되어 있습니다. 생각 제공업체와 모델은 생각 화면에서만 설정합니다

journal.cli.talent.prepare.talent.name.declares.outbound.approval.in.frontmatter = 처리 모듈 '{ $name }'의 프런트매터에 { $outbound_approval } 필드가 선언되어 있습니다. 이 필드는 실행 구성 전용이며 처리 모듈 정의에서 가져올 수 없습니다

journal.cli.talent.prepare.talent.name.not.found = 처리 모듈 '{ $name }' 항목을 찾지 못했습니다

journal.cli.talent.prepare.talent.request.missing.name = 처리 모듈 요청에 이름이 없습니다

journal.cli.talent.preview.all.lines = ({ $full_flag } 옵션으로 전체 { $count }줄 보기)

journal.cli.talent.preview.banner = 이 처리 모듈이 보낼 내용의 미리보기입니다. 실제 실행과 같은 방식으로 구성되며 모델은 호출하지 않습니다.

journal.cli.talent.preview.effective = 적용 프롬프트: { $talent }

journal.cli.talent.preview.empty = (비어 있음)

journal.cli.talent.preview.instruction = 지침

journal.cli.talent.preview.no.day = 날짜가 지정되지 않아 이 미리보기에는 해당 날짜의 구간이 포함되지 않습니다. 포함하려면 { $day_flag } { $day_format } 옵션을 전달하세요.

journal.cli.talent.preview.omitted = { $count ->
    *[other] ... ({ $count }줄 생략됨)
    }

journal.cli.talent.preview.omitted.legacy = ... ({ $count }줄 생략됨)

journal.cli.talent.preview.prestep = 프롬프트 미리보기가 이 처리 모듈을 구성할 수 없습니다: 필요한 준비 단계를 사용할 수 없습니다.

journal.cli.talent.preview.recovery.choose.a.completed.owner.activity.not.an.anticipated.or.cogi = 예상 항목이나 cogitate 항목이 아닌 완료된 소유자 활동을 선택하세요.

journal.cli.talent.preview.recovery.choose.a.talent.configured.for.this.activity.kind = 이 활동 종류에 맞게 구성된 처리 모듈을 선택하세요.

journal.cli.talent.preview.recovery.choose.a.talent.that.loads.its.activity.s.sources = 활동의 소스를 불러오는 처리 모듈을 선택하세요.

journal.cli.talent.preview.recovery.choose.a.talent.that.reads.its.activity.source.without.a.pre = 준비 단계 없이 활동 소스를 읽는 처리 모듈을 선택하세요.

journal.cli.talent.preview.recovery.choose.a.talent.whose.required.pre.step.is.available.in.the = 네이티브 런타임에서 필요한 준비 단계를 사용할 수 있는 처리 모듈을 선택하세요.

journal.cli.talent.preview.recovery.choose.a.talent.whose.schedule.is.activity = 처리 모듈을 선택하세요. 필요한 예약 유형: { $schedule }

journal.cli.talent.preview.recovery.choose.an.activity.id.stored.in.the.requested.day.and.facet = 요청한 날짜와 패싯에 저장된 활동 ID를 선택하세요.

journal.cli.talent.preview.recovery.choose.an.activity.with.at.least.one.recorded.segment = 구간이 1개 이상 있는 활동을 선택하세요.

journal.cli.talent.preview.recovery.choose.either.activity.or.segment.not.both = { $activity_flag } 또는 { $segment_flag } 중 하나만 선택하세요.

journal.cli.talent.preview.recovery.correct.the.activity.preview.input.then.retry.detail = 활동 미리보기 입력을 수정한 다음 다시 시도하세요: { $detail }

journal.cli.talent.preview.recovery.correct.the.talent.configuration.detail = 처리 모듈 구성을 수정하세요: { $detail }

journal.cli.talent.preview.recovery.make.the.selected.activity.and.talent.eligible.then.retry = 선택한 활동과 처리 모듈을 사용 가능한 상태로 만든 다음 다시 시도하세요.

journal.cli.talent.preview.recovery.make.the.selected.talent.eligible.then.retry = 선택한 처리 모듈을 사용 가능한 상태로 만든 다음 다시 시도하세요.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.facet.name.and.activity.id = { $day_flag } { $yyyymmdd }, { $facet_flag } { $name } 및 { $activity_flag } ID를 전달하세요.

journal.cli.talent.preview.recovery.pass.day.yyyymmdd.with.activity = { $day_flag } { $yyyymmdd } 및 { $activity_flag } 옵션을 전달하세요.

journal.cli.talent.preview.recovery.pass.facet.name.with.activity = { $facet_flag } { $name } 및 { $activity_flag } 옵션을 전달하세요.

journal.cli.talent.preview.recovery.remove.duplicate.records.with.this.id.in.the.requested.day.a = 요청한 날짜와 패싯에서 이 ID를 가진 중복 항목을 제거하세요.

journal.cli.talent.preview.recovery.repair.the.activity.span.so.every.segment.is.a.non.empty.str = 모든 구간이 비어 있지 않은 문자열이 되도록 활동 기간을 복구하세요.

journal.cli.talent.preview.recovery.restore.a.readable.activity.record.file.then.retry.detail = 읽을 수 있는 활동 항목 파일을 복원한 다음 다시 시도하세요: { $detail }

journal.cli.talent.preview.recovery.restore.a.readable.segment.directory.then.retry.detail = 읽을 수 있는 구간 디렉터리를 복원한 다음 다시 시도하세요: { $detail }

journal.cli.talent.preview.recovery.restore.readable.segment.directories.then.retry.detail = 읽을 수 있는 구간 디렉터리를 복원한 다음 다시 시도하세요: { $detail }

journal.cli.talent.preview.recovery.restore.the.selected.activity.segment.then.retry = 선택한 활동 구간을 복원한 다음 다시 시도하세요.

journal.cli.talent.preview.skipped = 이 처리 모듈은 실행되지 않습니다: { $reason }

journal.cli.talent.show.body = 본문:

journal.cli.talent.show.body.lines = { $count ->
    *[other] { $count }줄
    }

journal.cli.talent.show.hook = 프롬프트 '{ $talent }' 항목은 훅 프롬프트이므로 직접 실행할 수 없습니다.

journal.cli.talent.show.missing = 프롬프트 '{ $talent }' 항목을 찾지 못했습니다

journal.cli.talent.show.missing.path = 프롬프트 '{ $talent }' 항목을 찾지 못했습니다{ $line_break }  확인한 위치: { $path }

journal.cli.talent.show.variables = 변수:

journal.cli.talent.startup.executable = 처리 모듈 실행 실패: 현재 실행 파일을 검사하지 못했습니다: { $error }

journal.cli.talent.startup.package = 처리 모듈 실행 실패: 설치된 { $package } 패키지를 찾지 못했습니다

journal.cli.talent.work.duration = 잘못된 Work 소스 기간: { $error }

journal.cli.talent.work.duration.range = Work 소스 기간이 범위를 벗어났습니다

journal.cli.talent.work.interval = 잘못된 Work 소스 시간 범위: { $error }

journal.cli.talent.work.interval.range = Work 소스 시간 범위가 허용 범위를 벗어났습니다

journal.cli.talent.work.key = 잘못된 Work 소스 구간: { $segment }

journal.cli.talent.work.read = Work 구간 결과를 읽지 못했습니다: { $error }

journal.cli.talent.work.unavailable = Work 소스 구간을 사용할 수 없습니다: { $day }/{ $segment }

journal.cli.host.experiences.list.facet.failed = { $facet } 패싯의 경험 목록을 표시하지 못했습니다: { $error }

journal.cli.host.experiences.list.facets.failed = 패싯 목록을 표시하지 못했습니다: { $error }

journal.cli.host.experiences.list.failed = 경험 목록을 표시하지 못했습니다: { $error }

journal.cli.host.install.models.parakeet.not.used = 이 저널은 이 컴퓨터에서 Parakeet 엔진을 사용하지 않으므로 다운로드하지 않았습니다. 그래도 다운로드하려면 { $force } 옵션을 추가하세요.

journal.cli.talent.hook.week.arguments = think --weekly 명령을 --day 날짜 하나와 함께 사용하세요.

journal.cli.talent.hook.week.changed = 한 주의 첫날이 바뀌었습니다. 주간 작업을 다시 실행하기 전에 설정에서 국가를 확인하세요.

journal.cli.talent.hook.week.repair = 이 주간 수정은 더 이상 대기 중이 아닙니다. 다른 수정을 요청하기 전에 저장된 페이지를 확인하세요.

journal.cli.talent.hook.week.start = { $day } 날짜는 한 주의 중간에 있습니다. { $start } 날짜를 첫날로 사용하거나 설정에서 국가를 확인하세요.

journal.cli.talent.hook.week.unreadable = 내 저널이 저장된 주({ $day })를 확인하지 못했습니다. 다시 시도하기 전에 reflections/weekly 안의 파일을 확인하세요.

journal.cli.talent.hook.week.wait = 내 저널이 { $day }에 시작하는 주를 업데이트하지 못했습니다. 다시 시도하기 전에 저장된 페이지와 대기 중인 수정을 확인하세요.
