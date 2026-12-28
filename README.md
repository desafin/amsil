<img src="assets/icon/amsil-128.png" width="96" alt="암실 아이콘: 붉은 안전등 아래의 인화지">

# 암실 (amsil)

**한국어** | [English](README.en.md)

카메라 RAW 사진을 한꺼번에 보정해 용량이 작은 HEIF(HEVC 10-bit)나 어디서나 보이는 JPEG로 내보내는 사진 현상 프로그램입니다. Linux와 Windows에서 씁니다.

![암실의 작업 화면: 왼쪽에 사진 목록, 가운데에 미리보기, 오른쪽에 프리셋과 보정 패널](assets/screenshots/workspace.jpg)

## 빠른 시작

[릴리스 페이지](https://github.com/desafin/amsil/releases)에서 묶음을 받아 풀고 실행합니다.

**Linux** (`amsil-<버전>-linux-x86_64.tar.gz`)

```sh
tar xf amsil-*-linux-x86_64.tar.gz
cd amsil-*-linux-x86_64
./fetch-models.sh   # 선택 사항: AI 모델 받기 (약 420MB)
./amsil             # 바로 실행
./install.sh        # 또는 설치: 프로그램 메뉴와 amsil 명령 (~/.local, 지금 사용자만)
```

**Windows** (`amsil-<버전>-windows-x86_64.zip`)

1. zip을 풉니다 (마우스 오른쪽 → 압축 풀기).
2. 선택 사항: `fetch-models.cmd`를 두 번 눌러 AI 모델을 받습니다 (약 420MB).
3. `amsil.exe`를 두 번 눌러 실행합니다. ([처음 실행할 때 나오는 경고](docs/ko/getting-started.md#windows))

64비트 Linux(Ubuntu 24.04 이상 또는 비슷한 시기의 배포판 권장)와 64비트 Windows(Windows 11에서 확인)에서 씁니다. macOS는 지원하지 않습니다. AI 모델을 받지 않아도 기본 현상과 내보내기는 쓸 수 있습니다.

그다음은 모두 프로그램 안에서 합니다. 위쪽의 **[도움말]**(F1)이 첫 단계를 안내합니다.

## 첫 변환

1. **[새 프로젝트]** 로 프로젝트 파일(`이름.amsil`)을 만듭니다. ([자세히](docs/ko/getting-started.md#첫-변환))
2. **[폴더 가져오기]** 로 RAW 사진 폴더를 가져옵니다. 왼쪽에 사진 목록이 뜹니다. ([자세히](docs/ko/getting-started.md#화면-구성))
3. 사진을 고르고 오른쪽 패널에서 프리셋을 적용합니다. ([자세히](docs/ko/adjust.md#프리셋과-세부-보정))
4. **[출력 폴더…]** 와 형식(HEIF 또는 JPEG)을 정한 뒤 **[전체 내보내기]** 를 누릅니다. ([자세히](docs/ko/export.md#출력-폴더))

사진 원본은 바꾸지 않고, 보정 내용은 누를 때마다 프로젝트 파일에 저장됩니다.

## 주요 기능

- **작은 결과물:** 테스트에서 2,400만 화소 사진 309장(RAW 11GB)을 HEIF 약 840MB로 내보냈습니다. ([품질](docs/ko/export.md#품질-heif))
- **JPEG 내보내기:** 웹이나 디스코드처럼 HEIF 미리보기가 안 되는 곳에 올릴 사진은 JPEG로 내보냅니다. ([형식](docs/ko/export.md#형식))
- **빠른 일괄 처리:** CPU 코어를 활용해 여러 장을 처리하고, 메모리에 따라 동시 작업 수를 조절합니다. ([내보내기](docs/ko/export.md#선택-내보내기와-전체-내보내기), [명령행 도구](docs/ko/cli.md))
- **간편한 보정:** 프리셋과 전후 비교를 제공하며, 사진 종류에 맞는 프리셋도 추천합니다. ([보정](docs/ko/adjust.md), [프리셋 추천](docs/ko/adjust.md#프리셋-추천))
- **RAW 선명도:** 캡처 샤픈으로 카메라 JPEG만큼의 세부를 살립니다. ([선명도와 노이즈](docs/ko/sharpen-denoise.md))
- **로컬 AI:** 프리셋 추천, 노이즈 제거, 마스크, 피부 보정은 내려받은 모델을 이 컴퓨터에서 실행합니다. 사진은 외부로 전송되지 않습니다. ([AI 모델과 출처](docs/ko/ai-models.md))

## 사용 안내

| 문서 | 내용 |
|---|---|
| [사용 안내 홈](docs/ko/index.md) | 모든 페이지의 목록 |
| [시작하기](docs/ko/getting-started.md) | 실행, 첫 변환, 화면 구성, 조작, 도움말 창, 단축키 |
| [보정](docs/ko/adjust.md) | 프리셋과 세부 보정, 프리셋 추천과 만들기, LUT, 마스크, 피부 보정, 프레임 |
| [선명도와 노이즈](docs/ko/sharpen-denoise.md) | 캡처 샤픈, 샤픈 영역 보기, 카메라 JPEG와 비교, 노이즈 제거 |
| [내보내기](docs/ko/export.md) | 출력 폴더, 선택·전체 내보내기, 형식(HEIF/JPEG), 품질과 16MB 규칙, 결과 파일 |
| [파일과 로그](docs/ko/files.md) | 파일이 놓이는 곳, 로그, 알아 둘 것 |
| [명령행 도구](docs/ko/cli.md) | 폴더 변환 및 전체 옵션 |
| [AI 모델과 출처](docs/ko/ai-models.md) | 모델, 출처, 라이선스 및 내려받기 정보 |
| [소스 빌드](BUILD.md) | 개발 환경과 빌드 방법 |
| [구조](ARCHITECTURE.md) | 코드가 나뉜 방식과 사진 한 장의 처리 과정 (그림 포함) |
| [오픈소스 고지](THIRD-PARTY.md) | 배포물에 포함된 오픈소스 구성요소 |

자주 쓰는 단축키 ([전체 표](docs/ko/getting-started.md#단축키)):

| 키 | 하는 일 |
|---|---|
| `F1` | 도움말 열기 |
| `↑ / ↓` | 앞뒤 사진으로 가기 |
| `Ctrl+A` | 사진 전체 선택 |
| `휠` / `두 번 누르기` | 미리보기 확대·축소 / 창에 맞춤 ↔ 100% |
| `F12` | 창을 그림으로 저장 |

## 라이선스

암실은 GPL-3.0-or-later를 따릅니다. 자세한 내용은 [LICENSE](LICENSE)를 참고하세요. 포함된 나눔고딕 글꼴([라이선스](assets/fonts/OFL.txt))과 Noto Sans CJK KR 글꼴([라이선스](assets/fonts/OFL-NotoSansCJK.txt))은 SIL Open Font License를 따릅니다.
