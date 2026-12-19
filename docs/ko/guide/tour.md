<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->
# 투어로 배우기 - 즉시 실행되는 23개 레슨

[Tiếng Việt](../../vi/guide/tour.md) · [English](../../en/guide/tour.md) · [日本語](../../ja/guide/tour.md) · [简体中文](../../zh/guide/tour.md) · **한국어**

투어는 학습 순서대로 23개 레슨으로 구성됩니다. 각 레슨은 새 개념을 하나나 둘 추가하고 앞서 배운 것을 재사용합니다. **플레이그라운드에서 이 레슨 실행**을 누르면 레슨의 정확한 소스가 편집기에 불러와져 바로 거기에서 실행됩니다. 설치가 필요 없습니다. 오류가 나면 **자주 나오는 오류**를 참고하세요.

각 레슨 아래의 예상 출력은 그 레슨이 출력해야 하는 문자열을 나열합니다. 그것들이 stdout 창에 보이면 레슨이 제대로 실행된 것입니다.

## 레슨 1 - 인사 (레벨 1/5)

print로 텍스트 첫 줄을 출력하세요.

<!-- vis:example id="xin-chao" -->

다음이 표시됩니다: `안녕하세요, ViScript!`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=xin-chao)

## 레슨 2 - 변경 가능한 변수: var, const, 범위 루프 (레벨 1/5)

`var`는 재할당할 수 있지만 `let`은 할 수 없습니다. `const`는 타입을 적는 상수이고, `for i in 0..4`는 0부터 3까지(4 제외) 실행되며 `0..=3`은 3도 포함합니다.

<!-- vis:example id="var-vong-lap" -->

다음이 표시됩니다: `0..4 합계: 6`, `0..=3 합계: 6`, `카운트다운: 3`, `배송비: 30000`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=var-vong-lap)

## 레슨 3 - 단위가 있는 숫자 (레벨 1/5)

단위가 있는 숫자를 살펴보세요. 단위가 달라도 크기와 기간을 더하면 여전히 올바른 답이 나옵니다.

<!-- vis:example id="don-vi" -->

다음이 표시됩니다: `2.02kb`, `2h30m`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=don-vi)


## 레슨 4 - 유니코드 텍스트 (레벨 2/5)

문자열은 유니코드입니다. 발음 기호나 비라틴 문자도 안전하게 출력합니다. 식별자는 영어로 유지합니다.

<!-- vis:example id="ten-tieng-viet" -->

다음이 표시됩니다: `안녕하세요, 민준!`, `도시: 서울`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=ten-tieng-viet)

## 레슨 5 - 키보드 입력 읽기 (레벨 2/5)

프롬프트에는 io.eprint를, 입력 한 줄에는 io.read_line을 사용해 사용자 입력을 읽으세요.

<!-- vis:example id="nhap-ban-phim" -->

입력 상자가 비어 있으면 `안녕하세요, 친구!`가 표시됩니다. 플레이그라운드 입력 상자에 `민준`과 `25`를 입력하면 결과는 `안녕하세요, 민준!`와 `나이: 25`입니다.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=nhap-ban-phim)

## 레슨 6 - 첫 함수 (레벨 2/5)

타입이 분명한 함수를 정의하고, 그것으로 누군가에게 인사하고 숫자를 제곱해 보세요.

<!-- vis:example id="ham" -->

다음이 표시됩니다: `안녕하세요 민준님, 또 만나요!`, `49`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=ham)

## 레슨 7 - 리스트와 변환 (레벨 2/5)

map, filter, sum을 사용해 숫자 리스트를 변환하고 축소하세요.

<!-- vis:example id="danh-sach" -->

다음이 표시됩니다: `[2, 4, 6, 8]`, `10`, `Some(1)`, `None`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=danh-sach)

## 레슨 8 - 유니코드 문자열 (레벨 2/5)

문자열을 유니코드 문자로 나누고, 뒤집고, 회문(palindrome)인지 검사하세요.

<!-- vis:example id="chuoi-unicode" -->

다음이 표시됩니다: `tpircSiV`, `madam palindrome=true`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=chuoi-unicode)

## 레슨 9 - 리스트와 맵 집계하기 (레벨 3/5)

reduce로 합계 내고, 내림차순 정렬하고, 지역 코드 맵을 뒤집으세요.

<!-- vis:example id="tong-hop" -->

다음이 표시됩니다: `합계: 305`, `코드 반전: {1: 북, 2: 남, 3: 중}`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=tong-hop)

## 레슨 10 - 버전 검사 (레벨 3/5)

버전을 최소 버전과 비교하고 통과(pass), 오래됨(older), 유효하지 않음(invalid)으로 분류하세요.

<!-- vis:example id="version-gate" -->

다음이 표시됩니다: `1.10.0-rc.1 통과`, `01.0.0 유효하지 않음`, `build 무시됨: 0`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=version-gate)

## 레슨 11 - 판매 보고서 (레벨 3/5)

지역별로 판매를 묶고, 빈도를 세고, gcd, lcm, 소수 판정을 사용하세요.

<!-- vis:example id="bao-cao-so" -->

다음이 표시됩니다: `북: 240`, `합계: 520`, `97은 소수? true`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=bao-cao-so)

## 레슨 12 - 메모리 안 TSV 보고서 (레벨 4/5)

문자열에서 TSV 데이터를 읽고, 지역별 수익을 합산하고, TSV로 다시 쓰세요.

<!-- vis:example id="tsv-report" -->

다음이 표시됩니다: `북	150`, `남	95`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=tsv-report)

## 레슨 13 - 로그 분석 (레벨 4/5)

정규식으로 로그 줄을 파싱하고, 로그 레벨을 세고, 기간과 오류를 합산하세요.

<!-- vis:example id="log-analyzer" -->

다음이 표시됩니다: `줄=5 오류=2 총_ms=145`, `INFO=3`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=log-analyzer)

## 레슨 14 - TOML과 JSON 설정 (레벨 4/5)

기본 TOML 설정을 읽고, JSON merge patch를 겹쳐 적용하고, 병합된 설정을 출력하세요.

<!-- vis:example id="toml-config" -->

다음이 표시됩니다: `port=9090`, `tls=true`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=toml-config)

## 레슨 15 - 학급 보고서 (종합 과제) (레벨 5/5)

Student 레코드, 선택적 점수, 오류 결과를 결합해 성적이 매겨진 보고서를 만드세요.

<!-- vis:example id="bao-cao-lop" -->

다음이 표시됩니다: `민준: 9점 (우수)`, `도윤: 8점 (양호)`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=bao-cao-lop)

## 레슨 16 - 레코드와 with 업데이트 (레벨 3/5)

필드 세 개 레코드를 정의하고, {...}로 값을 만들고, 함수로 가격 합계를 내고, with로 업데이트하세요.

<!-- vis:example id="ban-ghi-with" -->

다음이 표시됩니다: `티셔츠: 120 x 3 = 360`, `티셔츠: 120 x 5 = 600`, `원본은 아직 3개`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=ban-ghi-with)

## 레슨 17 - Result로 통제하는 오류 (레벨 3/5)

충돌(crash) 대신 Ok나 Err를 반환하는 데 Result[T, E]를 사용하세요. 이 레슨은 match로 처리하는 방식을 보여 줍니다.

<!-- vis:example id="ket-qua-result" -->

다음이 표시됩니다: `10 / 2: Ok = 5`, `7 / 0: Err = 0으로 나눌 수 없음 (분자 = 7)`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=ket-qua-result)

## 레슨 18 - 열거형과 조건부 match (레벨 4/5)

데이터를 담은 변형(variant)을 가진 도형 열거형을 정의하고(변형 하나, 필드 둘), match로 넓이를 계산하세요.

<!-- vis:example id="enum-match" -->

다음이 표시됩니다: `12.56`, `큰 원 (r=20)`, `정사각형 4 x 4`, `비어 있음`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=enum-match)

## 레슨 19 - 클로저와 고차 함수 (레벨 4/5)

람다는 바깥 변수를 캡처해 함수 값으로 map/filter/reduce에 전달됩니다. 이 예제는 리스트 합계를 내고 집합(set)으로 중복을 제거합니다.

<!-- vis:example id="closure-ham-bac-cao" -->

다음이 표시됩니다: `factor=3를 곱함: [3, 6, 9, 12, 15, 18]`, `합계 (reduce + lambda): 21`, `빈도 민준=3, 서연=2, 지우=1`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=closure-ham-bac-cao)

## 레슨 20 - spawn/await async (레벨 4/5)

spawn으로 작업을 만들고 await로 기다려 값이 작업을 통해 흐르는 모습을 확인하세요. 예제 파일 자체가 각 단계를 설명합니다.

<!-- vis:example id="bat-dong-bo-async" -->

다음이 표시됩니다: `작업 2개 생성됨`, `결과 t1 = 10`, `합계 = 30`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=bat-dong-bo-async)

## 레슨 21 - trait와 impl (레벨 5/5)

메서드가 하나인 trait를 선언하세요. 서로 다른 두 타입이 impl Trait for Type으로 구현하고 둘 다 Show를 도출합니다.

<!-- vis:example id="trait-impl" -->

다음이 표시됩니다: `민준: 9점`, `수지 선생님은 수학 과목을 가르침`, `학생: 민준: 9점`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=trait-impl)

## 레슨 22 - dyn Trait으로 동적 디스패치 (레벨 5/5)

`list[dyn Showable]`에는 학생과 교사가 모두 들어갑니다. 루프는 구체 타입을 구분하지 않고 `render()`를 호출하고, `dyn Showable`을 받는 함수 하나가 타입별 함수 둘을 대신합니다.

<!-- vis:example id="dyn-trait" -->

다음이 표시됩니다: `민준: 9점`, `수지 선생님은 수학 과목을 가르침`, `소개: 민준: 9점`, `그룹 인원: 2`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=dyn-trait)

## 레슨 23 - chan 채널 (레벨 5/5)

`produce` 작업은 `chan[int](4)` 채널로 값 세 개를 보내고 `close()`를 호출합니다. 메인은 `recv()`로 FIFO 순서대로 받아 `None`이 올 때까지 합산합니다.

<!-- vis:example id="kenh-chan" -->

다음이 표시됩니다: `받음 10`, `3개 받음, 합계 = 60`.

[플레이그라운드에서 이 레슨 실행](https://viscript.vifast.org/ko/playground?lesson=kenh-chan)

---

## `v0.13.0` 참고 사항(2026-12-19 릴리스)

위 레슨 외에 `v0.13.0`에는 다음이 추가되었습니다([`../../SPEC.md`](../../SPEC.md),
[`../../vi/nang-cap-0.12-len-0.13.md`](../../vi/nang-cap-0.12-len-0.13.md) 참조):

- `std/time`: `time.zone_offset(ms, tz)` / `time.format_rfc3339_zone(ms, tz)`로 IANA/DST 지원(TZif 읽기;
  tzdb 없음/Windows/WASI ⇒ `Err`; 일등 시민 `datetime`/`instant`/`timezone` 타입은 아직 없음).
- `stream[T]`: 핵심 메서드 22개(`flat_map`, `take_while`, `drop_while`, `enumerate`, `chain`, `zip`,
  `fold`, `any`, `all`, `find`, `last`, `nth` 추가, `ST-1415`의 `try_collect`/`try_for_each`
  (`stream[Result[T,E]]`의 `Err`에서 조기 종료); `ST-1423`부터 `flat_map`은 `stream[U]`를 반환하는 콜백도 지연 평탄화).
- `type`/`enum`의 `derives Default, Ord, Hash`: `T.default()`/`T.default[int]()`, `x.cmp(y)`, `x.hash()`,
  bound `[T: Ord]`/`[T: Hash]`; `#[default]` 없음; `float`/`fn`은 `Ord`/`Hash`에서 거부.
- `vis run --profile <파일>`은 런타임 후 한 줄 JSON 프로파일 기록(최소 subset, DAP/coverage 없음).
