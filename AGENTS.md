# K-Terminal 에이전트 가이드

K-Terminal은 Rust 코어 `kterm-core`(저장소 루트 `src/`)와 얇은 Android API 24+ 네이티브 UI(`android/`)로 구성된 조회 전용 시세·거시경제 모니터입니다.
모든 변경에서 저사양 구형 기기의 성능과 메모리 사용량을 최우선으로 고려합니다. 기여 절차는 [CONTRIBUTING.md](CONTRIBUTING.md)를 참고하세요.

## 빌드와 테스트

### Rust와 CI (저장소 루트)

[`.github/workflows/ci.yml`](.github/workflows/ci.yml)은 `main` push와 모든 pull request에서 아래 검사를 실행합니다.

```bash
rustfmt --edition 2021 --check src/volume_profile.rs
cargo clippy --locked --all-targets
cargo test --locked
bash .github/scripts/guard_pii.sh
bash .github/scripts/guard_remove_all_views.sh
```

- 포맷 검사는 현재 `src/volume_profile.rs`에만 적용되며, Clippy는 기존 경고를 허용합니다.
- CI는 Android 빌드·테스트·Lint를 실행하지 않으므로 Android 변경 시 아래 명령을 로컬에서 실행합니다.

### Android NDK 크로스 빌드

Rust(`rustup`), Android SDK, Android NDK(r27, API 24 툴체인), JDK 17이 필요합니다.

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi

# 최초 1회: 로컬 전용 설정 파일 생성 (커밋되지 않음)
cp .cargo/config.toml.example .cargo/config.toml
# .cargo/config.toml의 <ANDROID_NDK_HOME>을 NDK 경로로 바꿉니다.
# Linux에서는 prebuilt 폴더명을 darwin-x86_64에서 linux-x86_64로 바꿉니다.

cargo build --release --target aarch64-linux-android
cargo build --release --target armv7-linux-androideabi
mkdir -p android/app/src/main/jniLibs/arm64-v8a android/app/src/main/jniLibs/armeabi-v7a
cp target/aarch64-linux-android/release/libkterm_core.so android/app/src/main/jniLibs/arm64-v8a/
cp target/armv7-linux-androideabi/release/libkterm_core.so android/app/src/main/jniLibs/armeabi-v7a/
```

### Android 단위 테스트, Lint, APK

저장소 루트에서 실행합니다.

```bash
cd android
./gradlew testDebugUnitTest lintDebug
./gradlew lintDebug assembleDebug
```

- `minSdk = 24`(Android 7.0)를 유지하고, Lint 리포트의 `NewApi`를 0건으로 유지합니다.
- 단위 테스트는 `android/app/src/test/`에 있습니다.

### 실기기 확인 (`android/`에서)

```bash
adb install -r app/build/outputs/apk/debug/app-debug.apk
adb shell dumpsys meminfo com.kterminal.app
adb shell dumpsys gfxinfo com.kterminal.app reset
adb shell dumpsys gfxinfo com.kterminal.app
```

프레임 카운터를 초기화한 뒤 앱을 약 12초 조작하고 측정합니다.

## 개발 규칙

### 선별 TDD

- **Tier 1:** 코어 로직, 파서, 포매터, API 계약, 버그 수정은 실패하는 테스트를 먼저 작성하고 실패를 확인한 뒤 구현합니다. Mock과 fixture는 빈 응답을 포함해 실제 API 응답과 일치해야 합니다.
- **Tier 2:** UI 레이아웃과 컴포넌트는 구현 후 핵심 경로에 테스트를 추가하고 스모크 테스트를 실행합니다.
- **Tier 3:** 문서 변경은 테스트 작성 대상에서 제외합니다.
- **2회 반복 규칙:** 같은 유형의 실수가 두 번 발견되면 문서에만 추가하지 말고 가장 강한 자동 검사(타입, Lint, 테스트, CI)로 재발을 막습니다. 일시적 예외에는 승인자 및 만료 조건을 기록합니다.

### 디자인

- UI/UX 시안, 화면 변경, 공개할 스크린샷은 사용자에게 전달하거나 PR을 머지하기 전에 디자인 검수를 통과해야 합니다.
- 블랙 캔버스(`#000000`), 앰버 포인트, 상승 빨강 / 하락 파랑, 평면 레이아웃, 고정폭 숫자를 유지합니다.
- 화면은 명령어 없이 이해할 수 있어야 하며, 가로 거치 화면에서 글자와 컨트롤이 겹치거나 잘리지 않게 합니다.

### 저사양 성능

- 차트 `onDraw`에서는 객체를 할당하지 않습니다. `Paint`, `RectF`, 버퍼를 미리 만들어 재사용합니다.
- JSON 파싱, 네트워크 호출, 무거운 JNI 계산은 UI 스레드에서 실행하지 않고 백그라운드에서 처리합니다(`DetailJsonParser` 참고). 꺼진 오버레이의 계산과 그리기는 건너뜁니다.
- 시세 갱신과 차트 같은 핫패스에서는 기존 뷰를 갱신하고 `removeAllViews()`를 새로 추가하지 않습니다.
- Kotlin, XML, `RecyclerView`, Canvas를 사용하고 Jetpack Compose와 WebView는 추가하지 않습니다.
- 구형 기기에서 RAM 45 MB 이하를 목표로 하며, 성능에 영향을 주는 변경은 실기기에서 메모리와 프레임을 확인합니다.

### 보안

- 네트워크 요청과 외부 링크는 HTTPS만 사용하고, 리다이렉트 대상을 제한합니다. `rustls`와 번들 루트 인증서의 TLS 검증을 유지합니다.
- 원격 응답에는 크기 상한과 타임아웃을 적용합니다. 기사 미리보기의 `MAX_BODY_BYTES`(256 KB)를 참고하세요.
- 매니페스트 권한은 `INTERNET`으로, `exported="true"` 컴포넌트는 런처인 `MainActivity`로 최소화합니다. 외부에서 받는 Intent 값은 검증하며 `android:allowBackup="false"`를 유지합니다.
- JNI 함수는 `catch_unwind`로 감싸고 앱 코드에 `unsafe`를 추가하지 않습니다.
- API 키, 토큰, 개인키, 키스토어, `.env` 파일을 커밋하지 않습니다. 코드, 이슈, PR, 스크린샷에 개인정보와 로컬 경로를 남기지 않습니다.

### 승인 게이트

- 머지, 릴리스, 배포, 유료 API 사용이나 결제는 메인테이너의 명시적 승인 후에만 진행합니다.
- 이 앱은 조회 전용입니다. 실계좌 주문, 매매 실행, 브로커 로그인 기능은 추가하지 않습니다.
