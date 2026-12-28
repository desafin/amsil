# 파일과 로그

[English](../en/files.md)

## 파일이 놓이는 곳

| 무엇 | Linux | Windows |
|---|---|---|
| 프로젝트 | 직접 정한 곳의 `이름.amsil` 파일 하나 | 같다 |
| 설정 (언어, 밝기 모드, 최근 프로젝트) | `~/.config/amsil/config.toml` | `%APPDATA%\amsil\config.toml` |
| 직접 만든 프리셋 | `~/.config/amsil/presets/*.toml` | `%APPDATA%\amsil\presets\*.toml` |
| AI 모델 | `~/.local/share/amsil/models/` | `%LOCALAPPDATA%\amsil\models\` |
| 로그 | `~/.local/state/amsil/log.txt` | `%LOCALAPPDATA%\amsil\log.txt` |
| 저장된 미리보기 (사진마다 작은 그림 하나. 지워도 된다) | `~/.cache/amsil/previews/` | `%LOCALAPPDATA%\amsil\cache\previews\` |
| 설치한 프로그램 | `install.sh`가 `~/.local/lib/amsil/`에 둔다. 명령은 `~/.local/bin/amsil`, 메뉴 항목은 `~/.local/share/applications/amsil.desktop`, 아이콘은 `~/.local/share/icons/hicolor/` | 설치하지 않는다. zip을 푼 폴더가 프로그램이다 |
| 스크린샷 (F12) | 프로젝트 파일 옆의 `스크린샷` 폴더 (영어 화면에서는 `screenshots`). 프로젝트를 열지 않았을 때는 설정 폴더 안에 만든다 | 같다 |

- AI 모델의 위치는 환경 변수 `AMSIL_MODELS`로 바꿀 수 있다.
- Windows의 `%APPDATA%`는 보통 `C:\Users\이름\AppData\Roaming`, `%LOCALAPPDATA%`는 `C:\Users\이름\AppData\Local`이다. 탐색기 주소 칸에 `%LOCALAPPDATA%\amsil`을 그대로 넣으면 열린다.
- 아래부터는 Linux의 위치로 적는다. Windows에서는 이 표의 위치로 읽으면 된다.

## 저장된 미리보기

사진을 열면 RAW를 읽어 현상하는 데 몇 초가 걸린다. 그동안 빈 화면 대신 그림을 먼저 보여 준다.

- 전에 연 적이 있고 보정이 그때와 같은 사진은 저장해 둔 미리보기를 바로 띄운다.
- 처음 여는 사진이나 보정이 달라진 사진은 절반 크기로 빠르게 만든 그림을 먼저 띄운다. 마스크와 피부 보정, 노이즈 제거, 캡처 샤픈은 이 그림에 들어가지 않는다.
- 어느 쪽이든 정식 미리보기가 다 되면 그것으로 바뀐다.

저장된 미리보기는 긴 변 1,600화소의 작은 그림이고, 사진 폴더가 아니라 `~/.cache/amsil/previews/`에 사진마다 하나씩 둔다. 전체가 1GB를 넘으면 다음에 켤 때 오래된 것부터 지운다. 폴더를 통째로 지워도 문제없다 (다음에 열 때 다시 만든다). 사진의 축소본이 들어 있으니 컴퓨터를 남과 함께 쓴다면 알아 둔다.

## 로그

문제가 생겼을 때 원인을 볼 수 있도록, 일어난 일을 파일 하나에 남긴다. 창의 **[로그 열기]** 를 누르면 열린다. 명령행으로 쓸 때도 같은 파일에 남는다. 로그는 화면의 언어와 상관없이 영어로 쓴다 (다른 사람에게 보여 주거나 오류 문구로 검색하기 쉽게). 화면과 명령행의 안내는 그대로 고른 언어로 나온다.

```
2026-11-18 15:19:49 [info] Amsil 0.2.0 started: 사진폴더 출력폴더
2026-11-18 15:19:50 [info] Export started: 3 photos (3 at a time, quality 55)
2026-11-18 15:19:52 [error] Failed: 사진폴더/broken.ARW: Unsupported or damaged RAW file (…)
2026-11-18 15:19:58 [info] Export finished: done 2, skipped 0, failed 1 (8.1 s)
```

- 1MB를 넘으면 다음에 켤 때 `log.old.txt`로 옮기고 새로 시작한다.
- 사진 파일의 경로가 들어 있다. 다른 사람에게 보낼 때는 한번 훑어본다.

## 알아 둘 것

- Sony DSLR-A900의 ARW로만 확인했다. RAW 읽기는 rawler가 하므로 rawler가 지원하는 다른 Bayer 센서 카메라도 읽을 수 있지만 확인하지는 않았다. 색은 A900의 카메라 JPEG에 맞춰 두었다.
- Linux와 Windows에서 돈다. macOS는 지원하지 않는다.
- GNOME(Wayland)에서는 창 제목이 프로젝트 이름 없이 `Amsil`로만 나온다. 그 환경의 제목 표시줄이 한글을 그리지 못해서다. 프로젝트 이름은 창 안 왼쪽 위에 있다.
- 화면의 언어를 고른 적이 없으면 시스템 언어를 따른다 (한국어 로캘이면 한국어, 그 밖에는 영어).

[← 사용 안내](index.md)
