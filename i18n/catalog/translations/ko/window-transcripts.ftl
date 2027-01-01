journal.setup.folder.change = 폴더 변경

journal.setup.folder.continue = 계속

journal.setup.folder.help = 내 저널이 있는 컴퓨터에서 저널을 보관하는 위치입니다.

journal.setup.folder.title = 저널 폴더

journal.setup.help.text = 막히는 부분이나 궁금한 점이 있습니까?

journal.setup.identity.ca.invalid = 잘못된 로컬 CA: { $detail }

journal.setup.identity.ca.randomness.unavailable = 시스템 난수 생성기(CSPRNG)를 사용할 수 없음

journal.setup.identity.foreign = 이 설치를 검증하지 못했습니다.{ $paragraph }세부 정보: { $error }{ $paragraph }이 컴퓨터의 명령줄 도구나 백그라운드 지원이 다른 { $platform } 설치에서 설정된 것이어서 아무것도 변경하지 않았습니다.

journal.setup.identity.invalid = 잘못된 로컬 연결 상태: { $detail }

journal.setup.identity.io.error = { $path }: { $error }

journal.setup.identity.locations = 이 설치를 검증하지 못했습니다.{ $paragraph }세부 정보: { $error }{ $paragraph }초기 설정 복구 위치를 사용할 수 없습니다: { $location_error }

journal.setup.identity.lock.timeout = { $seconds }초 안에 { $path } 잠금을 얻지 못했습니다

journal.setup.identity.mark.asset.invalid = 잘못된 표식 자료: { $detail }

journal.setup.identity.mark.jid.invalid = 잘못된 저널 ID: { $detail }

journal.setup.identity.no.candidate = 준비된 연결 신원 후보가 없습니다

journal.setup.identity.program.folder = 앱을 다시 설치하거나 제거하면 이 프로그램 폴더가 제거됩니다. 이 폴더 바깥의 저널 위치를 선택하세요. 내 저널이 이미 그 안에 있다면 저널 앱을 종료하세요. 초기 설정을 완료했다면 `solstone journal service stop` 명령을 실행한 뒤 `solstone journal service uninstall` 명령을 실행하고 성공할 때까지 기다리세요. 다시 설치하거나 제거하기 전에 저널 폴더 전체를 프로그램 폴더 바깥으로 옮긴 다음, `solstone journal setup --accept-existing-journal --journal "D:\journal"` 명령에서 D:\journal 부분을 새 위치로 바꾸어 새 위치를 선택하세요.

journal.setup.identity.recover = 이 설치를 검증하지 못했습니다.{ $paragraph }세부 정보: { $error }{ $paragraph }복구하려면 서비스를 중지하고, 이 설치의 초기 설정 파일을 제거한 다음 `{ $setup }` 명령을 다시 실행하세요:{ $stop_service }{ $steps }{ $paragraph }내 저널 자체는 그대로입니다. 이들 중 어느 것에도 기억이 들어 있지 않습니다.

journal.setup.identity.spki.invalid = 잘못된 저널 SPKI: { $detail }

journal.setup.identity.state.ca.bundle.is.not.a.directory = 잘못된 로컬 연결 상태: CA 번들이 디렉터리가 아닙니다

journal.setup.identity.state.candidate.ca.is.not.a.directory = 잘못된 로컬 연결 상태: 후보 CA가 디렉터리가 아닙니다

journal.setup.identity.state.candidate.cert.pem = 잘못된 로컬 연결 상태: { $candidate_cert }: { $error }

journal.setup.identity.state.candidate.directory = 잘못된 로컬 연결 상태: 후보 디렉터리: { $error }

journal.setup.identity.state.candidate.private.pem = 잘못된 로컬 연결 상태: { $candidate_key }: { $error }

journal.setup.identity.state.cert.pem = 잘못된 로컬 연결 상태: { $cert_file }: { $error }

journal.setup.identity.state.identity.directory = 잘못된 로컬 연결 상태: 신원 디렉터리: { $error }

journal.setup.identity.state.private.pem = 잘못된 로컬 연결 상태: { $key_file }: { $error }

journal.setup.identity.state.state.instance.id.does.not.match.the.ca.public.key = 잘못된 로컬 연결 상태: 상태의 { $identity_key } 값이 CA 공개 키와 일치하지 않습니다

journal.setup.identity.state.state.json = 잘못된 로컬 연결 상태: { $state_file }: { $error }

journal.setup.identity.state.state.json.instance.id.is.missing = 잘못된 로컬 연결 상태: { $state_file } 파일에 { $identity_key } 값이 없습니다

journal.setup.identity.state.state.json.locked.at.is.missing = 잘못된 로컬 연결 상태: { $state_file } 파일에 { $locked_key } 값이 없습니다

journal.setup.identity.state.state.json.must.be.an.object = 잘못된 로컬 연결 상태: { $state_file } 파일은 객체여야 합니다

journal.setup.identity.uncertain = 이 설치를 검증하지 못했습니다.{ $paragraph }세부 정보: { $error }{ $paragraph }초기 설정에서 명령줄 도구나 백그라운드 지원이 어느 설치에 속하는지 알아내지 못했습니다. 그대로 두고, 지원 요청에 이 세부 정보를 포함하세요.

journal.setup.identity.windows = 이 설치를 검증하지 못했습니다.{ $paragraph }세부 정보: { $error }{ $paragraph }복구하려면 먼저 `{ $uninstall }` 명령을 실행하세요. 실패하면 여기서 멈추고 지원 요청에 이 세부 정보를 포함하세요. 성공하면 { $shell }에서 다음 명령을 실행한 다음 `{ $setup }` 명령을 다시 실행하세요:{ $commands }{ $paragraph }내 저널 자체는 그대로입니다. 이들 중 어느 것에도 기억이 들어 있지 않습니다.

journal.setup.thinking.change = 변경

journal.setup.thinking.check.unknown = 로컬 설정을 확인하지 못했습니다.

journal.setup.thinking.choose.later = 준비되면 생각 방식을 선택하세요. 그때까지 내 저널이 모든 것을 보관합니다.

journal.setup.thinking.default.line = 내 저널이 있는 컴퓨터에서 · { $size }

journal.setup.thinking.later = 나중에 결정

journal.setup.thinking.requirements = 요구 사항

journal.setup.thinking.size.unknown = 다운로드 크기를 확인할 수 없음

journal.window.dashboard.lock.delete = 지우기

journal.window.dashboard.lock.demo = 이 대시보드를 공개하려면 PIN이 없는 별도의 저널 사본을 준비하세요.

journal.window.dashboard.lock.enter = 확인

journal.window.dashboard.lock.forgot = PIN을 잊었습니까?

journal.window.dashboard.lock.heading = 내 저널의 대시보드가 잠겨 있습니다

journal.window.dashboard.lock.import.hint = 잠금을 해제하면 가져오기 화면이 열립니다.

journal.window.dashboard.lock.memories = 기억은 내 저널에 그대로 남아 있습니다.

journal.window.dashboard.lock.now = 잠금

journal.window.dashboard.lock.now.hint = 지금 대시보드 잠금

journal.window.dashboard.lock.other = 응답한 저널이 내 저널이 아닐 수 있습니다. 열어 둔 내용은 숨겨져 있을 뿐 사라지지 않았습니다. 다시 시도하세요. 이 화면이 계속 보이면, 오늘로 이동해 응답한 저널에서 새로 시작하세요.

journal.window.dashboard.lock.prompt = 내 저널의 PIN을 입력하세요

journal.window.dashboard.lock.prompt.switched = 이 저널의 PIN을 입력하세요

journal.window.dashboard.lock.recover = 내 저널이 있는 기기의 저널 앱에서 '대시보드 PIN 삭제'를 선택하세요. 저널이 컴퓨터에 있다면 그 컴퓨터에서 이 명령을 실행해도 됩니다.

journal.window.dashboard.lock.retry = 다시 시도

journal.window.dashboard.lock.retry.detail = 내 저널과의 연결을 확인하고 다시 시도하세요.

journal.window.dashboard.lock.switched = 이전에 여기에 있던 저널이 아닙니다. 이 저널을 열려는 경우에만 PIN을 입력하세요.

journal.window.dashboard.lock.switched.check = PIN을 입력하기 전에 어떤 저널인지 확인하세요.

journal.window.dashboard.lock.unavailable = 내 저널에 연결할 수 없습니다

journal.window.dashboard.lock.unsure = 이 저널이 내 저널인지 확인할 수 없습니다

journal.window.dashboard.lock.wait = 잘못된 입력이 너무 많습니다. 잠시 기다린 후 다시 시도하세요.

journal.window.dashboard.lock.wrong = 잘못된 PIN입니다. 다시 시도하세요.

journal.window.devices.inspect.aria = { $device } 살펴보기

journal.window.devices.security.update.needed = 보안 업데이트 필요

journal.window.devices.security.version.running = 실행 중: { $installed } · { $fixed_in } 이상으로 업데이트

journal.window.devices.security.version.target = { $fixed_in } 이상으로 업데이트

journal.window.map.accessible.name.edit.this.place = 이 장소 편집

journal.window.map.accessible.name.location.accuracy = 위치 정확도

journal.window.map.accessible.name.map = 지도

journal.window.map.accessible.name.map.of.the.records.listed.here = 여기 나열된 항목과 도시, 마을, 경계를 표시한 지도

journal.window.map.accessible.name.more.of.your.location = 내 위치 더 보기

journal.window.map.accessible.name.other.weeks.and.this.month = 다른 주와 그달

journal.window.map.accessible.name.the.day.in.order = 하루, 시간순

journal.window.map.accessible.name.the.stops.across.the.day.shown = 하루 동안 들른 곳, 아래 목록에 표시됨

journal.window.map.accessible.name.visits.and.stays.across.the.day = 하루 동안의 방문과 머문 곳

journal.window.map.accessible.name.zoom = 확대/축소

journal.window.map.accessible.name.zoom.in = 확대

journal.window.map.accessible.name.zoom.out = 축소

journal.window.map.accuracy.download.button = { $size } 다운로드

journal.window.map.accuracy.download.explanation = { $slot3 }에서{ $slot1 }다운로드하며, 크기는{ $slot2 }{ $size }입니다. 누구에게나 같은 파일이므로, 다운로드해도 내가 다녀온 곳은 전혀 드러나지 않습니다. 이름은 내 컴퓨터에서 조회합니다.

journal.window.map.accuracy.download.progress = 위치 정확도 다운로드 중:{ $slot1 }{ $total }{ $slot2 }중{ $slot3 }{ $received }. 다운로드하는 동안에도 내 저널을 계속 사용할 수 있습니다.

journal.window.map.accuracy.explanation.names = 휴대전화가 보고한 방문에는 휴대전화의 오차 범위 안에 있는 장소의 이름이 붙습니다: "{ $slot1 } 근처".

journal.window.map.accuracy.explanation.outlines = 휴대전화가 보고한 방문에는 방문한 건물, 공원 또는 캠퍼스와 휴대전화의 오차 범위 안에 있는 장소의 이름이 붙습니다: "장소: { $slot1 }", "{ $slot2 } 근처".

journal.window.map.accuracy.offered.names = 위치 정확도를 사용하면 휴대전화가 보고한 방문에 휴대전화의 오차 범위 안에 있는 장소의 이름이 붙습니다: "{ $slot1 } 근처".

journal.window.map.accuracy.offered.outlines = 위치 정확도를 사용하면 휴대전화가 보고한 방문에 방문한 건물, 공원 또는 캠퍼스와 휴대전화의 오차 범위 안에 있는 장소의 이름이 붙습니다: "장소: { $slot1 }", "{ $slot2 } 근처".

journal.window.map.accuracy.remove.effect = { $storage }의 공간이 확보됩니다. 이름은 다시 가까운 도시나 마을로 표시됩니다.

journal.window.map.accuracy.status.verification.unavailable = 설치된 정확도 팩을 검증하지 못했습니다

journal.window.map.accuracy.storage.insufficient = 남은 공간이 부족합니다. 위치 정확도에는 { $required_storage }의 남은 공간과 약간의 여유가 필요합니다.

journal.window.map.accuracy.update.available = 위치 정확도가 켜져 있습니다. updates.solstone.app에 새 다운로드 파일이 준비되어 있습니다: { $size }.

journal.window.map.area.label.at.place = 장소:{ $slot1 }{ $name }

journal.window.map.area.label.inside = { $place }{ $slot1 }안

journal.window.map.area.label.inside.qualified = { $place }{ $slot2 }{ $qualifier }{ $slot1 }안

journal.window.map.area.label.near = { $place }{ $slot2 }{ $qualifier }{ $slot1 }근처

journal.window.map.area.label.near.place = { $name }{ $slot1 }근처

journal.window.map.area.label.qualified = { $region }{ $slot1 }{ $country }

journal.window.map.area.no.town = 근처에 이름 있는 도시나 마을이 없는 곳

journal.window.map.attribution.base = 도시와 마을: { $geonames_start }GeoNames{ $geonames_end }({ $licence_start }CC BY 4.0{ $licence_end }) · 경계: Natural Earth

journal.window.map.attribution.outlines = 도시와 마을: { $geonames_start }GeoNames{ $geonames_end }({ $licence_start }CC BY 4.0{ $licence_end }) · 경계: Natural Earth · 장소와 윤곽: { $overture_start }Overture Maps{ $overture_end }

journal.window.map.attribution.places = 도시와 마을: { $geonames_start }GeoNames{ $geonames_end }({ $licence_start }CC BY 4.0{ $licence_end }) · 경계: Natural Earth · 장소: { $overture_start }Overture Maps{ $overture_end }

journal.window.map.button.label.clear = 선택 해제

journal.window.map.button.label.download.again = 다시 다운로드

journal.window.map.button.label.fit = 전체 보기

journal.window.map.button.label.remove.location.accuracy = 위치 정확도 제거

journal.window.map.button.label.save = 저장

journal.window.map.button.label.show.on.the.map = 지도에 표시

journal.window.map.button.label.update = 업데이트

journal.window.map.calendar.day.name =
    { $state ->
        [stops] { $date }, 들른 곳 있음
        [elsewhere] { $date }, 다른 곳에 들름: { $places }
        [no-stops] { $date }, 들른 곳 없음
        [no-location] { $date }, 보관된 위치 없음
        [unreadable] { $date }, 위치를 읽지 못함
        [kept] { $date }, 위치 보관됨
       *[unknown] { $date }, { $state_label }
    }

journal.window.map.calendar.day.name.selected =
    { $state ->
        [stops] { $date }, 들른 곳 있음, 선택한 구역에 들른 곳 있음
        [elsewhere] { $date }, 다른 곳에 들름: { $places }, 선택한 구역에 들른 곳 있음
        [no-stops] { $date }, 들른 곳 없음, 선택한 구역에 들른 곳 있음
        [no-location] { $date }, 보관된 위치 없음, 선택한 구역에 들른 곳 있음
        [unreadable] { $date }, 위치를 읽지 못함, 선택한 구역에 들른 곳 있음
        [kept] { $date }, 위치 보관됨, 선택한 구역에 들른 곳 있음
       *[unknown] { $date }, { $state_label }, 선택한 구역에 들른 곳 있음
    }

journal.window.map.calendar.group.accessible.name = { $month }의{ $slot1 }날짜입니다. 화살표 키로 날짜 사이를 이동하세요.

journal.window.map.calendar.location.kept = 위치 보관됨

journal.window.map.calendar.location.none = 보관된 위치 없음

journal.window.map.calendar.stops.elsewhere = 다른 곳에 들름

journal.window.map.calendar.stops.here = 여기에 들름

journal.window.map.calendar.stops.none = 들른 곳 없음

journal.window.map.count.area =
    { $quantity ->
       *[other] 구역 { $count }개
    }

journal.window.map.count.day =
    { $quantity ->
       *[other] { $count }일
    }

journal.window.map.count.night =
    { $quantity ->
       *[other] { $count }박
    }

journal.window.map.count.photo =
    { $quantity ->
       *[other] 사진 { $count }장
    }

journal.window.map.count.photo.over =
    { $quantity ->
       *[other] { $duration } 동안 사진 { $count }장
    }

journal.window.map.count.reading =
    { $quantity ->
       *[other] 위치 지점 { $count }개
    }

journal.window.map.count.spot = { $quantity ->
   *[other] 지점 { $count }곳
}

journal.window.map.count.visit =
    { $quantity ->
       *[other] 방문 { $count }회
    }

journal.window.map.date.long = { $month }{ $slot1 }{ $day }일{ $slot2 }{ $weekday }

journal.window.map.date.short = { $month }{ $slot1 }{ $day }일

journal.window.map.date.short.weekday = { $date }{ $slot1 }({ $weekday })

journal.window.map.date.short.weekday.comma = { $date }{ $slot1 }({ $weekday })

journal.window.map.date.short.year = { $year }년{ $slot1 }{ $month }{ $slot2 }{ $day }일

journal.window.map.date.time = { $day }{ $slot1 }{ $clock }

journal.window.map.date.time.range = { $first }{ $slot1 }~{ $slot2 }{ $last }

journal.window.map.day.location.none = 내 저널에 { $date }의 위치가 없습니다. 위치가 일시 중지되었거나 꺼져 있었을 수도 있고, 휴대전화가 내 저널에 연결하지 못했을 수도 있습니다. 어느 쪽인지 내 저널은 알 수 없습니다.

journal.window.map.device.android.phone = { $slot1 } 휴대전화

journal.window.map.device.android.tablet = { $slot1 } 태블릿

journal.window.map.device.detail.tier.balanced = solstone 앱의 상세 수준: { $level_start }장소 + 오간 곳{ $level_end }.

journal.window.map.device.detail.tier.full = solstone 앱의 상세 수준: { $level_start }전체 모습{ $level_end }.

journal.window.map.device.detail.tier.light = solstone 앱의 상세 수준: { $level_start }장소만{ $level_end }.

journal.window.map.device.from = 기기:{ $slot1 }{ $device }

journal.window.map.device.from.android.phone = 내 android 휴대전화에서

journal.window.map.device.from.android.phone.named = 내 android 휴대전화({ $device_name })에서

journal.window.map.device.from.android.tablet = 내 android 태블릿에서

journal.window.map.device.from.android.tablet.named = 내 android 태블릿({ $device_name })에서

journal.window.map.device.from.checkin =
    { $quantity ->
       *[other] 내 체크인에서
    }

journal.window.map.device.from.ipad = 내 ipad에서

journal.window.map.device.from.ipad.named = 내 ipad({ $device_name })에서

journal.window.map.device.from.iphone = 내 iphone에서

journal.window.map.device.from.iphone.named = 내 iphone({ $device_name })에서

journal.window.map.device.from.phone = 내 휴대전화에서

journal.window.map.device.from.phone.named = 내 휴대전화({ $device_name })에서

journal.window.map.device.from.photo =
    { $quantity ->
       *[other] 내 사진에서
    }

journal.window.map.device.from.tablet = 내 태블릿에서

journal.window.map.device.from.tablet.named = 내 태블릿({ $device_name })에서

journal.window.map.device.from.watch = 내 워치에서

journal.window.map.device.from.watch.named = 내 워치({ $device_name })에서

journal.window.map.device.interrupted.android.phone =
    { $quantity ->
       *[other] 이날 android 휴대전화에서 위치가 { $count }회 중단되었다고 알렸습니다.
    }

journal.window.map.device.interrupted.android.phone.twice = 이날 android 휴대전화에서 위치가 두 번 중단되었다고 알렸습니다.

journal.window.map.device.interrupted.android.tablet =
    { $quantity ->
       *[other] 이날 android 태블릿에서 위치가 { $count }회 중단되었다고 알렸습니다.
    }

journal.window.map.device.interrupted.android.tablet.twice = 이날 android 태블릿에서 위치가 두 번 중단되었다고 알렸습니다.

journal.window.map.device.interrupted.ipad =
    { $quantity ->
       *[other] 이날 ipad에서 위치가 { $count }회 중단되었다고 알렸습니다.
    }

journal.window.map.device.interrupted.ipad.twice = 이날 ipad에서 위치가 두 번 중단되었다고 알렸습니다.

journal.window.map.device.interrupted.iphone =
    { $quantity ->
       *[other] 이날 iphone에서 위치가 { $count }회 중단되었다고 알렸습니다.
    }

journal.window.map.device.interrupted.iphone.twice = 이날 iphone에서 위치가 두 번 중단되었다고 알렸습니다.

journal.window.map.device.interrupted.phone =
    { $quantity ->
       *[other] 이날 휴대전화에서 위치가 { $count }회 중단되었다고 알렸습니다.
    }

journal.window.map.device.interrupted.phone.twice = 이날 휴대전화에서 위치가 두 번 중단되었다고 알렸습니다.

journal.window.map.device.interrupted.tablet =
    { $quantity ->
       *[other] 이날 태블릿에서 위치가 { $count }회 중단되었다고 알렸습니다.
    }

journal.window.map.device.interrupted.tablet.twice = 이날 태블릿에서 위치가 두 번 중단되었다고 알렸습니다.

journal.window.map.device.interrupted.unknown =
    { $quantity ->
       *[other] 이날 { $device }에서 위치가 { $count }회 중단되었다고 알렸습니다.
    }

journal.window.map.device.interrupted.unknown.twice = 이날 { $device }에서 위치가 두 번 중단되었다고 알렸습니다.

journal.window.map.device.interrupted.watch =
    { $quantity ->
       *[other] 이날 워치에서 위치가 { $count }회 중단되었다고 알렸습니다.
    }

journal.window.map.device.interrupted.watch.twice = 이날 워치에서 위치가 두 번 중단되었다고 알렸습니다.

journal.window.map.device.phone = 휴대전화

journal.window.map.device.possessive = 내{ $slot1 }{ $device }

journal.window.map.device.possessive.named = 내{ $slot1 }{ $device }{ $slot2 }({ $name })

journal.window.map.device.precision.off = { $device }에서 solstone의 정확한 위치가 꺼져 있어, 이 기기의 위치 지점은 건물이 아니라 도시나 마을 이름으로 표시됩니다.

journal.window.map.device.precision.off.android.phone = android 휴대전화에서 solstone의 정확한 위치가 꺼져 있어, 이 기기의 위치 지점은 건물이 아니라 도시나 마을 이름으로 표시됩니다.

journal.window.map.device.precision.off.android.tablet = android 태블릿에서 solstone의 정확한 위치가 꺼져 있어, 이 기기의 위치 지점은 건물이 아니라 도시나 마을 이름으로 표시됩니다.

journal.window.map.device.precision.off.ipad = ipad에서 solstone의 정확한 위치가 꺼져 있어, 이 기기의 위치 지점은 건물이 아니라 도시나 마을 이름으로 표시됩니다.

journal.window.map.device.precision.off.iphone = iphone에서 solstone의 정확한 위치가 꺼져 있어, 이 기기의 위치 지점은 건물이 아니라 도시나 마을 이름으로 표시됩니다.

journal.window.map.device.precision.off.phone = 휴대전화에서 solstone의 정확한 위치가 꺼져 있어, 이 기기의 위치 지점은 건물이 아니라 도시나 마을 이름으로 표시됩니다.

journal.window.map.device.precision.off.tablet = 태블릿에서 solstone의 정확한 위치가 꺼져 있어, 이 기기의 위치 지점은 건물이 아니라 도시나 마을 이름으로 표시됩니다.

journal.window.map.device.precision.off.watch = 워치에서 solstone의 정확한 위치가 꺼져 있어, 이 기기의 위치 지점은 건물이 아니라 도시나 마을 이름으로 표시됩니다.

journal.window.map.device.stay.android.phone = 내 저널이 android 휴대전화의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.android.phone.named = 내 저널이 android 휴대전화({ $device_name })의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.android.tablet = 내 저널이 android 태블릿의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.android.tablet.named = 내 저널이 android 태블릿({ $device_name })의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.ipad = 내 저널이 ipad의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.ipad.named = 내 저널이 ipad({ $device_name })의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.iphone = 내 저널이 iphone의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.iphone.named = 내 저널이 iphone({ $device_name })의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.phone = 내 저널이 휴대전화의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.phone.named = 내 저널이 휴대전화({ $device_name })의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.tablet = 내 저널이 태블릿의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.tablet.named = 내 저널이 태블릿({ $device_name })의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.watch = 내 저널이 워치의 위치 지점으로 추정한 머문 곳

journal.window.map.device.stay.watch.named = 내 저널이 워치({ $device_name })의 위치 지점으로 추정한 머문 곳

journal.window.map.device.tablet = 태블릿

journal.window.map.device.visit.android.phone = 내 android 휴대전화에서 보고한 방문

journal.window.map.device.visit.android.phone.named = 내 android 휴대전화({ $device_name })에서 보고한 방문

journal.window.map.device.visit.android.tablet = 내 android 태블릿에서 보고한 방문

journal.window.map.device.visit.android.tablet.named = 내 android 태블릿({ $device_name })에서 보고한 방문

journal.window.map.device.visit.ipad = 내 ipad에서 보고한 방문

journal.window.map.device.visit.ipad.named = 내 ipad({ $device_name })에서 보고한 방문

journal.window.map.device.visit.iphone = 내 iphone에서 보고한 방문

journal.window.map.device.visit.iphone.named = 내 iphone({ $device_name })에서 보고한 방문

journal.window.map.device.visit.phone = 내 휴대전화에서 보고한 방문

journal.window.map.device.visit.phone.named = 내 휴대전화({ $device_name })에서 보고한 방문

journal.window.map.device.visit.tablet = 내 태블릿에서 보고한 방문

journal.window.map.device.visit.tablet.named = 내 태블릿({ $device_name })에서 보고한 방문

journal.window.map.device.visit.watch = 내 워치에서 보고한 방문

journal.window.map.device.visit.watch.named = 내 워치({ $device_name })에서 보고한 방문

journal.window.map.disclosure.label.how.nights.are.counted = 숙박 수를 세는 방법

journal.window.map.disclosure.label.how.places.are.worked.out = 장소를 추정하는 방법

journal.window.map.disclosure.label.how.the.month.is.drawn = 한 달을 표시하는 방법

journal.window.map.disclosure.label.how.this.is.drawn = 이 지도를 표시하는 방법

journal.window.map.disclosure.label.licences = 라이선스

journal.window.map.disclosure.label.why.these.words = 이렇게 표시한 이유

journal.window.map.entry.area.town.away.reason = 이 구역을 가장 잘 나타내는 도시나 마을은 { $distance } 떨어진 { $town }입니다.

journal.window.map.entry.checkin.within.inside.place = 체크인 위치의 오차 범위는 { $margin }이며, 그 범위 전체가 { $place } 안에 있습니다.

journal.window.map.entry.checkin.within.near.place = { $place }까지의 거리는 { $distance }이며, 체크인 위치의 오차 범위는 { $margin }입니다.

journal.window.map.entry.checkin.within.near.place.category = { $place }({ $category })까지의 거리는 { $distance }이며, 체크인 위치의 오차 범위는 { $margin }입니다.

journal.window.map.entry.checkin.margin.too.wide = 이 체크인의 장소는 도시나 구역 전체일 수 있어, 너무 넓어서 건물이나 가까운 장소의 이름을 붙일 수 없습니다.

journal.window.map.entry.checkin.within = 오차 범위를 포함한 체크인 위치가 { $area } 안에 있습니다.

journal.window.map.entry.lines.unreadable =
    { $quantity ->
       *[other] 내 저널이 읽지 못한 { $count }줄
    }

journal.window.map.entry.margin.within = 그 구역 전체가 { $area } 안에 있습니다.

journal.window.map.entry.open.arrival = { $departure }까지, 도착 시각 알 수 없음

journal.window.map.entry.open.departure = { $arrival }부터, 보고된 출발 없음

journal.window.map.entry.photo.within.inside.place = 사진 위치의 오차 범위는 { $margin }이며, 그 범위 전체가 { $place } 안에 있습니다.

journal.window.map.entry.photo.within.near.place = { $place }까지의 거리는 { $distance }이며, 사진 위치의 오차 범위는 { $margin }입니다.

journal.window.map.entry.photo.within.near.place.category = { $place }({ $category })까지의 거리는 { $distance }이며, 사진 위치의 오차 범위는 { $margin }입니다.

journal.window.map.entry.photo.within.too.wide = 사진 위치의 오차 범위가 { $margin }로 너무 넓어, 건물이나 가까운 장소의 이름을 붙일 수 없습니다.

journal.window.map.entry.photo.within = 오차 범위를 포함한 사진 위치가 { $area } 안에 있습니다.

journal.window.map.entry.precision.approximate = 대략적인 위치

journal.window.map.entry.readings.rough = { $quantity ->
   *[other] { $count }개는 정확도가 낮으며, 오차 범위가 { $distance } 이상입니다
}

journal.window.map.entry.readings.within = 여기의 모든 위치 지점은 오차 범위를 포함해 { $area } 안에 있습니다.

journal.window.map.entry.reported.visit = { $device }에서{ $slot1 }보고한{ $slot2 }방문

journal.window.map.entry.stay.within.inside.place = 이 위치 지점들은 오차 범위를 포함해 모두 중심에서 { $margin } 안에 있으며, 그 범위 전체가 { $place } 안에 있습니다.

journal.window.map.entry.stay.within.near.place = { $place }까지의 거리는 { $distance }이며, 이 위치 지점들은 오차 범위를 포함해 모두 중심에서 { $margin } 안에 있습니다.

journal.window.map.entry.stay.within.near.place.category = { $place }({ $category })까지의 거리는 { $distance }이며, 이 위치 지점들은 오차 범위를 포함해 모두 중심에서 { $margin } 안에 있습니다.

journal.window.map.entry.stay.precise.within.reason =
    { $quantity ->
       *[other] 이 머문 곳의 정확한 위치 지점은 { $count }개입니다. 내 저널은 첫 지점에서 { $distance } 안에 5분 이상 이어진 정확한 위치 지점으로 머문 곳을 추정하며, 시각은 그중 첫 지점과 마지막 지점의 시각입니다.
    }

journal.window.map.entry.stay.recorded.device = 내 저널이 { $device }의 위치 지점으로 추정한 머문 곳

journal.window.map.entry.stay.within = 이 위치 지점들은 오차 범위를 포함해 모두 { $area } 안에 있습니다.

journal.window.map.entry.time.arrival = 도착:{ $slot1 }{ $time }

journal.window.map.entry.time.departure = 출발:{ $slot1 }{ $time }

journal.window.map.entry.time.missing.arrival = 도착 시각 알 수 없음

journal.window.map.entry.time.missing.departure = 보고된 출발 없음

journal.window.map.entry.transcripts.segments =
    { $quantity ->
       *[other] 기억에서 열기: 구간 { $count }개
    }

journal.window.map.entry.visit.within.inside.place = 기기가 파악한 위치의 오차 범위는 { $margin }이며, 그 범위 전체가 { $place } 안에 있습니다.

journal.window.map.entry.visit.within.near.place = { $place }까지의 거리는 { $distance }이며, 기기가 파악한 위치의 오차 범위는 { $margin }입니다.

journal.window.map.entry.visit.within.near.place.category = { $place }({ $category })까지의 거리는 { $distance }이며, 기기가 파악한 위치의 오차 범위는 { $margin }입니다.

journal.window.map.entry.visit.within.too.wide = 기기가 파악한 위치의 오차 범위가 { $margin }로 너무 넓어, 건물이나 가까운 장소의 이름을 붙일 수 없습니다.

journal.window.map.entry.visit.within = 오차 범위를 포함한 기기의 위치가 { $area } 안에 있습니다.

journal.window.map.field.label.call.it = 이렇게 부르기

journal.window.map.field.label.hide.this.place = 이 장소 숨기기

journal.window.map.field.label.name = 이름

journal.window.map.heading.couldn.t.open.this.day.s = 이날의 위치를 열지 못했습니다.

journal.window.map.heading.no.location.in.your.journal.yet = 내 저널에 아직 위치가 없습니다

journal.window.map.heading.no.location.kept.for.this.day = 이날 보관된 위치가 없습니다

journal.window.map.label.about.distance = 약 { $distance }

journal.window.map.leaflet.zoom.in = 확대

journal.window.map.leaflet.zoom.out = 축소

journal.window.map.link.label.next.month = 다음 달

journal.window.map.link.label.open.in.transcripts = 기억에서 열기

journal.window.map.link.label.open.the.day = 그날 열기

journal.window.map.link.label.place = 장소

journal.window.map.link.label.places = 장소

journal.window.map.link.label.previous.month = 이전 달

journal.window.map.link.label.the.day = 하루

journal.window.map.link.label.the.week.after = 그다음 주

journal.window.map.link.label.the.week.before = 그전 주

journal.window.map.link.label.this.month = 그달

journal.window.map.link.label.this.week = 그 주

journal.window.map.month.area.around = { $name }{ $slot1 }주변

journal.window.map.month.area.clipped = { $month } 안의 시간만 계산합니다.

journal.window.map.month.area.days.in.month =
    { $quantity ->
       *[other] 그달 { $count }일
    }

journal.window.map.month.area.days.ratio = { $days_in_month }일 중 { $days_with_stops }일

journal.window.map.month.area.days.show.all =
    { $quantity ->
       *[other] { $count }일 모두 보기
    }

journal.window.map.month.area.distance.first =
    { $direction ->
       *[east] 목록의 첫 번째 구역에서 동쪽으로 { $distance }
        [north-east] 목록의 첫 번째 구역에서 북동쪽으로 { $distance }
        [north] 목록의 첫 번째 구역에서 북쪽으로 { $distance }
        [north-west] 목록의 첫 번째 구역에서 북서쪽으로 { $distance }
        [west] 목록의 첫 번째 구역에서 서쪽으로 { $distance }
        [south-west] 목록의 첫 번째 구역에서 남서쪽으로 { $distance }
        [south] 목록의 첫 번째 구역에서 남쪽으로 { $distance }
        [south-east] 목록의 첫 번째 구역에서 남동쪽으로 { $distance }
    }

journal.window.map.month.area.distance.month =
    { $direction ->
       *[east] 가장 활발한 곳에서 동쪽으로 { $distance }
        [north-east] 가장 활발한 곳에서 북동쪽으로 { $distance }
        [north] 가장 활발한 곳에서 북쪽으로 { $distance }
        [north-west] 가장 활발한 곳에서 북서쪽으로 { $distance }
        [west] 가장 활발한 곳에서 서쪽으로 { $distance }
        [south-west] 가장 활발한 곳에서 남서쪽으로 { $distance }
        [south] 가장 활발한 곳에서 남쪽으로 { $distance }
        [south-east] 가장 활발한 곳에서 남동쪽으로 { $distance }
    }

journal.window.map.month.area.distance.trip =
    { $direction ->
       *[east] 이 여행의 가장 활발한 곳에서 동쪽으로 { $distance }
        [north-east] 이 여행의 가장 활발한 곳에서 북동쪽으로 { $distance }
        [north] 이 여행의 가장 활발한 곳에서 북쪽으로 { $distance }
        [north-west] 이 여행의 가장 활발한 곳에서 북서쪽으로 { $distance }
        [west] 이 여행의 가장 활발한 곳에서 서쪽으로 { $distance }
        [south-west] 이 여행의 가장 활발한 곳에서 남서쪽으로 { $distance }
        [south] 이 여행의 가장 활발한 곳에서 남쪽으로 { $distance }
        [south-east] 이 여행의 가장 활발한 곳에서 남동쪽으로 { $distance }
    }

journal.window.map.month.area.live.days =
    { $quantity ->
       *[other] { $name }, 그달 { $count }일
    }

journal.window.map.month.area.open.stops =
    { $quantity ->
       *[other] 도착이나 출발이 없는 방문이 { $count }회 있어, 그 시간은 시간 합계와 숙박 수에 포함되지 않습니다. 그래도 그날은 일수에 포함됩니다.
    }

journal.window.map.month.area.size = 너비 { $size }의 구역

journal.window.map.month.areas.list.region =
    { $quantity ->
       *[other] { $area } 구역 { $count }개, 일수가 많은 순서입니다.
    }

journal.window.map.month.areas.list.region.home =
    { $quantity ->
       *[other] { $area } 주변 구역 { $count }개, 일수가 많은 순서입니다.
    }

journal.window.map.month.areas.list.region.shared =
    { $quantity ->
       *[other] { $area } 구역 { $count }개, 모두 { $region }에 있으며 일수가 많은 순서입니다.
    }

journal.window.map.month.areas.list.region.shared.home =
    { $quantity ->
       *[other] { $area } 주변 구역 { $count }개, 모두 { $region }에 있으며 일수가 많은 순서입니다.
    }

journal.window.map.month.areas.list.trip =
    { $quantity ->
       *[other] { $date } 여행의 구역 { $count }개, 일수가 많은 순서입니다.
    }

journal.window.map.month.areas.list.trip.shared =
    { $quantity ->
       *[other] { $date } 여행의 구역 { $count }개, 모두 { $region }에 있으며 일수가 많은 순서입니다.
    }

journal.window.map.month.areas.live.zoom =
    { $quantity ->
       *[other] 구역 { $count }개로 확대됨
    }

journal.window.map.month.areas.outlined =
    { $quantity ->
       *[other] 윤곽선으로 표시된 구역 { $count }개
    }

journal.window.map.month.areas.outside.show.all =
    { $quantity ->
       *[other] 지도 밖의 구역 { $count }개 · 모두 보기
    }

journal.window.map.month.areas.show.all =
    { $quantity ->
       *[other] 구역 { $count }개 모두 보기
    }

journal.window.map.month.choice.trip.dates = { $date } 여행

journal.window.map.month.day.location.none = 내 저널에{ $slot1 }{ $date }의 위치가 없습니다. 위치가 일시 중지되었거나 꺼져 있었을 수도 있고, 휴대전화가 내 저널에 연결하지 못했을 수도 있습니다. 어느 쪽인지 내 저널은 알 수 없습니다.

journal.window.map.month.day.stay.readings =
    { $quantity ->
       *[other] 내 저널이 추정한 머문 곳(휴대전화의 위치 지점 { $count }개)
    }

journal.window.map.month.days.show.fewer = 날짜 적게 보기

journal.window.map.month.explanation.midnight = { $month }{ $slot1 }안에 있는{ $slot2 }시간만 계산합니다. { $previous }{ $slot3 }{ $day }일에{ $slot4 }시작된{ $slot5 }방문은 자정부터 계산합니다.

journal.window.map.month.heading = { $year }년{ $slot1 }{ $month }

journal.window.map.month.live.areas.all = 모든 구역 표시 중

journal.window.map.month.live.choice.none = 선택한 항목 없음

journal.window.map.month.live.fit = 지도를 전체 보기로 맞춤

journal.window.map.month.live.showing.choice = { $name }{ $slot1 }표시 중

journal.window.map.month.live.showing.home = { $area } 주변 표시 중

journal.window.map.month.live.zoomed.in = 확대됨

journal.window.map.month.live.zoomed.out = 축소됨

journal.window.map.month.location.gaps =
    { $quantity ->
       *[other] 위치가 보관되지 않은 날이 { $count }일 있습니다.
    }

journal.window.map.month.map.area.summary =
    { $shaded_quantity ->
       *[other] { $area } 지도: 음영으로 표시된 구역 { $shaded_areas }개, 너비 { $size }. 같은 구역이 그달의 구역에 나열되어 있습니다.
    }

journal.window.map.month.map.area.summary.home =
    { $shaded_quantity ->
       *[other] { $area } 주변 구역의 지도: 음영으로 표시된 구역 { $shaded_areas }개, 너비 { $size }. 같은 구역이 그달의 구역에 나열되어 있습니다.
    }

journal.window.map.month.map.group.summary =
    { $shaded_quantity ->
       *[other] { $area_quantity ->
           *[other] { $area } 지도: 음영으로 표시된 구역 { $shaded_areas }개, 너비 { $size }. 그달의 구역에 나열된 구역 { $areas }개가 들어 있습니다.
        }
    }

journal.window.map.month.map.group.summary.home =
    { $shaded_quantity ->
       *[other] { $area_quantity ->
           *[other] { $area } 주변 구역의 지도: 음영으로 표시된 구역 { $shaded_areas }개, 너비 { $size }. 그달의 구역에 나열된 구역 { $areas }개가 들어 있습니다.
        }
    }

journal.window.map.month.map.nothing.drawn = 여기에 표시된 항목 없음

journal.window.map.month.readings.undrawn =
    { $quantity ->
       *[other] 표시하지 않음: 위치 지점 { $count }개.
    }

journal.window.map.month.stops.calendar =
    { $stops_quantity ->
       *[other] { $days_in_month }일 중 { $days_with_stops }일에 들른 곳 있음
    }

journal.window.map.month.stops.glance =
    { $stops_quantity ->
       *[other] { $days_in_month }일 중 { $days_with_stops }일에 들른 곳이 있습니다.
    }

journal.window.map.month.stops.glance.home.days =
    { $stops_quantity ->
       *[other] { $days_in_month }일 중 { $days_with_stops }일에 들른 곳이 있습니다: { $home_area } 주변 { $home_days }일.
    }

journal.window.map.month.stops.glance.trips.far.days =
    { $trip_quantity ->
       *[other] { $stops_quantity ->
           *[other] { $days_in_month }일 중 { $days_with_stops }일에 들른 곳이 있습니다: { $home_area } 주변 { $home_days }일, 그리고 { $distance } 넘게 떨어진 여행 { $trips }회.
        }
    }

journal.window.map.month.stops.undrawn.hidden =
    { $quantity ->
       *[other] 숨긴 장소 { $count }곳
    }

journal.window.map.month.stops.undrawn.over.margin =
    { $quantity ->
       *[other] 오차 범위가 { $margin } 초과이거나 보고되지 않은 들른 곳 { $count }곳
    }

journal.window.map.month.strip.faded.bar = 흐려지는 막대에는 도착이나 출발 시각이 없습니다.

journal.window.map.month.strip.visits.and.stays = 채워진 막대는 보고된 방문이고, 윤곽선 막대는 내 저널이 추정한 머문 곳입니다.

journal.window.map.month.time.all.day = 종일

journal.window.map.month.time.from = { $time }{ $slot1 }이후

journal.window.map.month.time.until = { $time }{ $slot1 }이전

journal.window.map.month.zoom.notice = 확대된 상태입니다.

journal.window.map.months.label.april = 4월

journal.window.map.months.label.august = 8월

journal.window.map.months.label.december = 12월

journal.window.map.months.label.february = 2월

journal.window.map.months.label.january = 1월

journal.window.map.months.label.july = 7월

journal.window.map.months.label.june = 6월

journal.window.map.months.label.march = 3월

journal.window.map.months.label.may = 5월

journal.window.map.months.label.november = 11월

journal.window.map.months.label.october = 10월

journal.window.map.months.label.september = 9월

journal.window.map.navigation.go.day = { $date } 보기

journal.window.map.navigation.go.month = { $year }년 { $month } 보기

journal.window.map.option.label.home = 집

journal.window.map.option.label.nothing = 없음

journal.window.map.option.label.work = 직장

journal.window.map.place.named.link = 직접 이름을 붙인 장소 "{ $name }"

journal.window.map.place.named.reason = 이 장소에 직접 붙인 이름은 "{ $name }"입니다.

journal.window.map.place.recorded.range = { $first }~{ $last }

journal.window.map.place.recorded.range.today = { $first } ~ 오늘

journal.window.map.place.stays.show.more = 더 보기({ $remaining }개 남음)

journal.window.map.place.visibility.hidden = · 숨겨짐

journal.window.map.response.accuracy.busy = 위치 정확도를 이미 다운로드하고 있습니다.

journal.window.map.response.accuracy.busy.detail = 다운로드가 진행 중입니다

journal.window.map.response.accuracy.download.failed = 위치 정확도를 다운로드하지 못했습니다.

journal.window.map.response.accuracy.not.offered = 이 버전의 내 저널에는 위치 정확도 다운로드가 없습니다.

journal.window.map.response.accuracy.not.offered.detail = 제공되는 항목이 없습니다

journal.window.map.response.accuracy.remove.failed = 위치 정확도를 제거하지 못했습니다.

journal.window.map.response.area.unavailable = 내 저널에 포함된 장소 이름을 읽지 못했습니다.

journal.window.map.response.day.invalid = 그 날짜를 사용하지 못했습니다.

journal.window.map.response.day.invalid.detail = 날짜를 찾지 못했습니다

journal.window.map.response.edit.alias = { $slot1 } 값은 { $slot2 }, { $slot3 }, { $slot4 } 중 하나여야 합니다

journal.window.map.response.edit.body = 본문은 { $slot1 } 객체여야 합니다

journal.window.map.response.edit.failed = 변경 사항을 저장하지 못했습니다.

journal.window.map.response.edit.hidden = { $slot1 } 값은 { $slot2 } 또는 { $slot3 } 중 하나여야 합니다

journal.window.map.response.edit.invalid = 변경 사항을 사용하지 못했습니다.

journal.window.map.response.edit.name = { $slot1 } 값은 문자열이거나 { $slot2 } 값이어야 합니다

journal.window.map.response.month.invalid = 그달을 사용하지 못했습니다.

journal.window.map.response.month.invalid.detail = 월은 { $slot1 } 형식이어야 합니다

journal.window.map.response.place.unknown = 그 장소는 내 저널에 없습니다.

journal.window.map.response.place.unknown.detail = 장소를 찾지 못했습니다

journal.window.map.section.heading.areas.this.month = 그달의 구역

journal.window.map.section.heading.day.by.day = 날짜별

journal.window.map.section.heading.deleting.any.of.this = 여기 있는 항목 삭제

journal.window.map.section.heading.edit.this.place = 이 장소 편집

journal.window.map.section.heading.location.accuracy = 위치 정확도

journal.window.map.section.heading.the.day.in.order = 하루, 시간순

journal.window.map.section.heading.the.map = 지도

journal.window.map.section.heading.the.month.at.a.glance = 한눈에 보는 한 달

journal.window.map.section.heading.visits.and.stays.here = 이곳의 방문과 머문 곳

journal.window.map.status.text.couldn.t.open.this.month.s = 그달의 위치를 열지 못했습니다.

journal.window.map.text.loading = 불러오는 중…

journal.window.map.text.loading.this.day.s.location = 이날의 위치를 불러오는 중…

journal.window.map.text.loading.your.journal.s.location = 내 저널의 위치를 불러오는 중…

journal.window.map.time.since = { $start }부터

journal.window.map.time.since.day = { $start }부터

journal.window.map.time.until = { $end }까지

journal.window.map.time.until.day = { $end }까지

journal.window.map.visible.text.a.hidden.place.is.off.the = 숨긴 장소는 지도에 표시되지 않으며, 내 저널이 날마다 내가 있던 곳에 대해 쓰는 글에서도 제외됩니다. 이 글이 검색 결과나 활동에 표시될 때도, 연결된 에이전트에 제공될 때도 마찬가지입니다. 새 일일 요약에서도 제외됩니다.

journal.window.map.visible.text.a.night.counts = 한 장소의 방문이나 머문 곳이 { $from }부터 { $to }까지의 시간 중 두 시간 이상을 차지하면 1박으로 계산합니다.

journal.window.map.visible.text.a.place.is.a.spot.your = 장소는 휴대전화가 서로 다른 두 날짜에 방문을 보고했거나 머문 지점 가운데, 한 지점으로 볼 만큼 서로 가까운 곳입니다. 대략적인 위치로는 장소가 만들어지지 않습니다.

journal.window.map.visible.text.a.place.lasts.as.long.as = 장소는 그 바탕이 된 구간이 남아 있는 동안 유지됩니다. 기억 화면에서 그 구간을 삭제하면 장소와 그 이름도 사라집니다.

journal.window.map.visible.text.a.place.starts.from.visits.within = 장소는 서로 { $near } 안에 있고 다른 장소와는 { $apart } 넘게 떨어진 방문이나 머문 곳이 둘 이상의 날짜에 있을 때 만들어집니다. 이후 그 장소의 { $near } 안에 있는 방문이나 머문 곳은 그 장소에 합쳐집니다. 오차 범위가 { $near } 초과인 머문 곳이나 방문은 장소를 만들지도, 장소에 합쳐지지도 않습니다.

journal.window.map.visible.text.a.place.you.hid.isn.t = 숨긴 장소는 표시되지 않습니다. 그곳의 방문은 날짜별 목록에 계속 표시됩니다.

journal.window.map.visible.text.a.stay.is.worked.out.within = 머문 곳은 간격이 5분을 넘지 않고, 5분 이상 첫 지점에서 { $distance } 안에 있던 정확한 위치 지점으로 추정합니다. 대략적인 위치 지점으로는 머문 곳이 만들어지지 않습니다. 머문 곳의 시각은 첫 위치 지점과 마지막 위치 지점의 시각입니다.

journal.window.map.visible.text.a.stop.at.one.of.your.places = 내 장소 중 한 곳에 들르면 그 장소의 위치에 표시되므로, 한 장소가 두 구역으로 나뉘는 일은 없습니다. 오차 범위가 보고되지 않았거나 { $margin } 초과인 들른 곳은 표시되지 않으며, 들른 곳 사이의 시간도 표시되지 않습니다.

journal.window.map.visible.text.also.in.this.area = 이 구역에 함께 있는 곳

journal.window.map.visible.text.checking.location.accuracy.before.using.it = 사용하기 전에 위치 정확도를 확인하고 있습니다. 내 저널을 계속 사용할 수 있습니다.

journal.window.map.visible.text.days.here = 여기에 있던 날

journal.window.map.visible.text.days.with.a.stop = 들른 곳이 있는 날

journal.window.map.visible.text.each.area.is.about.across = 각 구역은 너비가 약 { $distance }이며, 보고된 방문과 내 저널이 추정한 머문 곳이 모두 포함됩니다.

journal.window.map.visible.text.every.record.above.opens.in.transcripts = 위의 모든 항목은 기억 화면에서 열립니다. 거기에서 다른 구간과 같은 방법으로 해당 구간을 삭제할 수 있습니다. 삭제한 구간은 지도 화면과 검색에서 사라집니다.

journal.window.map.visible.text.filled.bars.are.visits.your.phone = 채워진 막대는 보고된 방문이고, 윤곽선 막대는 내 저널이 추정한 머문 곳입니다. 위치 지점을 보려면 날짜를 선택하세요.

journal.window.map.visible.text.for.readings.the.times.are.the = 위치 지점의 시각은 그 행의 첫 위치 지점과 마지막 위치 지점의 시각입니다. 어디에 얼마나 오래 있었는지를 뜻하지는 않습니다.

journal.window.map.visible.text.hidden = 숨겨짐

journal.window.map.visible.text.hours.are.shown.for.one.area = 시간은 한 번에 한 구역만, 시작과 끝을 모두 아는 시간만 표시합니다. 두 보고가 같은 시간을 두 구역에 둘 수 있으므로 구역끼리 합산하지 않습니다.

journal.window.map.visible.text.hours.with.both.ends.known = 시작과 끝을 모두 아는 시간

journal.window.map.visible.text.location.accuracy.is.on = 위치 정확도가 켜져 있습니다.

journal.window.map.visible.text.location.accuracy.is.unavailable = 위치 정확도를 사용할 수 없습니다.

journal.window.map.visible.text.location.may.have.been.paused.or = 위치가 일시 중지되었거나 꺼져 있었을 수도 있고, 휴대전화가 내 저널에 연결하지 못했을 수도 있습니다. 어느 쪽인지 내 저널은 알 수 없습니다.

journal.window.map.visible.text.location.was.kept.this.day.but = 이날 위치는 보관되었지만, 들른 곳은 없습니다.

journal.window.map.visible.text.named.features.only.streets.not.shown = 이름 있는 항목만 표시하며, 도로는 표시하지 않습니다.

journal.window.map.visible.text.nights = 숙박 수

journal.window.map.visible.text.no.location.kept.for.this.day = 이날 보관된 위치가 없습니다.

journal.window.map.visible.text.no.location.kept.for.this.month = 그달에 보관된 위치가 없습니다.

journal.window.map.visible.text.no.places.yet = 아직 장소가 없습니다.

journal.window.map.visible.text.no.stops.to.draw.this.month = 그달에는 표시할 들른 곳이 없습니다.

journal.window.map.visible.text.not.drawn.here = 여기에 표시하지 않은 항목:

journal.window.map.visible.text.nothing.drawn.here = · 여기에 표시된 항목 없음

journal.window.map.visible.text.on.the.map.a.run.of = 지도에서는 연속된 정확한 위치 지점이 그 가운데 지점에 점 하나로 표시되므로, 하루가 이동 경로처럼 보이지 않습니다. 목록에서는 모든 위치 지점을 셉니다.

journal.window.map.visible.text.one.stop.one.row = 들른 곳에 내 기기가 둘 이상 있었으면 한 행으로 표시합니다. 그때 그곳에서 측정된 위치 지점도 함께 셉니다.

journal.window.map.visible.text.saved = 저장했습니다.

journal.window.map.visible.text.shades.run.from.day.lightest.through = 다섯 단계의 음영은 이곳에 들른 날의 수를 나타냅니다. 각 단계는 1일, 2~3일, 4~7일, 8~14일, 15일 이상입니다.

journal.window.map.visible.text.show.fewer = 적게 보기

journal.window.map.visible.text.stops = 들른 곳

journal.window.map.visible.text.stops.in.order = 들른 곳, 시간순

journal.window.map.visible.text.that.change.couldn.t.be.saved = 변경 사항을 저장하지 못했습니다.

journal.window.map.visible.text.the.shade.counts.days.not.hours = 음영은 시간이 아니라 일수를 나타냅니다. 보고가 아무리 많아도 하루는 한 구역에서 한 번만 세며, 방문은 도착이나 출발을 알 수 없어도 그날의 일수에 포함됩니다.

journal.window.map.visible.text.the.stops.your.journal.holds.for = 내 저널에 보관된 그달의 들른 곳입니다. 각 구역의 음영은 그 안에 들른 곳이 있는 날의 수를 나타냅니다.

journal.window.map.visible.text.there.s.no.street.map.a = 도로 지도는 없습니다. 도로 지도는 지도 서비스에서 조각별로 불러오며, 맞는 조각을 요청하면 내가 어디에 있었는지 그 서비스에 알려 주게 됩니다.

journal.window.map.visible.text.there.s.no.street.map.the = 도로 지도는 없습니다. 이름은 내 저널에 포함되어 있거나 내가 다운로드한 것이며, 지도 서비스에는 아무것도 요청하지 않습니다.

journal.window.map.visible.text.to.remove.a.visit.or.stay = 방문이나 머문 곳을 제거하려면 그날을 열고 기억 화면에서 해당 항목을 삭제하세요. 장소는 그곳의 방문이나 머문 곳이 남아 있는 동안 유지됩니다.

journal.window.map.visible.text.what.you.call.a.place.a = 장소에 붙인 이름이나 집, 직장 지정은 검색과 내 저널 자체의 생각에 사용되며, 내 저널 전체의 전사문을 볼 수 있는 에이전트도 읽을 수 있습니다.

journal.window.map.visible.text.where = 지역

journal.window.map.visible.text.where.starts.around.the.area.within = "지역"은 일수가 가장 많은 구역 주변에서 시작하며, 그 구역에서 { $distance } 안에 있는 모든 들른 곳이 포함됩니다. 더 먼 곳에 들른 날이 이어지면 여행이 되고, 여행은 날짜로 표시합니다.

journal.window.map.visible.text.with.location.accuracy.a.visit.can = 위치 정확도를 사용하면 방문에 휴대전화의 오차 범위 안에 있는 장소를 "근처"로 표시할 수 있습니다. 모든 항목에는 그렇게 표시된 이유가 나옵니다.

journal.window.map.visible.text.with.location.accuracy.a.visit.can.variant2 = 위치 정확도를 사용하면, 휴대전화의 오차 범위 전체가 어떤 장소의 윤곽 안에 있을 때 방문에 그 장소를 "장소:"로 표시하고, 오차 범위 안에 있는 장소는 "근처"로 표시할 수 있습니다. "안"은 오차 범위 전체가 동네나 도시, 마을처럼 더 큰 윤곽 안에 있다는 뜻입니다. 모든 항목에는 그렇게 표시된 이유가 나옵니다.

journal.window.map.visible.text.without.it.a.visit.is.named = 사용하지 않으면 방문에 가까운 도시나 마을의 이름이 붙습니다.

journal.window.map.visible.text.without.location.accuracy.each.reading.is = 위치 정확도를 사용하지 않으면 각 위치 지점에는 그 구역을 가장 잘 나타내는 도시나 마을의 이름이 붙으며, 실제로 있던 도시나 마을이 아닐 때도 있습니다. 그래서 "근처"라고 표시합니다.

journal.window.map.visible.text.you.can.name.a.place.hiding.within = 장소에 이름을 붙이거나, 집이나 직장으로 지정하거나, 숨길 수 있습니다. 숨기면 그 장소의 { $distance } 안에 있는 모든 항목이 지도에 표시되지 않으며, 내 저널이 날마다 내가 있던 곳에 대해 쓰는 글에서도 제외됩니다. 여기 있는 그날의 목록에는 계속 표시됩니다.

journal.window.map.visible.text.your.journal.couldn.t.read.the = 내 저널이 이날 보관된 위치를 읽지 못했습니다.

journal.window.map.visible.text.your.journal.draws.this.from.the = 내 저널은 휴대전화가 보낸 위치 지점과, 내 저널에 포함되어 있거나 내가 다운로드한 이름으로 이 지도를 표시합니다. 지도 서비스에는 아무것도 요청하지 않습니다.

journal.window.map.visible.text.your.phone.often.reports.an.arrival = 휴대전화는 도착을 먼저 보고하고 방문 전체를 나중에 보고하는 경우가 많습니다. 두 보고는 한 번의 방문입니다.

journal.window.map.week.heading = { $date }부터 시작하는{ $slot1 }주

journal.window.map.week.readings.without.stops =
    { $quantity ->
       *[other] 위치 지점 { $count }개, 방문이나 머문 곳 없음
    }

journal.window.map.window.explanation.a.place.in.your.journal = 내 저널에 있는 장소

journal.window.map.window.explanation.a.segment.your.journal.couldn.t = 내 저널이 읽지 못한 구간

journal.window.map.window.explanation.a.stay.your.journal.worked.out = 내 저널이 추정한 머문 곳

journal.window.map.window.explanation.a.visit.your.device.reported = 내 기기에서 보고한 방문

journal.window.map.window.explanation.a.visit.your.phone.reported = 내 휴대전화에서 보고한 방문

journal.window.map.window.explanation.approximate.location.each.reading.is.only = 대략적인 위치: 각 위치 지점은 몇 km 이내로만 정확하므로, 도시나 마을의 이름은 붙일 수 있지만 건물의 이름은 붙일 수 없습니다.

journal.window.map.window.explanation.approximate.location.miles = 대략적인 위치: 각 위치 지점은 몇 마일 이내로만 정확하므로, 도시나 마을의 이름은 붙일 수 있지만 건물의 이름은 붙일 수 없습니다.

journal.window.map.window.explanation.choose.a.day.in.the.calendar = 달력에서 날짜를 선택하세요.

journal.window.map.window.explanation.choose.an.area.on.the.map = 지도나 목록에서 구역을 선택하거나 달력에서 날짜를 선택하세요.

journal.window.map.window.explanation.each.bar.is.a.visit.your = 각 막대는 보고된 방문입니다.

journal.window.map.window.explanation.from.a.checkin = 체크인에서

journal.window.map.window.explanation.from.a.photo = 사진에서

journal.window.map.window.explanation.hidden.from.the.map = 지도에서 숨겨짐

journal.window.map.window.explanation.in.the.chosen.area = 선택한 구역 안

journal.window.map.window.explanation.location.accuracy.couldn.t.be.downloaded = 위치 정확도를 다운로드하지 못했습니다. 잠시 후 다시 시도하세요.

journal.window.map.window.explanation.location.accuracy.couldn.t.be.saved = 위치 정확도를 내 저널의 폴더에 저장하지 못했습니다.

journal.window.map.window.explanation.location.accuracy.failed.its.file.check = 위치 정확도가 파일 검사를 통과하지 못했습니다. 사용하기 전에 다시 다운로드하세요.

journal.window.map.window.explanation.location.comes.from.the.solstone.app = 위치는 휴대전화의 solstone 앱에서 위치를 켜면 그 앱에서 들어옵니다. 앱이 받은 내용은 내 저널에 들어가고 여기에 날짜별로 표시됩니다.

journal.window.map.window.explanation.location.couldn.t.be.read = 위치를 읽지 못함

journal.window.map.window.explanation.map.fitted.to.these.areas = 이 구역들에 맞춘 지도

journal.window.map.window.explanation.margin.of.error.over.or = 오차 범위가 { $margin } 초과이거나 보고되지 않음

journal.window.map.window.explanation.no.named.town.nearby = 근처에 이름 있는 도시나 마을 없음

journal.window.map.window.explanation.open.it.in.transcripts.to.see = 보거나 삭제하려면 기억 화면에서 여세요

journal.window.map.window.explanation.the.area.with.the.most.days = 일수가 가장 많은 구역

journal.window.map.window.explanation.this.trip.s.busiest.area = 이 여행의 가장 활발한 곳

journal.window.map.window.explanation.this.version.of.your.journal.has = 이 버전의 내 저널에는 위치 정확도 다운로드가 없습니다.

journal.window.map.window.explanation.tied.for.the.most.days = 일수가 가장 많은 구역 중 하나(동률)

journal.window.map.window.explanation.where.two.reports.cover.the.same = 두 보고의 시간이 겹치면 그 시간은 한 번만 계산합니다.

journal.window.map.window.explanation.your.journal.couldn.t.read.part = 내 저널이 이날 위치의 일부를 읽지 못했습니다.

journal.window.map.window.explanation.your.watch.gives.only.approximate.location = 워치는 대략적인 위치만 제공하므로, 워치의 위치 지점에는 건물이 아니라 도시나 마을의 이름이 붙습니다.

journal.window.oauth.callback.failure = 로그인을 마치지 못했습니다. 내 저널로 돌아가 다시 시도하세요

journal.window.oauth.callback.success = 로그인했습니다. 이 탭을 닫고 내 저널로 돌아가면 됩니다

journal.window.oauth.cancel.after.code = 마음이 바뀌었습니까? 이 탭을 닫으세요. 아무것도 연결되지 않으며, 이 코드는 다시 사용할 수 없습니다.

journal.window.oauth.cancel.before.code = 본인이 아니거나 예상하지 못한 요청입니까? 이 탭을 닫으세요. 아무것도 연결되지 않았으며, 이 코드는 사용되지 않은 채로 남습니다.

journal.window.oauth.cancel.reconnect = 마음이 바뀌었습니까? 이 탭을 닫으세요. 바뀌는 것은 없으며, 이 코드는 다시 사용할 수 없습니다.

journal.window.oauth.closed.continue = 내 코드로 계속

journal.window.oauth.closed.heading = 먼저 페어링 코드를 만드세요.

journal.window.oauth.closed.instructions = 내 저널은 일회용 페어링 코드가 열려 있는 동안에만 에이전트의 연결을 허용합니다.

journal.window.oauth.closed.open.app = solstone 앱 열기

journal.window.oauth.closed.step.one = 내 저널을 열고 에이전트 › 에이전트 연결로 이동하세요.

journal.window.oauth.closed.step.three = 이 탭으로 돌아와 "내 코드로 계속"을 선택하세요.

journal.window.oauth.closed.step.two = 에이전트를 선택해 페어링 코드를 받으세요.

journal.window.oauth.code.explanation = 내 저널에서 직접 코드를 읽는 것이 본인임을 증명합니다. 비밀번호도 로그인도 필요하지 않습니다.

journal.window.oauth.code.heading = 페어링 코드

journal.window.oauth.code.label = 내 저널의 에이전트 › 에이전트 연결에 표시된 코드를 입력하세요

journal.window.oauth.code.matched = 코드 일치함

journal.window.oauth.code.placeholder = XXXX XXXX

journal.window.oauth.connect.button = { $client_name } 연결

journal.window.oauth.connect.heading = { $client_name }에서 내 저널에 연결하려고 합니다.

journal.window.oauth.connect.return = 완료되면 { $return_host } 주소로 돌아갑니다.

journal.window.oauth.connect.return.and.scope = 완료되면 { $return_host } 주소로 돌아갑니다. 에이전트는 자신의 메모를 저장하고 다시 찾을 수 있습니다. 그 밖의 저널 읽기는 내가 선택한 범위 안에서만 이루어집니다.

journal.window.oauth.connect.with.everyday = 일상 접근으로 { $client_name } 연결

journal.window.oauth.connect.with.everything = 전체 접근으로 { $client_name } 연결

journal.window.oauth.error.agent.code = 이 코드는 만들 때 지정한 에이전트에서 더 이상 사용할 수 없습니다. 에이전트 화면에서 새 코드를 만든 다음, 에이전트에서 다시 연결하세요.

journal.window.oauth.error.attempts = 이 요청에 잘못된 코드를 너무 많이 입력했습니다. 에이전트에서 다시 연결하세요.

journal.window.oauth.error.code = 이 페어링 코드는 더 이상 사용할 수 없습니다. 에이전트 화면에서 새 코드를 만든 다음, 에이전트에서 다시 연결하세요.

journal.window.oauth.error.expired = 이 요청은 만료되었거나 더 이상 유효하지 않습니다. 에이전트에서 다시 연결하세요. 코드가 더 이상 열려 있지 않으면 에이전트 화면에서 새 코드를 만들어 사용하세요.

journal.window.oauth.error.facets = 선택한 패싯을 검증하지 못했습니다. 내 저널로 돌아가 다시 시도하세요

journal.window.oauth.error.form.size = 승인 요청이 크기 제한을 초과합니다

journal.window.oauth.error.locked = 잘못된 코드가 너무 많이 입력되었습니다. 에이전트 화면에서 새 코드를 만든 다음, 에이전트에서 다시 연결하세요.

journal.window.oauth.error.locked.heading = 이 페어링 코드는 잠겨 있습니다.

journal.window.oauth.error.no.code = 열려 있는 페어링 코드가 없습니다. 에이전트 화면에서 코드를 만든 다음, 에이전트에서 다시 연결하세요.

journal.window.oauth.error.start = 승인 요청을 시작하지 못했습니다

journal.window.oauth.error.unavailable = 승인을 일시적으로 사용할 수 없습니다

journal.window.oauth.facets.all.detail = 패싯에 속하지 않은 항목과 나중에 추가하는 패싯을 포함해 내 저널 전체에 적용됩니다. 이 에이전트를 특정 패싯으로 제한하려면 선택을 해제하세요.

journal.window.oauth.facets.choose.for = { $client_name }에서 볼 수 있는 패싯 선택

journal.window.oauth.facets.empty = 내 저널에 아직 패싯이 없습니다.

journal.window.oauth.facets.empty.hint = 내 저널에 아직 패싯이 없습니다. 패싯을 만들 때까지 내 저널의 모든 패싯을 선택한 상태로 두세요.

journal.window.oauth.preset.custom = 맞춤

journal.window.oauth.preset.everyday = 일상

journal.window.oauth.preset.everything = 전체

journal.window.oauth.preset.label = 접근 수준

journal.window.oauth.receipt.band.everyday = 일상 맥락

journal.window.oauth.receipt.band.extras = 추가 옵션

journal.window.oauth.receipt.band.sensitive = 개인적이고 민감한 자료

journal.window.oauth.receipt.can.save = 저장 가능

journal.window.oauth.receipt.extra.audio = 오디오 클립

journal.window.oauth.receipt.extra.cycle = 생리 주기 및 임신

journal.window.oauth.receipt.extra.screenshots = 스크린샷

journal.window.oauth.receipt.facets.all = 내 저널의 모든 패싯

journal.window.oauth.receipt.facets.note = 패싯에 속하지 않은 항목과 나중에 추가하는 패싯을 포함해 내 저널 전체에 적용됩니다

journal.window.oauth.receipt.kinds = 종류

journal.window.oauth.receipt.kinds.count.all = { $total }개 모두 포함

journal.window.oauth.receipt.kinds.count.partial = { $total }개 중 { $included }개 포함 · { $excluded }개 제외

journal.window.oauth.receipt.own.notes = 자신의 메모

journal.window.oauth.receipt.sr.included = 포함:

journal.window.oauth.receipt.sr.not.included = 포함되지 않음:

journal.window.oauth.receipt.status.included = 포함됨

journal.window.oauth.receipt.status.left.out = 제외됨

journal.window.oauth.receipt.status.partial = { $total }개 중 { $included }개 포함

journal.window.oauth.receipt.tiles.note = 제안은 타일 화면에서 검토를 기다립니다

journal.window.oauth.reconnect.body = 코드가 일치했습니다. 이 에이전트용으로 내 저널에서 직접 만든 코드이므로, 다시 { $agent_name } 에이전트로 연결됩니다.

journal.window.oauth.reconnect.body.live = 코드가 일치했습니다. 이 에이전트용으로 내 저널에서 직접 만든 코드이므로, 다시 { $agent_name } 에이전트로 연결됩니다. 현재 연결된 에이전트는 작동을 멈춥니다.

journal.window.oauth.reconnect.body.live.memories =
    { $quantity ->
       *[other] 코드가 일치했습니다. 이 에이전트용으로 내 저널에서 직접 만든 코드이므로, 다시 { $agent_name } 에이전트로 연결되며 자신의 기억 { $memory_count }개를 다시 찾을 수 있습니다. 현재 연결된 에이전트는 작동을 멈춥니다.
    }

journal.window.oauth.reconnect.body.memories =
    { $quantity ->
       *[other] 코드가 일치했습니다. 이 에이전트용으로 내 저널에서 직접 만든 코드이므로, 다시 { $agent_name } 에이전트로 연결되며 자신의 기억 { $memory_count }개를 다시 찾을 수 있습니다.
    }

journal.window.oauth.reconnect.button = { $agent_name } 다시 연결

journal.window.oauth.reconnect.current.access = 현재 접근 권한

journal.window.oauth.reconnect.edit.action = 권한 편집

journal.window.oauth.reconnect.edit.heading = { $agent_name }에서 볼 수 있는 내용 변경

journal.window.oauth.reconnect.edit.heading.all = { $agent_name } 권한 변경

journal.window.oauth.reconnect.heading = { $agent_name } 에이전트를 다시 연결하시겠습니까?

journal.window.oauth.reconnect.scope = { $agent_name }에서 볼 수 있는 내용을 선택하세요.

journal.window.oauth.reconnect.scope.live = { $agent_name }에서 지금 볼 수 있는 내용입니다. 볼 수 있는 내용은 여기에서 변경하거나 나중에 에이전트 화면에서 변경할 수 있습니다.

journal.window.oauth.scope.choose.detail = { $client_name }에서 자신의 메모를 저장할 수 있습니다. 그 밖의 모든 것은 내가 선택한 범위 안에서만 이루어집니다.

journal.window.oauth.scope.choose.heading = { $client_name } 에이전트를 연결하시겠습니까?

journal.window.oauth.scope.facets = 내가 선택한 패싯만

journal.window.oauth.scope.heading = { $client_name }에서 볼 수 있는 내용

journal.window.oauth.scope.kinds = 자료의 종류

journal.window.oauth.scope.required.after.code = 내 저널의 모든 패싯을 선택한 상태로 두거나 패싯을 하나 이상 고르고, 자료의 종류를 하나 이상 선택하세요.

journal.window.oauth.scope.required.after.code.tiles = 자료의 종류를 하나 이상 선택하거나 타일 읽기 및 제안을 선택하세요. 자료의 종류를 선택한다면, 내 저널의 모든 패싯을 선택한 상태로 두거나 패싯을 하나 이상 고르세요.

journal.window.oauth.scope.required.before.code = 내 저널 전체와 내가 선택한 패싯만 중 하나를 고르고, 자료의 종류를 하나 이상 고르세요. 코드는 사용되지 않았으므로 아래에 다시 입력하세요.

journal.window.oauth.scope.whole = 내 저널 전체

journal.window.oauth.scope.whole.detail = 지금 내 저널에 있는 모든 것과 나중에 추가되는 모든 것입니다. 나중에 만드는 패싯도 포함됩니다.

journal.window.oauth.step.one = 2단계 중 1단계

journal.window.oauth.step.two = 2단계 중 2단계

journal.window.oauth.step.two.reconnect = 2단계 중 2단계 · 다시 연결

journal.window.oauth.wrong.code = 코드가 일치하지 않았습니다. 다시 입력하세요. 또는 에이전트 화면에서 새 코드를 만든 다음, 에이전트에서 다시 연결하세요.

journal.window.search.agent.action = 작업

journal.window.search.agent.activity = 활동

journal.window.search.agent.audio = 오디오

journal.window.search.agent.audio.transcript = 오디오 전사문

journal.window.search.agent.body = 신체

journal.window.search.agent.brief = 브리핑

journal.window.search.agent.browser = 브라우저

journal.window.search.agent.calendar = 캘린더

journal.window.search.agent.conversation.transcript = 대화 전사문

journal.window.search.agent.describe = 화면 분석

journal.window.search.agent.desktop.activity = 데스크톱 활동

journal.window.search.agent.document.transcript = 문서 전사문

journal.window.search.agent.documents = 문서

journal.window.search.agent.entity.attached = 메모

journal.window.search.agent.entity.detected = 메모

journal.window.search.agent.event = 일정

journal.window.search.agent.event.transcript = 일정 전사문

journal.window.search.agent.flow = 흐름

journal.window.search.agent.granola = granola

journal.window.search.agent.image.transcript = 이미지 전사문

journal.window.search.agent.import = 가져오기

journal.window.search.agent.imported = 가져옴

journal.window.search.agent.location = 위치

journal.window.search.agent.memory = 기억

journal.window.search.agent.morning.briefing = 일일 요약

journal.window.search.agent.note.transcript = 메모 전사문

journal.window.search.agent.objects = 사물

journal.window.search.agent.observation = 메모

journal.window.search.agent.possible.names = 후보 이름

journal.window.search.agent.protected.video = 보호된 동영상

journal.window.search.agent.pulse = 요약

journal.window.search.agent.reflection = 회고

journal.window.search.agent.screen = 화면

journal.window.search.agent.screen.text = 화면 텍스트

journal.window.search.agent.screenshot.transcript = 스크린샷 전사문

journal.window.search.agent.sense = 구간 분석

journal.window.search.agent.session.review = 세션 검토

journal.window.search.agent.story = 이야기

journal.window.search.agent.topics = 주제

journal.window.search.banner.absent = 내 저널이 아직 검색 색인을 만들지 않았습니다.

journal.window.search.banner.absent.waiting =
    { $waiting_quantity ->
       *[other] 내 저널이 아직 검색 색인을 만들지 않았습니다(항목 { $waiting }개 대기 중).
    }

journal.window.search.banner.behind = 검색이 아직 내 저널의 최신 상태를 따라잡지 못해, 일부 결과가 오래된 것일 수 있습니다.

journal.window.search.banner.behind.changes =
    { $changes_quantity ->
       *[other] 검색이 밀린 변경 사항 { $changes }개를 처리하고 있어, 일부 결과가 아직 최신이 아닐 수 있습니다.
    }

journal.window.search.banner.build.action = 검색 색인 만들기

journal.window.search.banner.failing = 검색 색인에 문제가 있어, 결과가 불완전하거나 표시되지 않을 수 있습니다.

journal.window.search.banner.open.status = 상태 열기

journal.window.search.banner.rebuilding = 검색 색인 만드는 중…

journal.window.search.banner.rebuilding.progress = 검색 색인 만드는 중…(항목 { $discovered }개 중 { $indexed }개 색인됨)

journal.window.search.banner.rebuilding.waiting =
    { $waiting_quantity ->
       *[other] 검색 색인 만드는 중…(항목 { $waiting }개 대기 중)
    }

journal.window.search.banner.unreadable = 검색 색인을 읽지 못해 지금은 검색을 사용할 수 없습니다.

journal.window.search.banner.update.action = 지금 업데이트

journal.window.search.banner.update.busy = 업데이트 중…

journal.window.search.banner.update.failed = 검색 색인 업데이트를 시작하지 못했습니다. 다시 시도하세요.

journal.window.search.count.results.across.days =
    { $match_quantity ->
       *[other] { $day_quantity ->
           *[other] { $day_count }일에 걸쳐 일치 항목이 { $match_count }개 있습니다.
        }
    }

journal.window.search.count.results.shown.for.day =
    { $match_quantity ->
       *[other] { $shown_quantity ->
           *[other] 이날의 일치 항목 { $match_count }개 중 상위 { $shown_count }개를 표시합니다.
        }
    }

journal.window.search.date.from = 시작

journal.window.search.date.invalid = 시작 날짜와 같거나 그 이후인 종료 날짜를 선택하세요.

journal.window.search.date.range = 날짜 범위

journal.window.search.date.through = 종료

journal.window.search.entry.close = 항목 닫기

journal.window.search.entry.loading = 항목을 불러오는 중…

journal.window.search.entry.open = 더 읽기

journal.window.search.entry.reindexed = 검색한 뒤에 이 파일이 다시 색인되어, 이 내용이 결과와 일치하지 않을 수 있습니다

journal.window.search.entry.stored.record = 저장된 항목

journal.window.search.glow.label = glow

journal.window.search.glow.modality.front = 전면 카메라

journal.window.search.glow.modality.rear = 후면 카메라

journal.window.search.glow.modality.tapped = 탭으로 남김

journal.window.search.glow.modality.typed = 입력함

journal.window.search.glow.open = glow 열기

journal.window.search.heading = 내 저널 검색

journal.window.search.hit.names = 이름

journal.window.search.link.agents = 에이전트에서 열기

journal.window.search.link.day = 그날 열기 →

journal.window.search.link.entity = 개체 열기

journal.window.search.link.map = 지도에서 열기

journal.window.search.link.transcript = 기억에서 열기

journal.window.search.link.week = 그 주 열기 →

journal.window.search.message.assistant = 어시스턴트

journal.window.search.message.everyone = 모두

journal.window.search.message.meta = 보낸 사람: { $sender }, 받는 사람: { $recipients }

journal.window.search.message.meta.subject = { $base } · { $subject }

journal.window.search.message.sender.subject = { $sender } · { $subject }

journal.window.search.message.unknown = 알 수 없음

journal.window.search.message.you = 나

journal.window.search.paging.accessible.name = 검색 결과 페이지

journal.window.search.paging.day = 이날의 결과 더 보기

journal.window.search.paging.first = 처음 결과로 돌아가기

journal.window.search.paging.newer = 일치하는 더 최근 날짜

journal.window.search.paging.older = 일치하는 더 이전 날짜

journal.window.search.query.label = 단어 또는 구문

journal.window.search.query.placeholder = 무엇을 찾으시겠습니까?

journal.window.search.query.submit = 검색

journal.window.search.response.agent.name = 에이전트 이름은 비워 두거나 경로를 포함할 수 없습니다

journal.window.search.response.date.format = { $field }{ $slot1 }값은 { $slot2 } 형식이어야 합니다

journal.window.search.response.date.real = { $field }{ $slot1 }값은 실제 날짜여야 합니다

journal.window.search.response.date.reverse = { $slot1 } 값은 { $slot2 } 값보다 작거나 같아야 합니다

journal.window.search.response.day.format = { $slot1 } 값은 { $slot2 } 형식이어야 합니다

journal.window.search.response.entry.absent = 이 항목은 더 이상 색인에 없습니다. 결과를 새로 고치려면 다시 검색하세요.

journal.window.search.response.entry.invalid = 잘못된 항목 참조

journal.window.search.response.entry.large = 이 항목은 너무 길어서 여기에 표시할 수 없습니다.

journal.window.search.response.file.not.found = 그 파일을 사용할 수 없습니다.

journal.window.search.response.file.read.failed = 그 파일을 읽지 못했습니다.

journal.window.search.response.filter.agent = 이름이{ $slot1 }{ $name }인 에이전트가 없습니다. 에이전트:{ $slot2 }{ $available }

journal.window.search.response.filter.facet = 이름이{ $slot1 }{ $name }인 패싯이 없습니다. 패싯:{ $slot2 }{ $available }

journal.window.search.response.index.read.detail = 검색 색인을 읽지 못했습니다. 다시 시도하세요.

journal.window.search.response.invalid.day = 그 날짜를 사용하지 못했습니다.

journal.window.search.response.invalid.path = 그 경로를 사용하지 못했습니다.

journal.window.search.response.invalid.value = 그 값 중 하나를 사용하지 못했습니다.

journal.window.search.response.read.agent.absent = 그날에는 그런 종류의 출력이 없습니다

journal.window.search.response.read.bound = { $slot3 } 읽기에서 { $slot1 } 값은 { $slot2 } 값이어야 합니다

journal.window.search.response.read.entity = 개체 결과에는 읽을 파일이 없습니다

journal.window.search.response.read.entry.fields = 색인된 항목에는 같은 검색 결과의 { $slot1 }, { $slot2 }, { $slot3 } 값이 필요합니다

journal.window.search.response.read.failed = 저널 파일을 읽지 못했습니다

journal.window.search.response.read.file.absent = 저널 파일을 찾지 못했습니다

journal.window.search.response.read.mixed.entry = 색인된 항목은 { $slot1 }, { $slot2 }, { $slot3 } 값과 함께 사용할 수 없습니다

journal.window.search.response.read.mixed.file = { $slot1 } 값은 { $slot2 }, { $slot3 }, { $slot4 } 값과 함께 사용할 수 없습니다

journal.window.search.response.read.required = { $slot1 } 또는 { $slot2 } 값이 필요합니다

journal.window.search.response.read.suffix = 경로를 읽기 전에 검색 결과의 { $slot1 } 접미사를 제거하세요

journal.window.search.response.search.failed = 지금은 내 저널을 검색하지 못했습니다.

journal.window.search.response.segment.invalid = 잘못된 구간 키

journal.window.search.response.segment.several.folders = { $segment } 값과 일치하는 구간이 둘 이상입니다: { $folders }. 그중 한 폴더의 파일을 { $slot1 } 값으로 지정해 읽으세요.

journal.window.search.response.segment.several.streams = { $segment } 값과 일치하는 구간이 둘 이상입니다: { $folders }. { $slot1 } 값으로 하나를 선택하거나({ $streams }), 그중 한 폴더의 파일을 { $slot2 } 값으로 지정해 읽으세요.

journal.window.search.response.stream.misplaced = { $slot1 } 값에는 { $slot2 } 값이 필요하며, { $slot3 } 값과 함께 사용할 수 없습니다

journal.window.search.status.changed = "{ $query }"에 대한 검색 결과입니다. 이후에 검색 조건을 변경했으므로 다시 검색하세요.

journal.window.search.status.changed.no.words = 검색한 뒤에 검색 조건을 변경했으므로 다시 검색하세요.

journal.window.search.status.details = 세부 정보

journal.window.search.status.empty.query = 내 저널을 검색할 단어나 구문을 입력하세요.

journal.window.search.status.entry.failed = 이 항목을 열지 못했습니다.{ $slot1 }{ $detail }

journal.window.search.status.entry.failure.details = 이 항목을 열지 못했습니다. { $detail } { $diagnostic }

journal.window.search.status.entry.failure.retry = 이 항목을 열지 못했습니다. 다시 시도하세요.

journal.window.search.status.entry.failure.retry.diagnostic = 이 항목을 열지 못했습니다. 다시 시도하세요. { $diagnostic }

journal.window.search.status.failure.index.absent = 내 저널을 검색하지 못했습니다: 내 저널에 아직 검색 색인이 없습니다.

journal.window.search.status.failure.index.empty = 내 저널을 검색하지 못했습니다: 아직 색인된 항목이 없습니다.

journal.window.search.status.failure.index.locked = 내 저널을 검색하지 못했습니다: 지금 검색 색인이 사용 중입니다.

journal.window.search.status.failure.index.unreadable = 내 저널을 검색하지 못했습니다: 검색 색인을 읽지 못했습니다.

journal.window.search.status.failure.retry = 내 저널을 검색하지 못했습니다. 다시 시도하세요.

journal.window.search.status.index.rebuilding = 검색 색인을 다시 만들고 있어, 당분간 이전 날짜가 빠져 있을 수 있습니다.

journal.window.search.status.initial = 내 저널 전체를 검색하세요. "정확한 구문"은 따옴표로 묶고, 결과를 더 빨리 보려면 위에서 날짜 범위를 좁히세요.

journal.window.search.status.loading = 내 저널을 검색하는 중…

journal.window.search.status.narrow = 단어를 추가해 일치 항목을 좁히세요.

journal.window.search.status.none = 일치하는 항목이 없습니다. 단어를 줄이거나 날짜 범위를 넓혀 보세요.

journal.window.search.status.progress = 아직{ $slot1 }검색하는 중…{ $slot2 }{ $seconds }초.

journal.window.search.status.progress.all.days = 아직{ $slot1 }검색하는 중…{ $slot2 }{ $seconds }초. 하루만 검색하면 대개 훨씬 빠릅니다.

journal.window.search.status.relaxed = 정확히 일치하는 항목이 없어, 범위를 넓혀 찾은 항목을 표시합니다.

journal.window.search.status.retry = 다시 시도

journal.window.search.status.search.failed.other = 내 저널을 검색하지 못했습니다.{ $slot1 }{ $detail }

journal.window.search.transactions.only = 거래만

journal.window.transcripts.preview.unavailable = 이 기억을 열지 못했습니다. 해당 날짜에서 내용을 확인하세요.

journal.window.transcripts.accessible.label.current.time = 현재 시각

journal.window.transcripts.accessible.label.screenshot.viewer = 스크린샷 뷰어

journal.window.transcripts.accessible.name.body.context.events = 신체 정보 맥락 이벤트

journal.window.transcripts.accessible.name.close = 닫기

journal.window.transcripts.accessible.name.copy.stream.id = 스트림 ID 복사

journal.window.transcripts.accessible.name.day.timeline = 하루 타임라인

journal.window.transcripts.accessible.name.items = 항목

journal.window.transcripts.also.at.this.time = 이 시간의 다른 항목:

journal.window.transcripts.also.item = { $label }, { $span }

journal.window.transcripts.analysis.analyzing.audio = 오디오 · 분석 중…

journal.window.transcripts.analysis.analyzing.image = 사진 · 분석 중…

journal.window.transcripts.analysis.analyzing.other = { $modality } · 분석 중…

journal.window.transcripts.analysis.analyzing.screen = 화면 · 분석 중…

journal.window.transcripts.analysis.failed.audio = 오디오 · 분석 실패

journal.window.transcripts.analysis.failed.image = 사진 · 분석 실패

journal.window.transcripts.analysis.failed.other = { $modality } · 분석 실패

journal.window.transcripts.analysis.failed.screen = 화면 · 분석 실패

journal.window.transcripts.analysis.pending.audio = 오디오 · 분석 대기 중

journal.window.transcripts.analysis.pending.image = 사진 · 분석 대기 중

journal.window.transcripts.analysis.pending.other = { $modality } · 분석 대기 중

journal.window.transcripts.analysis.pending.screen = 화면 · 분석 대기 중

journal.window.transcripts.analysis.request.failed = 분석 요청 실패

journal.window.transcripts.analysis.state.analyzing = 분석 중

journal.window.transcripts.analysis.state.empty.image = 찾은 사진 세부 정보 없음

journal.window.transcripts.analysis.state.empty.no.audio = 빈 녹음 파일 · 찾은 오디오 없음

journal.window.transcripts.analysis.state.empty.no.frames = 빈 화면 미디어 · 찾은 화면 이미지 없음

journal.window.transcripts.analysis.state.empty.no.speech = 음성 없음

journal.window.transcripts.analysis.state.empty.other = 찾은 항목 없음

journal.window.transcripts.analysis.state.empty.screen = 설명할 내용 없음

journal.window.transcripts.analysis.state.failed.audio = 이 녹음 파일을 전사하지 못했습니다

journal.window.transcripts.analysis.state.failed.final = 이 파일을 읽지 못했습니다

journal.window.transcripts.analysis.state.failed.other = 이 구간을 처리하지 못했습니다

journal.window.transcripts.analysis.state.failed.screen = 이 화면 미디어를 설명하지 못했습니다

journal.window.transcripts.analysis.state.pending = 대기 중

journal.window.transcripts.analysis.state.purged = 원본을 사용할 수 없음

journal.window.transcripts.analysis.state.waiting.language = 전사 대기 중

journal.window.transcripts.analyzing.label.label.analyzing = 분석 중…

journal.window.transcripts.attachment.sender = 보낸 사람: { $sender }

journal.window.transcripts.audio.warning.capture = 이 구간의 오디오가 불완전할 수 있습니다.{ $slot1 }{ $stage }:{ $slot2 }{ $domain }{ $slot3 }({ $code })

journal.window.transcripts.audio.warning.history = 이전의 오디오 복사 시도에 문제가 있었습니다. 가장 최근 복사는 완료되었습니다.

journal.window.transcripts.audio.warning.incomplete = 이 구간의 오디오가 불완전할 수 있습니다.

journal.window.transcripts.audio.warning.remix = 이 구간의 오디오가 불완전할 수 있습니다.{ $slot1 }{ $stage }:{ $slot2 }{ $state }

journal.window.transcripts.awaiting.thinking.label.label.awaiting.thinking = 생각 대기 중

journal.window.transcripts.body.context = 신체 정보 맥락

journal.window.transcripts.body.entries.held =
    { $entries_quantity ->
       *[other] 항목 { $entries }개 있음
    }

journal.window.transcripts.body.entry.count =
    { $entries_quantity ->
       *[other] 항목 { $entries }개
    }

journal.window.transcripts.body.full.day = 하루 전체

journal.window.transcripts.body.hidden.copy.hidden.you.hid.this.day.s.body = 이날의 신체 데이터를 직접 숨겼습니다.

journal.window.transcripts.body.hour = 시간

journal.window.transcripts.body.hour.with.data = { $hour } · { $summary }

journal.window.transcripts.body.hour.without.data = { $hour } · 신체 데이터 없음

journal.window.transcripts.body.hours.remaining =
    { $hours_quantity ->
       *[other] 그 외 { $hours }시간
    }

journal.window.transcripts.body.panel.more.count =
    { $quantity ->
       *[other] 신체 화면에 +{ $count }개
    }

journal.window.transcripts.body.section.brief = 요약

journal.window.transcripts.body.section.events = 이벤트

journal.window.transcripts.body.section.sources = 소스

journal.window.transcripts.body.sleep.count =
    { $sessions_quantity ->
       *[other] 수면 세션 { $sessions }회
    }

journal.window.transcripts.body.workout.count =
    { $workouts_quantity ->
       *[other] 운동 { $workouts }회
    }

journal.window.transcripts.browse.absent = 이날에는 이 소스의 항목이 없습니다

journal.window.transcripts.browse.after = 다음 줄

journal.window.transcripts.browse.all = 모든 소스

journal.window.transcripts.browse.at = { $time }

journal.window.transcripts.browse.back = 그날로 돌아가기

journal.window.transcripts.browse.before = 이전 줄

journal.window.transcripts.browse.body = 신체

journal.window.transcripts.browse.choose = 시각 선택

journal.window.transcripts.browse.close = 닫기

journal.window.transcripts.browse.compareerror = 이 날짜들을 비교하지 못했습니다

journal.window.transcripts.browse.day = 하루 전체

journal.window.transcripts.browse.dayerror = 이날의 내용을 불러오지 못했습니다.

journal.window.transcripts.browse.dayerror.remedy = 다시 시도하세요. 이 문제가 계속되면 도움을 받으세요.

journal.window.transcripts.browse.earlier = 이전 시간 범위

journal.window.transcripts.browse.entries = 항목

journal.window.transcripts.browse.entries.count =
    { $quantity ->
       *[other] 항목 { $count }개
    }

journal.window.transcripts.browse.entry.absent = 이 링크가 가리키는 항목은 내 저널에 없습니다.

journal.window.transcripts.browse.entry.ambiguous = 이 링크는 읽을 수 없는 항목을 가리킬 수 있어 열지 않았습니다.

journal.window.transcripts.browse.entry.error = 이 항목을 불러오지 못했습니다.

journal.window.transcripts.browse.entry.loading = 항목을 불러오는 중…

journal.window.transcripts.browse.entry.unreadable = 이 링크가 가리키는 항목을 읽지 못했습니다.

journal.window.transcripts.browse.filtered = 여기에는 이 소스의 항목이 없습니다

journal.window.transcripts.browse.four = 4시간

journal.window.transcripts.browse.future = 다음 항목: { $time }

journal.window.transcripts.browse.gap = 이 시간 범위에는 항목이 없습니다

journal.window.transcripts.browse.gap.span = { $span } 항목 없음

journal.window.transcripts.browse.gap.source = { $span } 이 소스의 항목 없음

journal.window.transcripts.browse.generated = 생성된 설명

journal.window.transcripts.browse.go = 이동

journal.window.transcripts.browse.half = 30분

journal.window.transcripts.browse.hour = 1시간

journal.window.transcripts.browse.hours = 시간별

journal.window.transcripts.browse.later = 이후 시간 범위

journal.window.transcripts.browse.line = 미리보기 { $total }줄 중 { $line }번째 줄

journal.window.transcripts.browse.list = 목록

journal.window.transcripts.browse.loading = 미리보기를 불러오는 중

journal.window.transcripts.browse.locationerror = 위치를 불러오지 못했습니다

journal.window.transcripts.browse.minute = 특정 분으로 이동

journal.window.transcripts.browse.missing = 미리보기 없음

journal.window.transcripts.browse.more = 더 보기

journal.window.transcripts.browse.nearby = 이 시간의 다른 항목

journal.window.transcripts.browse.next = 다음 항목

journal.window.transcripts.browse.none = 항목 없음

journal.window.transcripts.browse.overview = 하루 개요

journal.window.transcripts.browse.partial = { $quantity ->
       *[other] 이날의 항목 { $count }개를 읽지 못해 이날의 내용이 완전하지 않습니다. 내 저널이 있는 컴퓨터의 폴더 권한이나 디스크 접근 권한을 확인한 다음 다시 시도하세요. 이 문제가 계속되면 도움을 받으세요.
    }

journal.window.transcripts.browse.partial.heading = 이날의 내용 일부를 읽지 못했습니다.

journal.window.transcripts.browse.partial.region = 하루 내용 불완전 경고

journal.window.transcripts.browse.partial.resolved = 이날의 항목을 모두 불러왔습니다.

journal.window.transcripts.browse.past = 이전 항목: { $time }

journal.window.transcripts.browse.photos = 사진

journal.window.transcripts.browse.position = 항목 { $total }개 중 { $current }번째

journal.window.transcripts.browse.prev = 이전 항목

journal.window.transcripts.browse.previews = 미리보기

journal.window.transcripts.browse.previewserror = 미리보기를 불러오지 못했습니다

journal.window.transcripts.browse.prompt = 항목을 선택하면 여기에서 읽을 수 있습니다.

journal.window.transcripts.browse.quarter = 15분

journal.window.transcripts.browse.retry = 다시 시도

journal.window.transcripts.browse.screen = 화면 텍스트

journal.window.transcripts.browse.sources = 소스

journal.window.transcripts.browse.start.heading = 아직 아무것도 없습니다.

journal.window.transcripts.browse.start.invite = 기기에 solstone 앱을 설정하면, 앱이 내가 공유하는 내용을 받습니다. 받은 내용은 모두 내 저널에 들어갑니다.

journal.window.transcripts.browse.start.waiting = solstone 앱이 페어링되었습니다. 앱이 받은 내용은 내 저널에 들어가며, 여기에서 볼 수 있습니다.

journal.window.transcripts.browse.time = 시각으로 이동

journal.window.transcripts.browse.unknown = 알 수 없는 소스

journal.window.transcripts.browse.untimed = 시각 정보 없음

journal.window.transcripts.browse.week = 한 주 동안의 같은 시간

journal.window.transcripts.browse.window = 시간 범위

journal.window.transcripts.btn.label.failed.label.try.again = 다시 시도

journal.window.transcripts.btn.label.pending.label.analyze.now = 지금 분석

journal.window.transcripts.btn.title.audio.transcribe.this.segment.s.audio.and = 이 구간의 오디오를 전사하고 그 내용을 내 저널에 추가합니다.

journal.window.transcripts.btn.title.image.describe.this.segment.s.photos.and = 이 구간의 사진을 설명하고 그 설명을 내 저널에 추가합니다.

journal.window.transcripts.btn.title.label.process.this.segment.and.add.the = 이 구간을 처리하고 그 결과를 내 저널에 추가합니다.

journal.window.transcripts.btn.title.screen.describe.this.segment.s.screen.and = 이 구간의 화면을 설명하고 그 설명을 내 저널에 추가합니다.

journal.window.transcripts.button.label.close = 닫기

journal.window.transcripts.button.label.open.details = 세부 정보 열기

journal.window.transcripts.consent.stretch.content.kinds = 해당 항목은 { $content_kinds }입니다.

journal.window.transcripts.consent.stretch.copy.arriving.anything.still.arriving.from.a.device = 기기에서 아직 도착하고 있는 항목

journal.window.transcripts.consent.stretch.copy.audio.audio = 오디오

journal.window.transcripts.consent.stretch.copy.body.body.data = 신체 데이터

journal.window.transcripts.consent.stretch.copy.import.running.anything.from.an.import.that.s = 아직 실행 중인 가져오기의 항목

journal.window.transcripts.consent.stretch.copy.imported.things.you.imported = 가져온 항목

journal.window.transcripts.consent.stretch.copy.in.trash.any.other.segments.from.then.that = 그 시간의 다른 구간 중 영구 삭제 예정일까지 휴지통에 남는 구간

journal.window.transcripts.consent.stretch.copy.inflight.to.move.those.delete.this.stretch = 그 항목을 옮기려면, 완료된 뒤에 이 시간 범위를 다시 삭제하세요.

journal.window.transcripts.consent.stretch.copy.location.location = 위치

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and = 직접 돌보는 개체와 내 저널이 그 개체에 대해 쓴 내용(이 시간을 여전히 언급할 수 있음)

journal.window.transcripts.consent.stretch.copy.made.the.entities.you.re.tending.and.variant2 = 직접 돌보는 개체와 내 저널이 그 개체에 대해 쓴 내용(영구 삭제되지 않으며, 이 시간을 여전히 언급할 수 있음)

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from = 이 시간으로 만든 활동, 요약, 개체(이 시간을 여전히 언급할 수 있음)

journal.window.transcripts.consent.stretch.copy.madebody.activities.summaries.and.entities.made.from.variant2 = 이 시간으로 만든 활동, 요약, 개체(영구 삭제되지 않으며, 이 시간을 여전히 언급할 수 있음)

journal.window.transcripts.consent.stretch.copy.madechanges.activities.made.from.it.drop.it = 이 시간으로 만든 활동에서는 지금 그 참조가 삭제되고, 해당 날짜와 주의 정리 글은 검색에서 빠집니다. 그런 다음 내 저널이 남은 내용으로, 선택한 생각 방식을 써서 정리 글을 다시 작성합니다. 감지된 개체에서도 그 참조가 삭제되고, 여기서 나온 목소리 샘플은 아는 목소리에서 빠집니다.

journal.window.transcripts.consent.stretch.copy.memories.memories.your.agents.saved.about.that = 그 시간에 대해 내 에이전트가 저장한 기억

journal.window.transcripts.consent.stretch.copy.other.other.things.in.your.journal = 내 저널의 다른 항목

journal.window.transcripts.consent.stretch.copy.processing.anything.your.journal.is.still.working = 내 저널이 아직 처리하고 있는 항목

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now = 모두 지금 내 저널에서 사라지며 복원할 수 없습니다.

journal.window.transcripts.consent.stretch.copy.reach.it.all.leaves.your.journal.now.variant2 = 모두 지금 내 저널에서 휴지통으로 이동해 하나의 항목으로 대기한 뒤 영구 삭제됩니다. 그전까지 복원할 수 있습니다.

journal.window.transcripts.consent.stretch.copy.screen.screen = 화면

journal.window.transcripts.consent.stretch.copy.stayslead.these.stay.in.your.journal = 다음 항목은 내 저널에 남습니다:

journal.window.transcripts.consent.stretch.copy.title.delete.a.stretch.of.time = 시간 범위를 삭제하시겠습니까?

journal.window.transcripts.consent.stretch.copy.title.erase.this.stretch.of.time.now = 이 시간 범위를 지금 영구 삭제하시겠습니까?

journal.window.transcripts.consent.stretch.copy.whole.day.whole.day.body.data.like.a = 이 시간이 하루 전체를 포함하지 않는 날의 하루 단위 신체 데이터(예: 그날의 수면 점수나 준비도 점수)

journal.window.transcripts.consent.stretch.erase.range = 내 저널에서 { $start_time }부터 { $end_time }까지의 모든 항목을 영구 삭제합니다.

journal.window.transcripts.consent.stretch.journal.zone = 시각은 내 저널의 시간대({ $journal_zone })를 따릅니다.

journal.window.transcripts.consent.stretch.move.range = 내 저널에서 { $start_time }부터 { $end_time }까지의 모든 항목을 옮깁니다.

journal.window.transcripts.consent.trash.copy.analysis.analysis.stored.with.it = 함께 저장된 분석

journal.window.transcripts.consent.trash.copy.audio.audio = 오디오

journal.window.transcripts.consent.trash.copy.conversation.conversation = 대화

journal.window.transcripts.consent.trash.copy.erase.if.it.s.the.last.segment = 이 구간이 그 가져오기의 마지막 구간이면, 가져오기와 가져오기에 보관된 파일, 휴지통에 있는 그 가져오기의 구간도 함께 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.erase.if.these.include.the.last.segments = 이 구간들에 어떤 가져오기의 마지막 구간이 포함되어 있으면, 그 가져오기와 가져오기에 보관된 파일, 휴지통에 있는 그 가져오기의 구간도 함께 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.erasefound.detected.entities.drop.them.too.and = 감지된 개체에서도 이 구간들의 참조가 삭제되고, 여기서 나온 목소리 샘플은 아는 목소리에서 빠집니다. 직접 돌보는 개체는 영구 삭제되지 않으며, 내 저널이 그 개체에 대해 쓴 내용은 여전히 이 구간들을 언급할 수 있습니다.

journal.window.transcripts.consent.trash.copy.eraselead.this.erases.each.segment.s.own = 각 구간에 속한 다음 항목을 영구 삭제합니다:

journal.window.transcripts.consent.trash.copy.erasenow.erase.now = 지금 영구 삭제

journal.window.transcripts.consent.trash.copy.erasereach.they.leave.your.journal.now.and = 이 구간들은 지금 내 저널에서 사라지며 복원할 수 없습니다.

journal.window.transcripts.consent.trash.copy.erasestays.activities.made.from.them.drop.them = 이 구간들로 만든 활동에서는 지금 그 참조가 삭제되고, 해당 날짜와 주의 정리 글은 검색에서 빠집니다. 그런 다음 내 저널이 남은 내용으로, 선택한 생각 방식을 써서 정리 글을 다시 작성합니다.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and = 감지된 개체에서도 이 구간의 참조가 삭제되고, 여기서 나온 목소리 샘플은 아는 목소리에서 빠집니다. 직접 돌보는 개체는 남으며, 내 저널이 그 개체에 대해 쓴 내용은 여전히 이 구간을 언급할 수 있습니다.

journal.window.transcripts.consent.trash.copy.found.detected.entities.drop.it.too.and.variant2 = 감지된 개체에서도 이 구간의 참조가 삭제되고, 여기서 나온 목소리 샘플은 아는 목소리에서 빠집니다. 직접 돌보는 개체는 영구 삭제되지 않으며, 내 저널이 그 개체에 대해 쓴 내용은 여전히 이 구간을 언급할 수 있습니다.

journal.window.transcripts.consent.trash.copy.imported.content = 가져온 내용

journal.window.transcripts.consent.trash.copy.lead.this.erases.the.segment.s.own = 이 구간에 속한 다음 항목을 영구 삭제합니다:

journal.window.transcripts.consent.trash.copy.lead.this.moves.the.segment.s.own = 이 구간에 속한 다음 항목을 옮깁니다:

journal.window.transcripts.consent.trash.copy.location.location = 위치

journal.window.transcripts.consent.trash.copy.many.the.files.its.import.kept.stay = 이 구간의 가져오기에 보관된 파일들은 내 저널에 남습니다. 그 파일을 바탕으로 하는 다른 구간이 여전히 있기 때문입니다. 그 파일들을 제거하려면 가져오기를 삭제하세요.

journal.window.transcripts.consent.trash.copy.manyone.other.segment.from.those.imports.in = 휴지통에 있는 그 가져오기들의 다른 구간 1개도 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.messages.message = 메시지

journal.window.transcripts.consent.trash.copy.messages.messages = 메시지

journal.window.transcripts.consent.trash.copy.move.if.it.s.the.last.segment = 이 구간이 그 가져오기의 마지막 구간이면, 가져오기와 가져오기에 보관된 파일도 함께 휴지통으로 이동합니다.

journal.window.transcripts.consent.trash.copy.move.if.these.include.the.last.segments = 이 구간들에 어떤 가져오기의 마지막 구간이 포함되어 있으면, 그 가져오기와 가져오기에 보관된 파일도 함께 휴지통으로 이동합니다.

journal.window.transcripts.consent.trash.copy.movefound.detected.entities.drop.them.too.and = 감지된 개체에서도 이 구간들의 참조가 삭제되고, 여기서 나온 목소리 샘플은 아는 목소리에서 빠집니다. 직접 돌보는 개체는 남으며, 내 저널이 그 개체에 대해 쓴 내용은 여전히 이 구간들을 언급할 수 있습니다.

journal.window.transcripts.consent.trash.copy.movelead.this.moves.each.segment.s.own = 각 구간에 속한 다음 항목을 옮깁니다:

journal.window.transcripts.consent.trash.copy.movereach.they.leave.your.journal.now.and = 이 구간들은 지금 내 저널에서 휴지통으로 이동해 대기한 뒤 영구 삭제됩니다. 그전까지 각각 복원할 수 있습니다.

journal.window.transcripts.consent.trash.copy.movestays.activities.made.from.them.drop.them = 이 구간들로 만든 활동에서는 지금 그 참조가 삭제되고, 해당 날짜와 주의 정리 글은 검색에서 빠집니다. 그런 다음 내 저널이 남은 내용으로, 선택한 생각 방식을 써서 정리 글을 다시 작성합니다.

journal.window.transcripts.consent.trash.copy.movetotrash.move.to.trash = 휴지통으로 옮기기

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from = 이 구간은 그 가져오기의 마지막 구간이므로, 가져오기 기록의 해당 행도 함께 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.none.it.s.the.last.segment.from.variant2 = 이 구간은 그 가져오기의 마지막 구간이므로, 가져오기 기록의 해당 행도 함께 휴지통으로 이동합니다.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from = 이 구간은 그 가져오기의 마지막 구간이므로, 보관된 파일과 가져오기 기록의 해당 행도 함께 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.one.it.s.the.last.segment.from.variant2 = 이 구간은 그 가져오기의 마지막 구간이므로, 보관된 파일과 가져오기 기록의 해당 행도 함께 휴지통으로 이동합니다.

journal.window.transcripts.consent.trash.copy.one.the.file.import.kept.stays.in = 가져오기 1건에 보관된 파일은 내 저널에 남습니다. 그 파일을 바탕으로 하는 다른 구간이 여전히 있기 때문입니다. 그 파일을 제거하려면 가져오기 화면에서 해당 가져오기를 삭제하세요.

journal.window.transcripts.consent.trash.copy.one.the.file.it.came.from.stays = 이 구간의 원본 파일은 내 저널에 남습니다. 그 파일을 바탕으로 하는 다른 구간이 여전히 있기 때문입니다. 그 파일을 제거하려면 가져오기를 삭제하세요.

journal.window.transcripts.consent.trash.copy.one.the.import.s.other.segment.in = 휴지통에 있는 그 가져오기의 다른 구간도 함께 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the = 가져오기 1건의 마지막 구간이 포함되어 있으므로, 보관된 파일과 가져오기 기록의 해당 행도 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.one.this.includes.the.last.of.the.variant2 = 가져오기 1건의 마지막 구간이 포함되어 있으므로, 보관된 파일과 가져오기 기록의 해당 행도 휴지통으로 이동합니다.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the = 가져오기 1건의 마지막 구간이 포함되어 있으므로, 가져오기 기록의 해당 행도 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.onenone.this.includes.the.last.of.the.variant2 = 가져오기 1건의 마지막 구간이 포함되어 있으므로, 가져오기 기록의 해당 행도 휴지통으로 이동합니다.

journal.window.transcripts.consent.trash.copy.oneone.other.segment.from.that.import.in = 휴지통에 있는 그 가져오기의 다른 구간 1개도 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.openimport.open.the.import = 가져오기 열기

journal.window.transcripts.consent.trash.copy.photo.photo = 사진

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and = 이 구간은 지금 내 저널에서 사라지며 복원할 수 없습니다.

journal.window.transcripts.consent.trash.copy.reach.it.leaves.your.journal.now.and.variant2 = 이 구간은 지금 내 저널에서 휴지통으로 이동해 대기한 뒤 영구 삭제됩니다. 그전까지 복원할 수 있습니다.

journal.window.transcripts.consent.trash.copy.screen.screen.frames = 화면 이미지

journal.window.transcripts.consent.trash.copy.screenshot.screenshot = 스크린샷

journal.window.transcripts.consent.trash.copy.stays.activities.made.from.it.drop.it = 이 구간으로 만든 활동에서는 지금 그 참조가 삭제되고, 해당 날짜와 주의 정리 글은 검색에서 빠집니다. 그런 다음 내 저널이 남은 내용으로, 선택한 생각 방식을 써서 정리 글을 다시 작성합니다.

journal.window.transcripts.consent.trash.copy.title.delete.segment = 구간을 삭제하시겠습니까?

journal.window.transcripts.consent.trash.copy.title.erase.this.segment.now = 이 구간을 지금 영구 삭제하시겠습니까?

journal.window.transcripts.consent.trash.copy.transcript.transcript = 전사문

journal.window.transcripts.consent.trash.copy.unknown.any.file.its.import.kept.stays = 이 구간의 가져오기에 보관된 파일이 있으면 내 저널에 남습니다. 그 파일을 바탕으로 하는 다른 구간이 여전히 있기 때문입니다. 그 파일을 제거하려면 가져오기를 삭제하세요.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from = 이 구간은 그 가져오기의 마지막 구간이므로, 보관된 파일이 있으면 그 파일과 가져오기 기록의 해당 행도 함께 영구 삭제됩니다.

journal.window.transcripts.consent.trash.copy.unknown.it.s.the.last.segment.from.variant2 = 이 구간은 그 가져오기의 마지막 구간이므로, 보관된 파일이 있으면 그 파일과 가져오기 기록의 해당 행도 함께 휴지통으로 이동합니다.

journal.window.transcripts.consent.trash.import.erase.files.count =
    { $retained_files_quantity ->
       *[other] 이 구간은 그 가져오기의 마지막 구간이므로, 보관된 파일 { $retained_files }개와 가져오기 기록의 해당 행도 함께 영구 삭제됩니다.
    }

journal.window.transcripts.consent.trash.import.erase.named = 이 구간은 { $import_name } 가져오기의 마지막 구간이므로, 그 파일과 가져오기 기록의 해당 행도 함께 영구 삭제됩니다.

journal.window.transcripts.consent.trash.import.move.files.count =
    { $retained_files_quantity ->
       *[other] 이 구간은 그 가져오기의 마지막 구간이므로, 보관된 파일 { $retained_files }개와 가져오기 기록의 해당 행도 함께 휴지통으로 이동합니다.
    }

journal.window.transcripts.consent.trash.import.move.named = 이 구간은 { $import_name } 가져오기의 마지막 구간이므로, 그 파일과 가져오기 기록의 해당 행도 함께 휴지통으로 이동합니다.

journal.window.transcripts.consent.trash.import.pending.count =
    { $waiting_segments_quantity ->
       *[other] 휴지통에 있는 그 가져오기의 다른 구간 { $waiting_segments }개도 함께 영구 삭제됩니다.
    }

journal.window.transcripts.consent.trash.import.set.erase.named = { $import_name } 가져오기의 마지막 구간이 포함되어 있으므로, 그 파일과 가져오기 기록의 해당 행도 영구 삭제됩니다.

journal.window.transcripts.consent.trash.import.set.move.named = { $import_name } 가져오기의 마지막 구간이 포함되어 있으므로, 그 파일과 가져오기 기록의 해당 행도 휴지통으로 이동합니다.

journal.window.transcripts.consent.trash.import.set.pending.count =
    { $waiting_segments_quantity ->
       *[other] 휴지통에 있는 그 가져오기의 다른 구간 { $waiting_segments }개도 영구 삭제됩니다.
    }

journal.window.transcripts.consent.trash.import.stay.named = 이 구간의 원본인 { $import_name } 파일은 내 저널에 남습니다. 그 파일을 바탕으로 하는 다른 구간이 여전히 있기 때문입니다. 그 파일을 제거하려면 가져오기를 삭제하세요.

journal.window.transcripts.consent.trash.imports.set.erase.count =
    { $imports_quantity ->
       *[other] 가져오기 { $imports }건의 마지막 구간이 포함되어 있으므로, 보관된 파일과 가져오기 기록의 해당 행도 영구 삭제됩니다.
    }

journal.window.transcripts.consent.trash.imports.set.erase.without.files.count =
    { $imports_quantity ->
       *[other] 가져오기 { $imports }건의 마지막 구간이 포함되어 있으므로, 가져오기 기록의 해당 행도 영구 삭제됩니다.
    }

journal.window.transcripts.consent.trash.imports.set.move.count =
    { $imports_quantity ->
       *[other] 가져오기 { $imports }건의 마지막 구간이 포함되어 있으므로, 보관된 파일과 가져오기 기록의 해당 행도 휴지통으로 이동합니다.
    }

journal.window.transcripts.consent.trash.imports.set.move.without.files.count =
    { $imports_quantity ->
       *[other] 가져오기 { $imports }건의 마지막 구간이 포함되어 있으므로, 가져오기 기록의 해당 행도 휴지통으로 이동합니다.
    }

journal.window.transcripts.consent.trash.imports.set.pending.count =
    { $waiting_segments_quantity ->
       *[other] 휴지통에 있는 그 가져오기들의 다른 구간 { $waiting_segments }개도 영구 삭제됩니다.
    }

journal.window.transcripts.consent.trash.imports.stay.count =
    { $imports_quantity ->
       *[other] 가져오기 { $imports }건에 보관된 파일은 내 저널에 남습니다. 그 파일을 바탕으로 하는 다른 구간이 여전히 있기 때문입니다. 파일을 제거하려면 가져오기 화면에서 해당 가져오기를 삭제하세요.
    }

journal.window.transcripts.consent.trash.imports.stay.named = { $import_name } 파일은 내 저널에 남습니다. 그 파일을 바탕으로 하는 다른 구간이 여전히 있기 때문입니다. 그 파일을 제거하려면 가져오기 화면에서 해당 가져오기를 삭제하세요.

journal.window.transcripts.consent.trash.media.size = 현재 원본 미디어 크기: { $media_size }

journal.window.transcripts.consent.trash.photo.library.stays = 사진 보관함에서는 아무것도 바뀌지 않습니다. 삭제한 사진은 이후 동기화에서 다시 들어오지 않습니다.

journal.window.transcripts.consent.trash.selection.erase.title =
    { $segments_quantity ->
       *[other] 구간 { $segments }개를 지금 영구 삭제하시겠습니까?
    }

journal.window.transcripts.consent.trash.selection.more =
    { $segments_quantity ->
       *[other] 그 외 { $segments }개
    }

journal.window.transcripts.consent.trash.selection.move.title =
    { $segments_quantity ->
       *[other] 구간 { $segments }개를 삭제하시겠습니까?
    }

journal.window.transcripts.conversation.reason.insufficient.evidence = 이 대화의 원본 파일을 보아도 말한 것인지 쓴 것인지 알 수 없습니다.

journal.window.transcripts.conversation.reason.origin.unknown = 이 대화가 어느 파일에서 왔는지 내 저널은 알 수 없습니다.

journal.window.transcripts.conversation.reason.original.missing = 이 대화의 원본 파일이 내 저널에 없습니다.

journal.window.transcripts.conversation.unresolved = 이 대화가 말한 것인지 쓴 것인지 내 저널은 알 수 없습니다.

journal.window.transcripts.conversation.why = 이유

journal.window.transcripts.damaged.body.kept =
    { $valid_quantity ->
       *[other] { $damaged_quantity ->
           *[other] 내 저널이 유효한 { $valid }줄을 보관했습니다. 손상된 줄은 불러오지 않았습니다.
        }
    }

journal.window.transcripts.damaged.body.kept.tail =
    { $valid_quantity ->
       *[other] { $damaged_quantity ->
           *[other] 내 저널이 유효한 { $valid }줄을 보관했습니다. 끝부분의 손상된 줄은 불러오지 않았습니다.
        }
    }

journal.window.transcripts.damaged.body.none =
    { $damaged_quantity ->
       *[other] 손상된 줄은 불러오지 않았습니다.
    }

journal.window.transcripts.damaged.body.none.tail =
    { $damaged_quantity ->
       *[other] 끝부분의 손상된 줄은 불러오지 않았습니다.
    }

journal.window.transcripts.damaged.details.row =
    { $damaged_quantity ->
       *[other] { $valid_quantity ->
           *[other] { $file } · 손상된 { $damaged }줄 · 보관된 유효한 { $valid }줄
        }
    }

journal.window.transcripts.damaged.details.row.tail =
    { $damaged_quantity ->
       *[other] { $valid_quantity ->
           *[other] { $file } · 끝부분의 손상된 { $damaged }줄 · 보관된 유효한 { $valid }줄
        }
    }

journal.window.transcripts.damaged.details.trigger = 기술 세부 정보

journal.window.transcripts.damaged.headline =
    { $damaged_quantity ->
       *[other] 손상된 { $damaged }줄을 읽지 못했습니다
    }

journal.window.transcripts.damaged.set.aside.action =
    { $damaged_quantity ->
       *[other] 손상된 줄 따로 두기
    }

journal.window.transcripts.damaged.set.aside.busy = 따로 두는 중…

journal.window.transcripts.damaged.set.aside.confirm.action = 따로 두기

journal.window.transcripts.damaged.set.aside.confirm.body =
    { $damaged_quantity ->
       *[other] 내 저널이 손상된 줄을 같은 폴더의 딸린 파일로 옮기고 유효한 줄은 모두 보관합니다. 아무것도 삭제되지 않습니다.
    }

journal.window.transcripts.damaged.set.aside.confirm.title =
    { $damaged_quantity ->
       *[other] 손상된 { $damaged }줄을 따로 두시겠습니까?
    }

journal.window.transcripts.damaged.set.aside.failed = 따로 두지 못했습니다. 다시 시도하세요.

journal.window.transcripts.date.last.weekday = 지난{ $slot1 }{ $weekday }

journal.window.transcripts.date.narrow.friday = 금

journal.window.transcripts.date.narrow.monday = 월

journal.window.transcripts.date.narrow.saturday = 토

journal.window.transcripts.date.narrow.sunday = 일

journal.window.transcripts.date.narrow.thursday = 목

journal.window.transcripts.date.narrow.tuesday = 화

journal.window.transcripts.date.narrow.wednesday = 수

journal.window.transcripts.date.next.week = 다음 주

journal.window.transcripts.date.previous.week = 이전 주

journal.window.transcripts.date.today = 오늘

journal.window.transcripts.date.today.narrow = 오늘

journal.window.transcripts.date.years = 연도

journal.window.transcripts.date.yesterday = 어제

journal.window.transcripts.day.latest = { $device } 최신 항목: { $time }

journal.window.transcripts.day.load.error.status = 이날의 데이터를 불러오지 못했습니다:{ $slot1 }{ $status }

journal.window.transcripts.day.load.retry = 다시 시도

journal.window.transcripts.desktop.active = 컴퓨터 사용 중

journal.window.transcripts.desktop.idle = 컴퓨터 활동 없음

journal.window.transcripts.desktop.locked = 컴퓨터 잠김

journal.window.transcripts.desktop.terminal = 터미널

journal.window.transcripts.desktop.unavailable = 일부 데스크톱 활동을 읽지 못했습니다

journal.window.transcripts.disclosure.label.recent.raw.signal.rows = 최근 원본 신호 행

journal.window.transcripts.entries.quantity =
    { $items_quantity ->
       *[other] 전사문 항목 { $items }개
    }

journal.window.transcripts.entries.show.remaining =
    { $remaining_quantity ->
       *[other] 이 블록의 나머지 보기({ $remaining }개 더) →
    }

journal.window.transcripts.entries.shown =
    { $shown_quantity ->
       *[other] { $total_quantity ->
           *[other] 전사문 항목 { $total }개 중 { $shown }개 표시됨
        }
    }

journal.window.transcripts.entry.play.from.time = { $time }부터 재생

journal.window.transcripts.entry.possible.name = (후보 이름: { $entity_name })

journal.window.transcripts.field.label.segments.in.this.range = 이 범위의 구간

journal.window.transcripts.folder.activity.heading = 폴더 활동

journal.window.transcripts.folder.delete.part = 폴더 활동

journal.window.transcripts.folder.delete.reassurance = 폴더에서는 아무것도 바뀌지 않습니다.

journal.window.transcripts.folder.details.only = 세부 정보만

journal.window.transcripts.folder.origin = { $domain }에서

journal.window.transcripts.folder.rail.label = 폴더

journal.window.transcripts.folder.revision = 수정본

journal.window.transcripts.folder.summary.all.content = 파일 { $count }개 · 모두 내용 있음

journal.window.transcripts.folder.summary.all.details = 파일 { $count }개 · 세부 정보만

journal.window.transcripts.folder.summary.mixed = 파일 { $count }개 · 내용 있음 { $content }개 · 세부 정보만 { $details }개

journal.window.transcripts.folder.summary.one.content = 파일 1개 · 내용 있음

journal.window.transcripts.folder.summary.one.details = 파일 1개 · 세부 정보만

journal.window.transcripts.folder.verb.added = 추가됨

journal.window.transcripts.folder.verb.edited = 편집됨

journal.window.transcripts.folder.verb.removed = 제거됨

journal.window.transcripts.folder.verb.renamed = 이름 변경됨

journal.window.transcripts.folder.verb.revised = 수정됨

journal.window.transcripts.glow.audio.clip.at = 음성 클립 · { $time }

journal.window.transcripts.glow.audio.expired = 원본 오디오를 사용할 수 없습니다

journal.window.transcripts.glow.delete.erase.learning.note.both = 이 glow를 영구 삭제하면, 내 저널이 이 glow로 내 목소리와 얼굴에 대해 학습한 내용도 제거됩니다.

journal.window.transcripts.glow.delete.erase.learning.note.face = 이 glow를 영구 삭제하면, 내 저널이 이 glow로 내 얼굴에 대해 학습한 내용도 제거됩니다.

journal.window.transcripts.glow.delete.erase.learning.note.voice = 이 glow를 영구 삭제하면, 내 저널이 이 glow로 내 목소리에 대해 학습한 내용도 제거됩니다.

journal.window.transcripts.glow.delete.erase.title = 이 glow 지금 영구 삭제

journal.window.transcripts.glow.delete.learning.note.both = 이 glow를 휴지통으로 옮기면, 내 저널이 이 glow로 내 목소리와 얼굴에 대해 학습한 내용도 제거됩니다. glow를 복원하면 모두 되돌아옵니다.

journal.window.transcripts.glow.delete.learning.note.face = 이 glow를 휴지통으로 옮기면, 내 저널이 이 glow로 내 얼굴에 대해 학습한 내용도 제거됩니다. glow를 복원하면 모두 되돌아옵니다.

journal.window.transcripts.glow.delete.learning.note.voice = 이 glow를 휴지통으로 옮기면, 내 저널이 이 glow로 내 목소리에 대해 학습한 내용도 제거됩니다. glow를 복원하면 모두 되돌아옵니다.

journal.window.transcripts.glow.delete.part.frames = 카메라 이미지

journal.window.transcripts.glow.delete.part.tapped = 탭으로 남긴 메모

journal.window.transcripts.glow.delete.part.typed = 입력한 글

journal.window.transcripts.glow.delete.title = glow 삭제

journal.window.transcripts.glow.frame.empty = 이 이미지에 대해 설명된 세부 정보 없음

journal.window.transcripts.glow.frame.failed = 이 카메라 이미지를 설명하지 못했습니다

journal.window.transcripts.glow.frame.front = 전면 카메라

journal.window.transcripts.glow.frame.group =
    { $frames_quantity ->
       *[other] { $lens } · 이미지 { $frames }장
    }

journal.window.transcripts.glow.frame.group.both =
    { $frames_quantity ->
       *[other] 전면 및 후면 카메라 · 이미지 { $frames }장
    }

journal.window.transcripts.glow.frame.pending = 카메라 이미지가 아직 설명되지 않음

journal.window.transcripts.glow.frame.rear = 후면 카메라

journal.window.transcripts.glow.frame.viewer.label = 카메라 이미지 뷰어

journal.window.transcripts.glow.frames.expired =
    { $frames_quantity ->
       *[other] 원본 카메라 이미지를 사용할 수 없습니다
    }

journal.window.transcripts.glow.heading = glow · { $device }

journal.window.transcripts.glow.label = glow

journal.window.transcripts.glow.speaker.you = 나

journal.window.transcripts.glow.tab.frames = 카메라 이미지

journal.window.transcripts.glow.tapped.label = 탭으로 남김

journal.window.transcripts.glow.typed.label = 입력함

journal.window.transcripts.glow.voice.empty = 이 클립에 음성 없음

journal.window.transcripts.glow.voice.failed = 이 클립을 전사하지 못했습니다

journal.window.transcripts.glow.voice.pending = 음성 클립이 아직 전사되지 않음

journal.window.transcripts.granola.copy.attendees.attendees = 참석자

journal.window.transcripts.granola.copy.calendar.calendar.event = 캘린더 일정

journal.window.transcripts.granola.copy.heading.granola.s.notes.on.this.meeting = 이 회의에 대한 { $slot1 }의 메모

journal.window.transcripts.granola.copy.notranscript.granola.has.no.transcript.for.this = { $slot1 }에 이 회의의 전사문이 없습니다.

journal.window.transcripts.granola.copy.open.open.in.granola = { $slot1 }에서 열기

journal.window.transcripts.granola.copy.privatenotes.your.notes = 내 메모

journal.window.transcripts.granola.copy.speakerassistive.as.granola.labelled.the.speaker = { $slot1 }에서 붙인 화자 이름표

journal.window.transcripts.granola.copy.summary.summary = 요약

journal.window.transcripts.kind.audio.and.screen = 오디오와 화면

journal.window.transcripts.kind.audio.plus.screen = 오디오 + 화면

journal.window.transcripts.kind.desktop.activity = 데스크톱 활동

journal.window.transcripts.kind.location = 위치

journal.window.transcripts.kind.pages = 페이지

journal.window.transcripts.kind.photos = 사진

journal.window.transcripts.legend.failed = 처리하지 못함

journal.window.transcripts.link.label.open.full.body.day = 신체 화면에서 하루 전체 열기

journal.window.transcripts.link.label.open.in.map = 지도에서 열기

journal.window.transcripts.location.only.readings =
    { $readings_quantity ->
       *[other] 이 구간에는 위치만 있습니다: 위치 지점 { $readings }개.
    }

journal.window.transcripts.location.show.count =
    { $segments_quantity ->
       *[other] 위치 구간 { $segments }개 보기
    }

journal.window.transcripts.media.audio.duration = 구간 오디오 ·{ $slot1 }{ $duration }

journal.window.transcripts.media.audio.format.unsupported = 지원되지 않는 형식

journal.window.transcripts.media.audio.label = 구간 오디오

journal.window.transcripts.media.frame.count =
    { $frames_quantity ->
       *[other] 이미지 { $frames }장
    }

journal.window.transcripts.media.frames.decoding =
    { $decoded_quantity ->
       *[other] { $total_quantity ->
           *[other] 키 프레임 디코딩 중: { $decoded }/{ $total }({ $percent }%)…
        }
    }

journal.window.transcripts.media.original.audio = 이 구간의 원본 오디오

journal.window.transcripts.media.original.audio.waiting = 이 구간의 원본 오디오가 휴지통에 있습니다

journal.window.transcripts.media.original.screen = 이 구간의 원본 화면 미디어

journal.window.transcripts.media.original.screen.waiting = 이 구간의 원본 화면 미디어가 휴지통에 있습니다

journal.window.transcripts.media.pending.duration = 길이{ $slot1 }{ $value }

journal.window.transcripts.media.pending.raw.media = 원본 미디어{ $slot1 }{ $value }

journal.window.transcripts.media.removal.import = 가져올 때 녹음 파일이 보관되지 않았습니다

journal.window.transcripts.media.removal.missing.unrecorded.audio = 이 구간의 원본 오디오가 없으며, 삭제 기록도 없습니다.

journal.window.transcripts.media.removal.missing.unrecorded.screen = 이 구간의 원본 화면 미디어가 없으며, 삭제 기록도 없습니다.

journal.window.transcripts.media.removal.offload = { $what }:{ $slot1 }백업에 복사된 뒤{ $slot2 }직접 삭제함

journal.window.transcripts.media.removal.owner = { $what }:{ $slot1 }직접 삭제함

journal.window.transcripts.media.removal.owner.voice = { $what }:{ $slot1 }내 말을 저장한 뒤{ $slot2 }내 저널이 삭제함

journal.window.transcripts.media.removal.policy = { $what }:{ $slot1 }보존 설정에서 표시된 뒤{ $slot2 }직접 삭제함

journal.window.transcripts.media.removal.unavailable = { $what }:{ $slot1 }더 이상 내 저널에 없음

journal.window.transcripts.media.screen.activity = 화면 활동

journal.window.transcripts.media.screen.image = 화면 이미지

journal.window.transcripts.media.size.audio = 오디오{ $slot1 }{ $size }

journal.window.transcripts.media.size.photo = 사진{ $slot1 }{ $size }

journal.window.transcripts.media.size.screen = 화면{ $slot1 }{ $size }

journal.window.transcripts.media.trash.copy.desc.you.can.recover.it.there.until = 영구 삭제되기 전까지 휴지통에서 복원할 수 있습니다.

journal.window.transcripts.media.trash.copy.link.open.trash = 휴지통 열기

journal.window.transcripts.media.video.error.code = 코드{ $slot1 }{ $code }

journal.window.transcripts.message.assistant = 어시스턴트

journal.window.transcripts.message.attached = 첨부 파일: { $name }

journal.window.transcripts.message.cc.only = 참조: { $cc }

journal.window.transcripts.message.forwarded.from = 전달된 메시지, 원래 보낸 사람: { $author }

journal.window.transcripts.message.forwarded.heading = 전달된 메시지

journal.window.transcripts.message.open.document = 문서 열기

journal.window.transcripts.message.possible.quote = 인용된 내용일 수 있음

journal.window.transcripts.message.reply.to = 답장 대상: { $author } · { $date }

journal.window.transcripts.message.reply.to.undated = 답장 대상: { $author }

journal.window.transcripts.message.show.from.start = 처음부터 표시

journal.window.transcripts.message.to = 받는 사람: { $recipients }

journal.window.transcripts.message.to.cc = 받는 사람: { $recipients } · 참조: { $cc }

journal.window.transcripts.message.to.everyone = 받는 사람: 모두

journal.window.transcripts.message.to.only = { $recipient }에게만

journal.window.transcripts.message.truncated = 이 메시지의 나머지는 보관되지 않았습니다.

journal.window.transcripts.message.truncated.chars =
    { $chars_quantity ->
       *[other] 이 메시지의 나머지는 보관되지 않았습니다({ $chars }자 잘림).
    }

journal.window.transcripts.message.unknown = 알 수 없음

journal.window.transcripts.message.words.before =
    { $words_quantity ->
       *[other] 이 대목 앞의 단어 { $words }개
    }

journal.window.transcripts.message.you = 나

journal.window.transcripts.moment.nav.label = 이 시간의 항목

journal.window.transcripts.moment.nav.position = { $total }개 중 { $current }번째

journal.window.transcripts.moment.stack.accessible = { $summary }, { $details }

journal.window.transcripts.moment.stack.items =
    { $count_quantity ->
       *[other] 항목 { $count }개
    }

journal.window.transcripts.moment.stack.photos =
    { $count_quantity ->
       *[other] 사진 { $count }장
    }

journal.window.transcripts.moment.stack.screenshots =
    { $count_quantity ->
       *[other] 스크린샷 { $count }장
    }

journal.window.transcripts.notice.age.days = { $count }일

journal.window.transcripts.notice.age.hours = { $count }시간

journal.window.transcripts.notice.age.minutes = { $count }분

journal.window.transcripts.option.label.choose.a.segment = 구간 선택

journal.window.transcripts.owner.desc.no.observations.were.found.for.this = 이날 찾은 관찰값이 없습니다

journal.window.transcripts.owner.desc.now.pick.a.block.in.the = 이제 세부 열에서 블록을 선택해 읽으세요

journal.window.transcripts.owner.desc.pick.part.of.the.day.on = 왼쪽에서 하루의 일부를 고른 다음, 세부 열에서 블록을 선택해 읽으세요

journal.window.transcripts.owner.desc.reload.to.try.again = 다시 시도하려면 새로 고치세요.

journal.window.transcripts.owner.desc.something.went.wrong.decoding.the.screen = 화면 데이터를 디코딩하는 중 문제가 발생했습니다. 구간을 다시 선택해 보세요.

journal.window.transcripts.owner.desc.something.went.wrong.loading.the.transcript = 전사문을 불러오는 중 문제가 발생했습니다. 구간을 다시 선택하거나 페이지를 새로 고치세요.

journal.window.transcripts.owner.desc.this.segment.has.no.audio.content = 이 구간에는 오디오 내용이 없습니다

journal.window.transcripts.owner.desc.this.segment.has.no.imported.mentra = 이 구간에는 가져온 { $slot1 } 기기 상태 신호가 없습니다

journal.window.transcripts.owner.desc.this.segment.has.no.page.content = 이 구간에는 페이지 내용이 없습니다

journal.window.transcripts.owner.desc.this.segment.has.no.photos = 이 구간에는 사진이 없습니다

journal.window.transcripts.owner.desc.this.segment.has.no.screen.observations = 이 구간에는 화면 관찰값이 없습니다

journal.window.transcripts.owner.desc.this.segment.has.no.transcript.content = 이 구간에는 전사문 내용이 없습니다

journal.window.transcripts.owner.desc.try.again.in.a.moment = 잠시 후 다시 시도하세요

journal.window.transcripts.owner.heading.couldn.t.load.body.context = 신체 정보 맥락을 불러오지 못했습니다

journal.window.transcripts.owner.heading.couldn.t.load.screen.entries = 화면 항목을 불러오지 못했습니다

journal.window.transcripts.owner.heading.couldn.t.load.this.segment = 이 구간을 불러오지 못했습니다

journal.window.transcripts.owner.heading.no.audio.entries = 오디오 항목 없음

journal.window.transcripts.owner.heading.no.page.entries = 페이지 항목 없음

journal.window.transcripts.owner.heading.no.photos = 사진 없음

journal.window.transcripts.owner.heading.no.screen.entries = 화면 항목 없음

journal.window.transcripts.owner.heading.no.signal.context = 신호 맥락 없음

journal.window.transcripts.owner.heading.no.transcript.entries = 전사문 항목 없음

journal.window.transcripts.owner.heading.nothing.here = 여기에는 아무것도 없습니다

journal.window.transcripts.owner.heading.transcripts.couldn.t.be.loaded = 전사문을 불러오지 못했습니다.

journal.window.transcripts.owner.heading.your.day.at.a.glance = 한눈에 보는 하루

journal.window.transcripts.owner.status.or.action.couldn.t.copy.stream.id = 스트림 ID를 복사하지 못했습니다

journal.window.transcripts.owner.status.or.action.stream.id.copied = 스트림 ID를 복사했습니다

journal.window.transcripts.photo.copy.captionlabel.your.note = 내 메모

journal.window.transcripts.photo.copy.descriptionlabel.generated.description = 생성된 설명

journal.window.transcripts.photo.copy.label.photo = 사진

journal.window.transcripts.photo.copy.noprocessing.thinking.isn.t.set.up.yet = 생각이 아직 설정되지 않아, 이 사진은 아직 설명되지 않았습니다.

journal.window.transcripts.photo.copy.noprocessingaction.set.up.thinking = 생각 설정

journal.window.transcripts.photo.copy.pending = 이 사진은 아직 설명되지 않았습니다. 오늘 사진을 먼저 처리한 다음 이전 사진을 처리합니다.

journal.window.transcripts.photo.copy.unavailable.this.photo.couldn.t.be.described = 이 사진을 설명하지 못했습니다. 사진은 내 저널에 남습니다.

journal.window.transcripts.photo.copy.uploadfallback.no.date.in.photo.placed.at = 사진에 날짜 없음 · 가져온 시각에 배치됨

journal.window.transcripts.photo.copy.viewerlabel.photo.viewer = 사진 뷰어

journal.window.transcripts.raw.json.summary = 원본 { $json_label }, { $summary }

journal.window.transcripts.response.detail.day.not.found = 날짜를 찾지 못했습니다

journal.window.transcripts.response.detail.day.stream.and.segment.name.one = day, stream, segment 값으로 구간 하나를 지정해야 합니다

journal.window.transcripts.response.detail.failed.to.create.analysis.marker.detail = 분석 표시를 만들지 못했습니다:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.failed.to.start.analysis.detail = 분석을 시작하지 못했습니다:{ $slot1 }{ $detail }

journal.window.transcripts.response.detail.file.not.found = 파일을 찾지 못했습니다

journal.window.transcripts.response.detail.invalid.day.format = 잘못된 날짜 형식

journal.window.transcripts.response.detail.invalid.delete.body = 잘못된 삭제 요청 본문

journal.window.transcripts.response.detail.invalid.month.format = 잘못된 월 형식

journal.window.transcripts.response.detail.invalid.segment.in.the.set = 집합에 잘못된 구간이 있습니다

journal.window.transcripts.response.detail.invalid.segment.key.format = 잘못된 구간 키 형식

journal.window.transcripts.response.detail.invalid.segment.path = 잘못된 구간 경로

journal.window.transcripts.response.detail.invalid.stream.format = 잘못된 스트림 형식

journal.window.transcripts.response.detail.invalid.stretch.body = 잘못된 시간 범위 요청 본문

journal.window.transcripts.response.detail.modality.must.be.audio.screen.or = modality 값은 { $slot1 } 중 하나여야 합니다

journal.window.transcripts.response.detail.raw.media.is.no.longer.available = 원본 미디어를 더 이상 사용할 수 없습니다

journal.window.transcripts.response.detail.saying.who.said.a.line.needs = 줄을 누가 말했는지 지정하려면 소유자여야 합니다

journal.window.transcripts.response.detail.segment.directory.not.found = 구간 디렉터리를 찾지 못했습니다

journal.window.transcripts.response.detail.segment.modality.is.already.analyzed = 구간의 해당 미디어 종류는 이미 분석되었습니다

journal.window.transcripts.response.detail.segment.not.found = 구간을 찾지 못했습니다

journal.window.transcripts.response.detail.source.and.sentence.id.name.the = source 값과 { $slot1 } 값으로 줄을 지정해야 합니다

journal.window.transcripts.response.detail.speaker.is.kind.owner.kind.person = speaker 값은 다음 중 하나여야 합니다: { $slot1 }, { $slot2 } 또는 { $slot3 }

journal.window.transcripts.response.detail.the.delete.task.stopped = 삭제 작업이 중지되었습니다

journal.window.transcripts.response.detail.the.preview.task.stopped = 미리보기 작업이 중지되었습니다

journal.window.transcripts.response.detail.the.stretch.holds.no.segment = 시간 범위에 구간이 없습니다

journal.window.transcripts.response.detail.the.stretch.task.stopped = 시간 범위 작업이 중지되었습니다

journal.window.transcripts.response.detail.unregistered.media.extension = 등록되지 않은 미디어 확장자

journal.window.transcripts.response.detail.workout.not.found = 운동을 찾지 못했습니다

journal.window.transcripts.response.error.analysis.couldn.t.run.because.the = 원본 미디어를 더 이상 사용할 수 없어 분석을 실행하지 못했습니다.

journal.window.transcripts.response.error.choose.days.or.less = 31일 이하로 선택하세요.

journal.window.transcripts.response.error.nothing.from.that.time.could.go = 그 시간의 항목을 하나도 휴지통으로 옮기지 못했습니다.

journal.window.transcripts.response.error.one.of.those.values.couldn.t = 그 값 중 하나를 사용하지 못했습니다.

journal.window.transcripts.response.error.only.you.can.say.who.said = 줄을 누가 말했는지는 본인만 지정할 수 있습니다.

journal.window.transcripts.response.error.reason.nothing.was.deleted = { $reason }. 아무것도 삭제되지 않았습니다.

journal.window.transcripts.response.error.that.action.isn.t.available.in = 현재 상태에서는 그 작업을 사용할 수 없습니다.

journal.window.transcripts.response.error.that.day.couldn.t.be.used = 그 날짜를 사용하지 못했습니다.

journal.window.transcripts.response.error.that.delete.couldn.t.be.read = 삭제 요청을 읽지 못해 아무것도 삭제하지 않았습니다.

journal.window.transcripts.response.error.that.file.couldn.t.be.read = 그 파일을 읽지 못했습니다.

journal.window.transcripts.response.error.that.file.isn.t.available = 그 파일을 사용할 수 없습니다.

journal.window.transcripts.response.error.that.month.couldn.t.be.used = 그달을 사용하지 못했습니다.

journal.window.transcripts.response.error.that.path.couldn.t.be.used = 그 경로를 사용하지 못했습니다.

journal.window.transcripts.response.error.that.request.didn.t.finish = 그 요청이 끝나지 않았습니다.

journal.window.transcripts.response.error.that.segment.or.stream.couldn.t = 그 구간이나 스트림을 사용하지 못했습니다.

journal.window.transcripts.response.error.that.stretch.couldn.t.be.read = 시간 범위 요청을 읽지 못해 아무것도 삭제하지 않았습니다.

journal.window.transcripts.response.error.that.workout.isn.t.in.your = 그 운동은 내 저널에 없습니다.

journal.window.transcripts.response.error.the.end.has.to.be.after = 종료는 시작보다 늦어야 합니다.

journal.window.transcripts.response.error.who.said.that.line.couldn.t = 그 줄을 누가 말했는지 저장하지 못했습니다.

journal.window.transcripts.response.error.your.journal.couldn.t.finish.that = 내 저널이 그 삭제를 마치지 못했습니다. 새로 고침하여 확인하세요.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that = 내 저널이 휴지통으로 옮기지 못해 아무것도 삭제하지 않았습니다.

journal.window.transcripts.response.error.your.journal.couldn.t.move.that.variant2 = 내 저널이 휴지통으로 옮기지 못했습니다.

journal.window.transcripts.response.error.your.journal.couldn.t.read.what = 그 삭제로 무엇이 삭제될지 내 저널이 읽지 못했습니다.

journal.window.transcripts.response.set.member.failed = 내 저널이 휴지통으로 옮기지 못했습니다.

journal.window.transcripts.response.set.member.held = { $reason }.

journal.window.transcripts.response.set.member.missing = 그 구간은 내 저널에 없습니다.

journal.window.transcripts.screenshot.copy.j1.screenshot = 스크린샷

journal.window.transcripts.screenshot.copy.j3.the.text.in.this.screenshot.isn = 이 스크린샷의 텍스트는 아직 검색할 수 없습니다. 오늘 스크린샷을 먼저 처리한 다음 이전 스크린샷을 처리합니다.

journal.window.transcripts.screenshot.copy.j4.screenshots = 스크린샷

journal.window.transcripts.screenshot.copy.j5.screenshot = 스크린샷

journal.window.transcripts.screenshot.copy.j6.action.set.up.thinking = 생각 설정

journal.window.transcripts.screenshot.copy.j6.thinking.isn.t.set.up.yet = 생각이 아직 설정되지 않아, 이 스크린샷의 텍스트를 검색할 수 있게 만들 수 없습니다.

journal.window.transcripts.screenshot.copy.j7.the.text.in.this.screenshot.couldn = 이 스크린샷의 텍스트를 검색할 수 있게 만들지 못했습니다. 스크린샷은 내 저널에 남습니다.

journal.window.transcripts.section.heading.body.context = 신체 정보 맥락

journal.window.transcripts.section.heading.location = 위치

journal.window.transcripts.section.heading.transcripts = 전사문

journal.window.transcripts.segment.range.entries =
    { $entries_quantity ->
       *[other] { $range } · 항목 { $entries }개
    }

journal.window.transcripts.show.everything = 전체

journal.window.transcripts.show.label = 표시

journal.window.transcripts.show.left.out =
    { $conversations_quantity ->
       *[other] 대화 { $conversations }개는 { $everything_start }전체{ $everything_end }에만 표시됩니다. 말한 것인지 쓴 것인지 내 저널이 알 수 없기 때문입니다.
    }

journal.window.transcripts.show.messages = 메시지

journal.window.transcripts.show.transcripts = 전사문

journal.window.transcripts.signals.calendar.hidden.count =
    { $quantity ->
       *[other] 중복을 제거한 캘린더 일정 { $count }개가 이 간략한 화면에 더 숨겨져 있음
    }

journal.window.transcripts.signals.calendar.repeated =
    { $visits_quantity ->
       *[other] { $range } · { $visits }회 확인됨
    }

journal.window.transcripts.signals.no = 아니요

journal.window.transcripts.signals.row.accuracy = 정확도

journal.window.transcripts.signals.row.button = 버튼

journal.window.transcripts.signals.row.camera = 카메라

journal.window.transcripts.signals.row.camera.resolution = 카메라 해상도

journal.window.transcripts.signals.row.charging = 충전 중

journal.window.transcripts.signals.row.latest = 최신

journal.window.transcripts.signals.row.latitude = 위도

journal.window.transcripts.signals.row.level = 잔량

journal.window.transcripts.signals.row.longitude = 경도

journal.window.transcripts.signals.row.microphone = 마이크

journal.window.transcripts.signals.row.raw.rows = 원본 행

journal.window.transcripts.signals.row.speaker = 스피커

journal.window.transcripts.signals.row.unique.events = 고유 일정

journal.window.transcripts.signals.row.updates = 업데이트

journal.window.transcripts.signals.row.video.recording = 동영상 녹화

journal.window.transcripts.signals.row.wifi = Wi-Fi

journal.window.transcripts.signals.section.calendar.snapshot = 캘린더 스냅샷

journal.window.transcripts.signals.section.device.capabilities = 기기 기능

journal.window.transcripts.signals.section.glasses.battery = 안경 배터리

journal.window.transcripts.signals.section.location = 위치

journal.window.transcripts.signals.yes = 예

journal.window.transcripts.social.alt.none = 제공된 대체 텍스트 없음

journal.window.transcripts.social.alt.prefix = 대체 텍스트: { $alt }

journal.window.transcripts.social.article.meta.only = 공개 기록에는 글의 제목과 세부 정보만 있었습니다. 글 전체 텍스트는 제공되지 않았습니다.

journal.window.transcripts.social.article.rich.unsupported = 이 글의 텍스트는 내 저널이 아직 읽을 수 없는 형식입니다. 제목과 세부 정보만 가져왔습니다.

journal.window.transcripts.social.att.missing = 계정 호스트에서 첨부 파일을 사용할 수 없음

journal.window.transcripts.social.att.pending = 첨부 파일이 아직 도착하는 중

journal.window.transcripts.social.att.unsupported = 지원되지 않는 첨부 파일 유형

journal.window.transcripts.social.cw.hide = 숨기기

journal.window.transcripts.social.cw.note = 콘텐츠 안내: { $labels }

journal.window.transcripts.social.cw.show = 표시

journal.window.transcripts.social.edited = 업데이트: { $when }

journal.window.transcripts.social.filter.all = 전체

journal.window.transcripts.social.filter.label = Bluesky와 Atmosphere

journal.window.transcripts.social.filter.reactions = 반응

journal.window.transcripts.social.filter.writing = 작성한 글만

journal.window.transcripts.social.kind.article = Standard.site 글

journal.window.transcripts.social.kind.like = 좋아요 표시함

journal.window.transcripts.social.kind.post = Bluesky 게시물

journal.window.transcripts.social.kind.quote = Bluesky 인용

journal.window.transcripts.social.kind.reply = Bluesky 답글

journal.window.transcripts.social.kind.repost = 재게시함

journal.window.transcripts.social.liked.by = 좋아요를 표시한 계정: { $account }

journal.window.transcripts.social.no.text = 게시물 텍스트 없음

journal.window.transcripts.social.open.article = 원본 글 열기

journal.window.transcripts.social.open.bluesky = Bluesky에서 열기

journal.window.transcripts.social.open.current = 현재 게시물 열기

journal.window.transcripts.social.open.local = 내 저널에서 보기

journal.window.transcripts.social.open.original = 원본 열기

journal.window.transcripts.social.open.parent = Bluesky에서 상위 게시물 열기

journal.window.transcripts.social.originally.by = 원래 작성자: { $author }

journal.window.transcripts.social.parent.missing = 내 저널에 없는 게시물에 대한 답글

journal.window.transcripts.social.published.by = 게시한 계정: { $account }

journal.window.transcripts.social.removed.upstream = 이후 내 계정에서 원본이 제거되었습니다. 내 저널은 이 사본을 보관했습니다.

journal.window.transcripts.social.reposted.by = 재게시한 계정: { $account }

journal.window.transcripts.social.row.like = 내가 게시물에 좋아요를 표시함

journal.window.transcripts.social.row.like.author = 내가 { $author }의 게시물에 좋아요를 표시함

journal.window.transcripts.social.row.repost = 내가 게시물을 재게시함

journal.window.transcripts.social.row.repost.author = 내가 { $author }의 게시물을 재게시함

journal.window.transcripts.social.target.newer = 이 게시물의 더 새로운 버전이 내 저널에 있습니다. 여기서 참조한 원래 버전은 사용할 수 없습니다.

journal.window.transcripts.social.target.redacted = 참조된 게시물은 이 화면에 포함되지 않습니다.

journal.window.transcripts.social.target.unavailable = 참조된 게시물이 내 저널에 없습니다.

journal.window.transcripts.social.thread.heading = 스레드(내 저널에 있는 게시물 { $count }개)

journal.window.transcripts.social.trash.note = Bluesky나 내 계정에서는 아무것도 바뀌지 않습니다. 제거한 항목은 영구 삭제된 뒤에도 이후 동기화에서 다시 들어오지 않습니다.

journal.window.transcripts.social.unliked.upstream = 이후 Bluesky에서 좋아요가 취소되었습니다. 내 저널은 이 항목을 보관했습니다.

journal.window.transcripts.social.unreposted.upstream = 이후 Bluesky에서 재게시가 제거되었습니다. 내 저널은 이 항목을 보관했습니다.

journal.window.transcripts.social.written.by = 글쓴이: { $byline }

journal.window.transcripts.speaker.chip.maybe.name = 혹시 { $speaker_name }?

journal.window.transcripts.speaker.chip.maybe.owner = 혹시 나?

journal.window.transcripts.speaker.chip.probable.name = 아마 { $speaker_name }

journal.window.transcripts.speaker.chip.probable.owner = 아마 나

journal.window.transcripts.speaker.chip.voice.number = 목소리 { $voice_number }

journal.window.transcripts.speaker.copy.action.unavailable = 화자를 변경할 수 없음

journal.window.transcripts.speaker.copy.already.correct = 이미 설정됨

journal.window.transcripts.speaker.copy.assign.label = 화자 추가

journal.window.transcripts.speaker.copy.change.label = 화자 변경

journal.window.transcripts.speaker.copy.confidence.high = 높은 신뢰도

journal.window.transcripts.speaker.copy.confidence.unknown = 신뢰도를 알 수 없음

journal.window.transcripts.speaker.copy.correct.busy = 화자 파일이 사용 중입니다

journal.window.transcripts.speaker.copy.correct.retry = 화자 변경 다시 시도

journal.window.transcripts.speaker.copy.hedge.maybe = 혹시 { $slot1 }?

journal.window.transcripts.speaker.copy.hedge.probable = 아마 { $slot1 }

journal.window.transcripts.speaker.copy.line.changed = 이 줄은 표시된 뒤에 변경되었습니다. 지금 상태를 보려면 새로 고치세요.

journal.window.transcripts.speaker.copy.line.only = 이 줄만

journal.window.transcripts.speaker.copy.line.only.body = 답은 이 줄에만 적용되며, 그 목소리에는 적용되지 않습니다. 내 저널에 목소리를 알려 주거나 저널이 아는 목소리를 정리하려면 { $slot1 } 화면으로 이동하세요.

journal.window.transcripts.speaker.copy.line.only.link = 화자

journal.window.transcripts.speaker.copy.line.owner = 내 저널은 아직 어느 사람이 나인지 몰라서, 줄을 내 것으로 표시할 수 없습니다.

journal.window.transcripts.speaker.copy.line.person = 그 사람은 선택할 수 없습니다. 다른 사람이나 모르는 사람을 선택하세요.

journal.window.transcripts.speaker.copy.line.refused = 그 답을 저장하지 못했습니다

journal.window.transcripts.speaker.copy.line.source = 이 줄에는 누가 말했는지 답할 수 없습니다

journal.window.transcripts.speaker.copy.line.unreadable = 여기서 누가 말했는지에 대한 이전 답을 읽을 수 없어, 이 답을 저장하지 않았습니다

journal.window.transcripts.speaker.copy.margin.acoustic = 다른 목소리와 차이가 작음

journal.window.transcripts.speaker.copy.margin.owner = 내 목소리와 차이가 작음

journal.window.transcripts.speaker.copy.no.embedding = 목소리 샘플을 사용할 수 없음

journal.window.transcripts.speaker.copy.owner.identity.required = 나를 화자로 지정하기 전에 내 신원을 설정하세요

journal.window.transcripts.speaker.copy.owner.name = 나

journal.window.transcripts.speaker.copy.owner.set = 내 답

journal.window.transcripts.speaker.copy.owner.too.close = 그 목소리는 내 목소리와 너무 비슷해서 거기에 저장할 수 없습니다

journal.window.transcripts.speaker.copy.owner.unknown.chip = 모르는 사람

journal.window.transcripts.speaker.copy.picker.empty = 내 저널에 아직 사람이 없습니다

journal.window.transcripts.speaker.copy.picker.guess = 내 저널의 추정으로 되돌리기

journal.window.transcripts.speaker.copy.picker.no.results = 일치하는 사람 없음

journal.window.transcripts.speaker.copy.picker.owner = 나

journal.window.transcripts.speaker.copy.picker.search.placeholder = 사람 찾기

journal.window.transcripts.speaker.copy.picker.title = 화자 선택

journal.window.transcripts.speaker.copy.picker.unknown = 내가 모르는 사람

journal.window.transcripts.speaker.copy.propagation.dismiss = 닫기

journal.window.transcripts.speaker.copy.someone.else = 이 목소리 알려 주기…

journal.window.transcripts.speaker.copy.unknown.chip = 알 수 없는 목소리

journal.window.transcripts.speaker.copy.voice.assistive = 이 번호가 나오는 곳은 모두 이름 없는 같은 목소리입니다

journal.window.transcripts.speaker.copy.voice.chip = 목소리 { $slot1 }

journal.window.transcripts.speaker.copy.voice.named.assistive = 이름을 붙인 목소리와 일치함

journal.window.transcripts.speaker.copy.voice.named.count = 이제 문장 { $slot1 }개에 이 이름이 표시됩니다

journal.window.transcripts.speaker.copy.voice.named.one = 이제 문장 1개에 이 이름이 표시됩니다

journal.window.transcripts.speaker.copy.voice.scope = 이 목소리가 나오는 모든 곳

journal.window.transcripts.speaker.copy.voice.scope.note = 되돌릴 수 없습니다

journal.window.transcripts.speaker.line.only.help = 답은 이 줄에만 적용되며, 그 목소리에는 적용되지 않습니다. 내 저널에 목소리를 알려 주거나 저널이 아는 목소리를 정리하려면 { $link_start }화자{ $link_end } 화면으로 이동하세요.

journal.window.transcripts.speaker.named.sentences =
    { $sentences_quantity ->
       *[other] 이제 문장 { $sentences }개에 이 이름이 표시됩니다
    }

journal.window.transcripts.speaker.offer.action.counted = { $count }줄 모두에 "{ $person_name }" 이름 붙이기

journal.window.transcripts.speaker.offer.action.one = "{ $person_name }" 이름 붙이기

journal.window.transcripts.speaker.offer.action.uncounted = 일치하는 줄에 "{ $person_name }" 이름 붙이기

journal.window.transcripts.speaker.offer.body.many.lines =
    { $recordings_quantity ->
       *[other] 녹음 파일 { $recordings_count }개에 이 목소리처럼 들리는 이름 없는 { $lines_count }줄이 더 있습니다. 모두에 이름을 붙이면 되돌릴 수 없으며, 이후 녹음을 위해 이 목소리가 저장됩니다.
    }

journal.window.transcripts.speaker.offer.body.one.line = 이 목소리처럼 들리는 이름 없는 1줄이 더 있습니다. 이름을 붙이면 되돌릴 수 없으며, 이후 녹음을 위해 이 목소리가 저장됩니다.

journal.window.transcripts.speaker.offer.body.uncounted = 내 저널에 이 목소리처럼 들리는 이름 없는 다른 줄이 있습니다. 모두에 이름을 붙이면 되돌릴 수 없으며, 이후 녹음을 위해 이 목소리가 저장됩니다.

journal.window.transcripts.speaker.offer.dismiss = 이 줄만

journal.window.transcripts.speaker.offer.fold.body = 오늘과 지난 7일의 활동 정리 글은 이에 맞게 업데이트됩니다. 그보다 오래된 정리 글은 작성된 그대로 남습니다.

journal.window.transcripts.speaker.offer.fold.summary = 활동 정리 글에 생기는 변화

journal.window.transcripts.speaker.offer.title = 이 줄에 "{ $person_name }" 이름표를 붙였습니다

journal.window.transcripts.speaker.voice.named.receipt =
    { $quantity ->
       *[other] { $count }줄에 "{ $person_name }" 이름을 붙이고 이 목소리를 저장했습니다. 지난 7일의 활동이 있으면 업데이트하고 있습니다.
    }

journal.window.transcripts.speaker.voice.only.action.counted =
    { $quantity ->
       *[other] { $count }줄에 이름 붙이기
    }

journal.window.transcripts.speaker.voice.only.action.uncounted = 일치하는 줄에 이름 붙이기

journal.window.transcripts.speaker.voice.only.body.counted =
    { $recordings_quantity ->
       *[other] 되돌릴 수 없습니다. 녹음 파일 { $recordings_count }개에 있는 이름 없는 { $lines_count }줄에 "{ $person_name }" 이름표를 붙이고, 이후 녹음을 위해 이 목소리를 저장합니다.
    }

journal.window.transcripts.speaker.voice.only.body.one.line = 되돌릴 수 없습니다. 이름 없는 1줄에 "{ $person_name }" 이름표를 붙이고, 이후 녹음을 위해 이 목소리를 저장합니다.

journal.window.transcripts.speaker.voice.only.body.uncounted = 되돌릴 수 없습니다. 이 목소리와 일치하는 이름 없는 줄에 "{ $person_name }" 이름표를 붙이고, 이후 녹음을 위해 이 목소리를 저장합니다.

journal.window.transcripts.speaker.voice.only.cancel = 취소

journal.window.transcripts.speaker.voice.only.title.counted =
    { $quantity ->
       *[other] 일치하는 { $count }줄 모두에 "{ $person_name }" 이름을 붙이시겠습니까?
    }

journal.window.transcripts.speaker.voice.only.title.uncounted = 일치하는 줄에 "{ $person_name }" 이름을 붙이시겠습니까?

journal.window.transcripts.speaker.warning.ambiguous = 이 구간의 화자 이름표 소스가 명확하지 않습니다

journal.window.transcripts.speaker.warning.unavailable = 이 구간에서는 화자 이름표를 사용할 수 없습니다

journal.window.transcripts.speaker.warning.unreadable = 누가 말했는지에 대한 내 답을 읽을 수 없어, 이 구간에는 아무 이름도 표시되지 않습니다

journal.window.transcripts.speech.bound.language = 음성 언어: { $language }

journal.window.transcripts.speech.origin.override = 이 녹음에서 변경됨

journal.window.transcripts.speech.provenance.hindi.script.note = { $language } 음성 속 영어 단어는 들리는 대로 데바나가리 문자로 표시됩니다.

journal.window.transcripts.speech.provenance.language = 음성 언어: { $language }

journal.window.transcripts.speech.provenance.summary = 전사 세부 정보

journal.window.transcripts.speech.provenance.timing.segment = 재생하면 이 녹음의 시작 부분으로 이동합니다.

journal.window.transcripts.speech.provenance.timing.token.starts = 재생하면 각 발언의 시작 부분으로 이동합니다.

journal.window.transcripts.speech.provenance.timing.word.bounds = 재생하면 각 발언으로 이동하며, 단어별 시각도 저장되어 있습니다.

journal.window.transcripts.speech.retarget.cancel = { $current_language } 유지

journal.window.transcripts.speech.retarget.error.already.analyzed = 변경이 도착하기 전에 이 녹음의 전사가 끝나서, 전사문은 작성된 그대로 남았습니다.

journal.window.transcripts.speech.retarget.error.changed = 편집하는 동안 이 녹음이 변경되었습니다. 최신 상태로 새로 고쳤습니다.

journal.window.transcripts.speech.retarget.error.missing.original = 원본 오디오를 더 이상 사용할 수 없어, 이 녹음을 업데이트할 수 없습니다.

journal.window.transcripts.speech.retarget.error.refresh.failed = 이 녹음의 최신 상태를 새로 고치지 못했습니다. 잠시 후 다시 시도하세요.

journal.window.transcripts.speech.retarget.lane.confidential = 오디오 전사가 기밀 컴퓨팅으로 설정되어 있습니다. 원본 오디오를 사용할 수 있습니다.

journal.window.transcripts.speech.retarget.lane.disabled = 원본 오디오를 사용할 수 있습니다. 지금은 음성 전사가 켜져 있지 않아, 켜질 때까지 이 녹음은 대기합니다.

journal.window.transcripts.speech.retarget.lane.local = 오디오 전사가 내 저널이 있는 컴퓨터로 설정되어 있습니다. 원본 오디오를 사용할 수 있습니다.

journal.window.transcripts.speech.retarget.language.label = 이 녹음의 언어

journal.window.transcripts.speech.retarget.saved = 이 녹음을 { $language } 언어로 업데이트했습니다. 내 저널의 기본값은 바뀌지 않았습니다.

journal.window.transcripts.speech.retarget.scope = 이 녹음만 변경합니다. 내 저널의 기본값은 { $default_language } 그대로입니다.

journal.window.transcripts.speech.retarget.scope.generic = 이 녹음만 변경합니다. 내 저널의 기본값은 바뀌지 않습니다.

journal.window.transcripts.speech.retarget.size.note.model.only = { $language } 파일이 아직 설치되지 않았고 { $language } 자동 다운로드가 허용되어 있으면, 내 저널이 있는 컴퓨터가 약 { $model_size }의 모델 파일과 로컬 음성 인식 보조 프로그램을 다운로드합니다.

journal.window.transcripts.speech.retarget.size.note.total = { $language } 파일이 아직 설치되지 않았고 { $language } 자동 다운로드가 허용되어 있으면, 내 저널이 있는 컴퓨터가 약 { $total_size }의 음성 인식 파일을 다운로드합니다.

journal.window.transcripts.speech.retarget.size.note.zero.extra = { $language } 전사에는 이미 내 저널이 있는 컴퓨터에 있는 음성 인식 파일을 사용하므로, 추가 다운로드가 없습니다.

journal.window.transcripts.speech.retarget.source.label = 오디오 소스

journal.window.transcripts.speech.retarget.submit = 이 녹음에 { $language } 사용

journal.window.transcripts.speech.retarget.trigger = 이 녹음의 언어 변경

journal.window.transcripts.speech.wait.downloading.body = 내 저널이 있는 컴퓨터가 { $language } 음성 인식 파일을 다운로드하고 있습니다({ $total } 중 { $received }). 녹음은 위에서 재생할 수 있으며, 준비되면 자동으로 전사됩니다.

journal.window.transcripts.speech.wait.downloading.heading = { $language } 음성 인식 파일 대기 중

journal.window.transcripts.speech.wait.downloading.preparing = 내 저널이 있는 컴퓨터가 { $language } 음성 인식 파일을 준비하고 있습니다. 녹음은 위에서 재생할 수 있으며, 준비되면 자동으로 전사됩니다.

journal.window.transcripts.speech.wait.downloading.received.only = 내 저널이 있는 컴퓨터가 { $language } 음성 인식 파일을 다운로드하고 있습니다({ $received } 다운로드됨). 녹음은 위에서 재생할 수 있으며, 준비되면 자동으로 전사됩니다.

journal.window.transcripts.speech.wait.failed.body = 내 저널이 있는 컴퓨터에서 { $language } 설정이 중단되었습니다. 다시 시도하려면 전사 설정을 여세요.

journal.window.transcripts.speech.wait.failed.heading = { $language } 음성 인식 파일을 준비하지 못했습니다

journal.window.transcripts.speech.wait.hosted.unavailable.body.can.local = 이 녹음은 내 저널에 남아 있으며 외부로 전송되지 않습니다. 내 저널이 있는 컴퓨터에서 { $language } 음성을 전사하려면 생각 페이지에서 "서비스에서 오디오 전사" 스위치를 끄세요.

journal.window.transcripts.speech.wait.hosted.unavailable.body.no.local = 기밀 컴퓨팅에서는 { $language } 음성을 전사할 수 없으므로, 이 녹음은 내 저널에 남아 있으며 외부로 전송되지 않습니다.

journal.window.transcripts.speech.wait.hosted.unavailable.heading = 기밀 컴퓨팅에서는 { $language } 음성을 전사하지 않습니다

journal.window.transcripts.speech.wait.lane.disabled.body = 이 녹음은 내 저널에 남아 있습니다. 전사 설정이나 생각 화면을 확인해 오디오를 전사하는 방법을 선택하세요.

journal.window.transcripts.speech.wait.lane.disabled.heading = 음성 전사가 켜져 있지 않습니다

journal.window.transcripts.speech.wait.low.disk.body = { $language } 음성 인식 파일을 설치하려면 약 { $required }의 남은 공간이 필요합니다(현재 남은 공간: { $free }). 그 컴퓨터의 공간을 확보한 다음 전사 설정에서 다시 시도하세요.

journal.window.transcripts.speech.wait.low.disk.heading = 내 저널이 있는 컴퓨터의 공간이 부족합니다

journal.window.transcripts.speech.wait.manual.body = 이 저널에서는 음성 인식 팩 자동 다운로드가 꺼져 있습니다. 이 녹음을 전사하려면 전사 설정에서 { $language } 음성 인식 파일을 설치하세요.

journal.window.transcripts.speech.wait.manual.heading = { $language } 음성 인식 파일 대기 중

journal.window.transcripts.speech.wait.metered.body = 내 저널이 있는 컴퓨터가 데이터 통신 연결을 사용 중이어서 { $language } 다운로드가 일시 중지되었습니다. 데이터 제한이 없는 네트워크에 연결되면 시작되며, 전사 설정에서 직접 시작할 수도 있습니다.

journal.window.transcripts.speech.wait.metered.heading = 데이터 제한이 없는 연결 대기 중

journal.window.transcripts.speech.wait.missing.original.purged = 내 저널에서 원본 오디오를 사용할 수 없어, 이 녹음을 전사할 수 없습니다.

journal.window.transcripts.speech.wait.missing.original.purged.heading = 원본 오디오를 사용할 수 없습니다

journal.window.transcripts.speech.wait.missing.original.trash = 이 녹음의 원본 오디오가 휴지통에 있습니다. 전사하려면 먼저 휴지통에서 복원하세요.

journal.window.transcripts.speech.wait.missing.original.trash.heading = 원본 오디오가 휴지통에 있습니다

journal.window.transcripts.speech.wait.not.offered.yet.body = 이 녹음은 내 저널에 남아 있습니다. 대기하는 동안에는 전사를 위해 외부로 전송되지 않습니다. 내 저널에서 { $language } 전사가 준비되면 자동으로 전사됩니다. 이 녹음에서 다른 언어로 말했다면 아래에서 그 언어를 선택하세요.

journal.window.transcripts.speech.wait.not.offered.yet.heading = { $language } 전사 대기 중

journal.window.transcripts.speech.wait.offline.body = { $language } 다운로드가 일시 중지되었습니다. 내 저널이 있는 컴퓨터가 updates.solstone.app에 연결하지 못했습니다({ $saved } 저장됨). 자동으로 다시 시도합니다.

journal.window.transcripts.speech.wait.offline.body.zero.saved = { $language } 다운로드가 일시 중지되었습니다. 내 저널이 있는 컴퓨터가 updates.solstone.app에 연결하지 못했습니다. 자동으로 다시 시도합니다.

journal.window.transcripts.speech.wait.offline.heading = { $language } 다운로드 재시도 대기 중

journal.window.transcripts.speech.wait.suppressed.body = 이 저널에서 { $language } 음성 인식 파일이 제거되었거나 취소되었습니다. 이 녹음을 전사하려면 전사 설정에서 설치하거나, 아래에서 이 녹음의 언어를 다른 언어로 선택하세요.

journal.window.transcripts.speech.wait.suppressed.heading = 이 저널에서 { $language } 음성 인식 파일이 꺼져 있습니다

journal.window.transcripts.speech.wait.target.unsupported.body = 이 녹음은 내 저널에 남아 있습니다. 아래에서 이 녹음의 언어를 다른 언어로 선택하거나, 저널을 지원되는 컴퓨터로 옮길 수 있습니다.

journal.window.transcripts.speech.wait.target.unsupported.heading = 내 저널이 있는 컴퓨터에서는 { $language } 음성을 로컬로 전사할 수 없습니다

journal.window.transcripts.speech.wait.unknown.body = 지금은 내 저널이 있는 컴퓨터에서 { $language } 로컬 상태를 읽지 못했습니다. 상태를 확인할 수 있을 때까지 이 녹음은 내 저널에 남아 있습니다.

journal.window.transcripts.speech.wait.unknown.heading = { $language } 음성 인식 파일을 확인하지 못했습니다

journal.window.transcripts.speech.wait.unsupported.language.body = 이 녹음은 내 저널에 남아 있으며 외부로 전송되지 않습니다. 아래에서 이 녹음의 언어를 다른 언어로 선택할 수 있습니다.

journal.window.transcripts.speech.wait.unsupported.language.heading = { $language } 전사를 사용할 수 없습니다

journal.window.transcripts.speech.wait.verifying.body = 내 저널이 있는 컴퓨터가 이 녹음을 전사하기 전에 다운로드한 파일을 검증하고 있습니다.

journal.window.transcripts.speech.wait.verifying.heading = { $language } 음성 인식 파일 확인 중

journal.window.transcripts.state.action.move.to.trash = 구간을 휴지통으로 이동

journal.window.transcripts.state.action.open.backup = 백업 상태 열기

journal.window.transcripts.state.empty.image.desc = 내 저널이 이 사진을 확인했지만 추가할 세부 정보를 찾지 못했습니다.

journal.window.transcripts.state.empty.no.audio.desc = 이 오디오 파일에는 재생할 수 있는 소리가 없어, 다시 시도해도 처리할 수 없습니다.

journal.window.transcripts.state.empty.no.frames.desc = 이 화면 미디어에는 읽을 수 있는 화면 이미지가 없어, 다시 시도해도 처리할 수 없습니다.

journal.window.transcripts.state.empty.no.speech.desc = 내 저널이 이 녹음을 확인했지만 말한 내용을 찾지 못했습니다.

journal.window.transcripts.state.empty.other.desc = 내 저널이 이 구간을 확인했지만 추가할 내용을 찾지 못했습니다.

journal.window.transcripts.state.empty.screen.desc = 내 저널이 이 화면 미디어를 확인했지만 설명할 내용을 찾지 못했습니다.

journal.window.transcripts.state.failed.final.audio.desc = 오디오 파일이 손상되어, 다시 시도해도 처리할 수 없습니다.

journal.window.transcripts.state.failed.final.audio.part = 이 구간의 오디오 일부를 텍스트로 변환하지 못했습니다. 내 저널은 다시 시도하지 않습니다.

journal.window.transcripts.state.failed.final.exhausted.desc = 여러 번 시도했지만 이 구간을 처리하지 못했습니다.

journal.window.transcripts.state.failed.final.no.audio.stream.desc = 이 파일에는 오디오 트랙이 없어, 다시 시도해도 처리할 수 없습니다.

journal.window.transcripts.state.failed.final.other.desc = 이 파일이 손상되어, 다시 시도해도 처리할 수 없습니다.

journal.window.transcripts.state.failed.final.screen.desc = 화면 미디어 파일이 손상되어, 다시 시도해도 처리할 수 없습니다.

journal.window.transcripts.state.failed.final.screen.part = 이 구간에서 화면에 있던 내용 일부를 설명하지 못했습니다. 내 저널은 다시 시도하지 않습니다.

journal.window.transcripts.status.text.hide.location.segments = 위치 구간 숨기기

journal.window.transcripts.status.text.raw.json = 원본 { $slot1 }

journal.window.transcripts.status.text.screen.image = 화면 이미지

journal.window.transcripts.status.text.untitled.event = 제목 없는 일정

journal.window.transcripts.stretch.copy.backwards.the.end.has.to.be.after = 종료는 시작보다 늦어야 합니다.

journal.window.transcripts.stretch.copy.button.delete.a.stretch.of.time = 시간 범위 삭제

journal.window.transcripts.stretch.copy.checking.checking.what.s.in.your.journal = 그 시간에 내 저널에 있는 항목을 확인하는 중…

journal.window.transcripts.stretch.copy.emptyleft.nothing.from.that.time.can.go = 그 시간의 항목 중 휴지통으로 옮길 수 있는 것이 없습니다.

journal.window.transcripts.stretch.copy.emptynone.your.journal.has.nothing.from.that = 내 저널에 그 시간의 항목이 없습니다.

journal.window.transcripts.stretch.copy.failed.couldn.t.check.what.s.in = 그 시간에 내 저널에 있는 항목을 확인하지 못했습니다.

journal.window.transcripts.stretch.copy.from.from = 시작

journal.window.transcripts.stretch.copy.heading.this.segment.is.in.the.trash = 이 구간은 휴지통에 있습니다

journal.window.transcripts.stretch.copy.message.it.s.back.in.your.journal = 내 저널에 돌아왔습니다.

journal.window.transcripts.stretch.copy.message.it.s.still.moving.into.the = 아직 휴지통으로 이동하는 중입니다. 완료되면 휴지통에서 다시 시도하세요.

journal.window.transcripts.stretch.copy.message.nothing.from.that.time.could.go = 그 시간의 항목을 하나도 휴지통으로 옮기지 못했습니다.

journal.window.transcripts.stretch.copy.message.part.of.it.comes.from.an = 일부는 휴지통에 있는 가져오기에서 온 것입니다. 먼저 그 가져오기를 복원하세요.

journal.window.transcripts.stretch.copy.message.some.of.it.couldn.t.be = 일부를 옮기지 못했으며, 그 항목은 여전히 내 저널에 있습니다. 나머지를 옮기려면 이 시간 범위를 다시 삭제하세요.

journal.window.transcripts.stretch.copy.retry.try.again = 다시 시도

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that = 복원하지 못했습니다

journal.window.transcripts.stretch.copy.title.couldn.t.recover.that.yet = 아직 복원하지 못했습니다

journal.window.transcripts.stretch.copy.title.nothing.was.moved = 아무것도 옮기지 않았습니다

journal.window.transcripts.stretch.copy.to.to = 종료

journal.window.transcripts.stretch.copy.toolong.choose.days.or.less = 31일 이하로 선택하세요.

journal.window.transcripts.stretch.copy.waits.rest = 가져오기나 다른 삭제가 실행 중이어서 일부가 아직 내 저널에 있습니다. 끝나면 이 시간 범위를 다시 삭제하세요.

journal.window.transcripts.stretch.delete.start.label = 시간 범위 삭제, 시작: { $day }

journal.window.transcripts.stretch.receipt.erase.range = { $date_range } 항목을 내 저널에서 영구 삭제했습니다

journal.window.transcripts.stretch.receipt.erase.when =
    { $when ->
        [today] 복원하지 않으면 오늘 영구 삭제됩니다.
        [tomorrow] 복원하지 않으면 내일 영구 삭제됩니다.
       *[date] 복원하지 않으면 { $erase_day }에 영구 삭제됩니다.
    }

journal.window.transcripts.stretch.receipt.move.range = { $date_range } 항목을 휴지통으로 옮겼습니다

journal.window.transcripts.stretch.receipt.recover.range = { $date_range } 항목을 복원했습니다

journal.window.transcripts.stretch.removed.erase.when =
    { $when ->
        [today] 복원하지 않으면 오늘 영구 삭제됩니다.
        [tomorrow] 복원하지 않으면 내일 영구 삭제됩니다.
       *[date] 복원하지 않으면 { $erase_day }에 영구 삭제됩니다.
    }

journal.window.transcripts.stretch.removed.range.and.when =
    { $when ->
        [today] { $date_range }의 모든 항목과 함께 이동했으며, 모두 함께 복원할 때만 돌아옵니다. 복원하지 않으면 오늘 영구 삭제됩니다.
        [tomorrow] { $date_range }의 모든 항목과 함께 이동했으며, 모두 함께 복원할 때만 돌아옵니다. 복원하지 않으면 내일 영구 삭제됩니다.
       *[date] { $date_range }의 모든 항목과 함께 이동했으며, 모두 함께 복원할 때만 돌아옵니다. 복원하지 않으면 { $erase_day }에 영구 삭제됩니다.
    }

journal.window.transcripts.tab.names = 이름

journal.window.transcripts.tab.screen.text = 화면 텍스트

journal.window.transcripts.tab.signals = 신호

journal.window.transcripts.tab.transcript = 전사문

journal.window.transcripts.terminal.empty = 이 터미널 항목에는 텍스트가 없습니다.

journal.window.transcripts.text.loading.body.context = 신체 정보 맥락을 불러오는 중…

journal.window.transcripts.text.loading.screen.entries = 화면 항목을 불러오는 중…

journal.window.transcripts.text.loading.segment = 구간을 불러오는 중…

journal.window.transcripts.text.loading.this.day = 이날의 내용을 불러오는 중…

journal.window.transcripts.timeline.day.range = 하루 타임라인({ $start_time }~{ $end_time })

journal.window.transcripts.timeline.detail.range = 세부 타임라인({ $start_time }~{ $end_time })

journal.window.transcripts.timeline.duration.minute =
    { $quantity ->
       *[other] { $minutes }분
    }

journal.window.transcripts.timeline.midnight = 자정

journal.window.transcripts.timeline.segment.accessible = 구간 { $details }

journal.window.transcripts.timeline.segment.start = 구간{ $slot1 }{ $time }

journal.window.transcripts.tooltip.close.esc = 닫기(esc)

journal.window.transcripts.tooltip.delete.segment = 구간 삭제

journal.window.transcripts.tooltip.drag.to.adjust.end = 끌어서 종료 조정

journal.window.transcripts.tooltip.drag.to.adjust.start = 끌어서 시작 조정

journal.window.transcripts.tooltip.next.frame.right.arrow = 다음 이미지(오른쪽 화살표)

journal.window.transcripts.tooltip.previous.frame.left.arrow = 이전 이미지(왼쪽 화살표)

journal.window.transcripts.transaction.failed = 내 저널이 이 거래를 요약하지 못했습니다.

journal.window.transcripts.transaction.mixed = 일부 거래의 시각을 알 수 없음

journal.window.transcripts.transaction.retry = 이 거래를 불러오지 못했습니다. 세부 정보를 닫았다가 열어 다시 시도하세요.

journal.window.transcripts.transaction.rows = 거래 세부 정보

journal.window.transcripts.transaction.source = Lunch Money

journal.window.transcripts.transaction.summary = 생성된 요약

journal.window.transcripts.transaction.waiting = 내 저널이 아직 이 거래를 요약하지 않았습니다.

journal.window.transcripts.trash.copy.back.back = 뒤로

journal.window.transcripts.trash.copy.busy.this.is.already.being.moved.or = 이미 옮기거나 영구 삭제하는 중입니다. 잠시 후 새로 고침하여 확인하세요.

journal.window.transcripts.trash.copy.cancel.cancel = 취소

journal.window.transcripts.trash.copy.delete.delete = 삭제

journal.window.transcripts.trash.copy.done.done = 완료

journal.window.transcripts.trash.copy.eraseimporting.this.wasn.t.erased.because.it = 아직 가져오는 중이어서 영구 삭제하지 않았습니다. 끝나면 다시 시도하세요.

journal.window.transcripts.trash.copy.eraseother.this.wasn.t.erased.try.again = 영구 삭제되지 않았습니다. 다시 시도하세요.

journal.window.transcripts.trash.copy.importing.this.wasn.t.moved.because.it = 아직 가져오는 중이어서 옮기지 않았습니다. 끝나면 다시 시도하세요.

journal.window.transcripts.trash.copy.message.it.may.already.be.back.in = 이미 내 저널에 돌아와 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.transcripts.trash.copy.message.it.may.already.be.erased.reload = 이미 영구 삭제되었을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.transcripts.trash.copy.message.it.may.already.be.in.the = 이미 휴지통에 들어가 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.transcripts.trash.copy.message.it.s.back.in.your.journal = 내 저널에 돌아왔습니다.

journal.window.transcripts.trash.copy.message.it.s.in.the.trash.you = 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.

journal.window.transcripts.trash.copy.message.it.s.still.in.the.trash = 아직 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.

journal.window.transcripts.trash.copy.message.it.s.still.in.your.journal = 아직 내 저널에 있습니다.

journal.window.transcripts.trash.copy.message.they.may.already.be.back.in = 이미 내 저널에 돌아와 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.transcripts.trash.copy.message.they.may.already.be.erased.reload = 이미 영구 삭제되었을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.transcripts.trash.copy.message.they.may.already.be.in.the = 이미 휴지통에 들어가 있을 수 있습니다. 새로 고침하여 확인하세요.

journal.window.transcripts.trash.copy.message.they.re.back.in.your.journal = 내 저널에 돌아왔습니다.

journal.window.transcripts.trash.copy.message.they.re.still.in.the.trash = 아직 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.

journal.window.transcripts.trash.copy.opentrash.open.trash = 휴지통 열기

journal.window.transcripts.trash.copy.other.this.wasn.t.moved.try.again = 옮기지 않았습니다. 다시 시도하세요.

journal.window.transcripts.trash.copy.recover.recover = 복원

journal.window.transcripts.trash.copy.select.select = 선택

journal.window.transcripts.trash.copy.selectall.select.all = 모두 선택

journal.window.transcripts.trash.copy.title.couldn.t.erase.those = 영구 삭제하지 못했습니다

journal.window.transcripts.trash.copy.title.couldn.t.move.that.to.the = 휴지통으로 옮기지 못했습니다

journal.window.transcripts.trash.copy.title.couldn.t.move.those.to.the = 휴지통으로 옮기지 못했습니다

journal.window.transcripts.trash.copy.title.couldn.t.recover.those = 복원하지 못했습니다

journal.window.transcripts.trash.copy.title.moved.to.the.trash = 휴지통으로 이동됨

journal.window.transcripts.trash.copy.title.your.journal.didn.t.answer = 내 저널이 응답하지 않았습니다

journal.window.transcripts.trash.copy.waits.erase = 다른 가져오기나 삭제가 아직 실행 중이어서 영구 삭제하지 않았습니다. 끝나면 다시 시도하세요.

journal.window.transcripts.trash.copy.waits.move = 다른 가져오기나 삭제가 아직 실행 중이어서 옮기지 않았습니다. 끝나면 다시 시도하세요.

journal.window.transcripts.trash.receipt.erase.none.help =
    { $remaining_quantity ->
       *[other] 아래나 휴지통에서 확인하세요.
    }

journal.window.transcripts.trash.receipt.erase.partial.help =
    { $remaining_quantity ->
       *[other] 나머지는 영구 삭제되지 않았습니다. 아래나 휴지통에서 확인하세요.
    }

journal.window.transcripts.trash.receipt.keep.remaining =
    { $remaining_quantity ->
       *[other] { $remaining }개는 내 저널에 그대로 있으며 아래에 표시되어 있습니다.
    }

journal.window.transcripts.trash.receipt.marked.remaining =
    { $remaining_quantity ->
       *[other] { $remaining }개를 옮기지 못했습니다. 내 저널에 그대로 있으며 아래에 표시되어 있습니다.
    }

journal.window.transcripts.trash.receipt.partial.erase =
    { $processed_quantity ->
       *[other] { $segments_quantity ->
           *[other] { $segments }개 중 { $processed }개를 영구 삭제했습니다
        }
    }

journal.window.transcripts.trash.receipt.partial.move =
    { $processed_quantity ->
       *[other] { $segments_quantity ->
           *[other] { $segments }개 중 { $processed }개를 휴지통으로 옮겼습니다
        }
    }

journal.window.transcripts.trash.receipt.partial.recovery =
    { $processed_quantity ->
       *[other] { $segments_quantity ->
           *[other] { $segments }개 중 { $processed }개를 복원했습니다
        }
    }

journal.window.transcripts.trash.receipt.recovery.partial.help =
    { $remaining_quantity ->
       *[other] 나머지는 아직 휴지통에 있습니다. 거기서 다시 시도할 수 있습니다.
    }

journal.window.transcripts.trash.receipt.segment.erase.failed = 그 구간을 영구 삭제하지 못했습니다

journal.window.transcripts.trash.receipt.segment.erase.when =
    { $when ->
        [today] 복원하지 않으면 오늘 영구 삭제됩니다.
        [tomorrow] 복원하지 않으면 내일 영구 삭제됩니다.
       *[date] 복원하지 않으면 { $erase_day }에 영구 삭제됩니다.
    }

journal.window.transcripts.trash.receipt.segment.erased = 구간을 내 저널에서 영구 삭제했습니다

journal.window.transcripts.trash.receipt.segment.recovered = 구간을 복원했습니다

journal.window.transcripts.trash.receipt.segment.recovery.failed = 그 구간을 복원하지 못했습니다

journal.window.transcripts.trash.receipt.segments.erase.when =
    { $when ->
        [today] 복원하지 않으면 오늘 영구 삭제됩니다.
        [tomorrow] 복원하지 않으면 내일 영구 삭제됩니다.
       *[date] 복원하지 않으면 { $erase_day }에 영구 삭제됩니다.
    }

journal.window.transcripts.trash.receipt.segments.erased =
    { $segments_quantity ->
       *[other] 구간 { $segments }개를 내 저널에서 영구 삭제했습니다
    }

journal.window.transcripts.trash.receipt.segments.moved =
    { $segments_quantity ->
       *[other] 구간 { $segments }개를 휴지통으로 옮겼습니다
    }

journal.window.transcripts.trash.receipt.segments.recovered =
    { $segments_quantity ->
       *[other] 구간 { $segments }개를 복원했습니다
    }

journal.window.transcripts.trash.selection.count =
    { $segments_quantity ->
       *[other] { $segments }개 선택됨
    }

journal.window.transcripts.trash.selection.range = { $start_time }~{ $end_time }

journal.window.transcripts.visible.text.an.earlier.audio.copy.attempt.had = 이전의 오디오 복사 시도에 문제가 있었습니다.

journal.window.transcripts.visible.text.analysis.errored.for.this.segment = 이 구간의 분석 중 오류가 발생했습니다

journal.window.transcripts.visible.text.analysis.request.failed = 분석 요청 실패

journal.window.transcripts.visible.text.audio = 오디오

journal.window.transcripts.visible.text.audio.may.be.incomplete.for.this = 이 구간의 오디오가 불완전할 수 있습니다.

journal.window.transcripts.visible.text.audio.variant2 = 오디오:

journal.window.transcripts.visible.text.body.context = 신체 정보 맥락

journal.window.transcripts.visible.text.body.data.present = 신체 데이터가 있습니다.

journal.window.transcripts.visible.text.day = 하루

journal.window.transcripts.visible.text.day.rhythm = 하루의 리듬

journal.window.transcripts.visible.text.detail = 세부

journal.window.transcripts.visible.text.import = 가져오기

journal.window.transcripts.visible.text.loading.screen.entries = 화면 항목을 불러오는 중…

journal.window.transcripts.visible.text.loading.this.day = 이날의 내용을 불러오는 중…

journal.window.transcripts.visible.text.location.for.this.day.couldn.t = 이날의 위치를 불러오지 못했습니다.

journal.window.transcripts.visible.text.no.body.context.in.this.window = 이 시간 범위에는 신체 정보 맥락이 없습니다.

journal.window.transcripts.visible.text.nothing.in.this.range = 이 범위에는 아무것도 없습니다

journal.window.transcripts.visible.text.now = 지금

journal.window.transcripts.visible.text.pages = 페이지:

journal.window.transcripts.visible.text.rendering.screen.entries = 화면 항목을 표시하는 중…

journal.window.transcripts.visible.text.screen = 화면

journal.window.transcripts.visible.text.screen.variant2 = 화면:

journal.window.transcripts.visible.text.show.fewer.entries = 항목 적게 보기

journal.window.transcripts.visible.text.show.full.output = 전체 출력 보기

journal.window.transcripts.visible.text.show.less.output = 출력 적게 보기

journal.window.transcripts.visible.text.sleep = 수면

journal.window.transcripts.visible.text.still.working = 아직 처리 중…

journal.window.transcripts.visible.text.transcripts = 전사문

journal.window.transcripts.visible.text.warning.details.unavailable = 경고 세부 정보를 사용할 수 없음

journal.window.transcripts.visible.text.workout = 운동

journal.window.transcripts.visible.text.your.browser.does.not.support.audio = 브라우저가 오디오를 지원하지 않습니다.

journal.window.transcripts.warning.audio.source = { $detail } 소스: { $source_file }

journal.window.transcripts.warning.detail.label = 경고

journal.window.transcripts.warning.file.unknown = 알 수 없는 파일

journal.window.transcripts.warning.processing.count =
    { $warnings_quantity ->
       *[other] 처리 중 경고 { $warnings }건
    }

journal.window.transcripts.warning.time.unknown = 시각을 알 수 없음

journal.window.transcripts.window.explanation.audio.may.be.incomplete.for.this = 이 구간의 오디오가 불완전할 수 있습니다.

journal.window.transcripts.window.explanation.body.context.unavailable.for.this.day = 이 날짜 범위의 신체 정보 맥락을 사용할 수 없습니다.

journal.window.transcripts.window.explanation.body.data.present.for.this.day = 이날의 신체 데이터가 있습니다.

journal.window.transcripts.window.explanation.body.during.this.hour = 이 시간대의 신체

journal.window.transcripts.window.explanation.body.during.this.segment = 이 구간 동안의 신체

journal.window.transcripts.window.explanation.failed.to.fetch.ranges = 범위를 가져오지 못했습니다

journal.window.transcripts.window.explanation.no.compact.body.context.in.this = 이 날짜 범위에는 간략한 신체 정보 맥락이 없습니다.

journal.window.transcripts.window.explanation.photos.and.button.presses = 사진 및 버튼 누름

journal.window.transcripts.window.explanation.this.segment.holds.location.only = 이 구간에는 위치만 있습니다.

journal.window.map.place.reload = 이 장소 다시 불러오기

journal.window.map.place.saved.unavailable = 저장되었습니다. 내 저널이 이 장소를 다시 열지 못했습니다.

journal.window.map.response.places.unavailable = 내 저널이 장소 목록을 읽지 못해, 어떤 장소를 숨겼는지 지도에서 알 수 없습니다.

journal.window.search.hit.also = 그 밖에 { $times }

journal.window.search.hit.also.more = { $quantity ->
   *[other] { $count }개 더
}

journal.window.search.hit.also.matched = 여기에서 함께 일치한 항목: { $kinds }

journal.window.search.status.none.transactions = 일치하는 거래가 없습니다.

journal.window.search.transactions.everything = 전체 검색

journal.window.transcripts.folder.group.all = 모두 { $extensions }

journal.window.transcripts.folder.group.files = { $files_quantity ->
   *[other] 파일 { $files }개
}

journal.window.transcripts.folder.group.mostly = 대부분 { $extensions }

journal.window.transcripts.folder.group.moved = { $files_quantity ->
   *[other] { $from }에서 { $folder } 폴더로 옮긴 파일 { $files }개
}

journal.window.transcripts.folder.group.place = { $files_quantity ->
   *[other] { $folder } 폴더의 파일 { $files }개
}

journal.window.transcripts.folder.group.show = 파일 보기

journal.window.transcripts.folder.group.subfolders = { $more_quantity ->
   *[other] { $folders } 외 폴더 { $more }개
}

journal.window.transcripts.folder.verb.lastchanged = 마지막으로 변경됨

journal.window.transcripts.folder.verb.moved = 이동됨

journal.window.transcripts.social.kind.whitewind.article = WhiteWind 글

journal.window.map.search.unmatched = 내 저널이 그 검색 결과를 지도의 한 지점에 연결하지 못했습니다. 하루 전체를 표시합니다.
