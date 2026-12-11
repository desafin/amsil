# 파일과 로그

[English](../en/files.md)

## 파일이 놓이는 곳

| 무엇 | 위치 |
|---|---|
| 프로젝트 | 직접 정한 곳의 `이름.amsil` 파일 하나 |
| 설정 (언어, 밝기 모드, 최근 프로젝트) | `~/.config/amsil/config.toml` |
| 직접 만든 프리셋 | `~/.config/amsil/presets/*.toml` |
| AI 모델 | `~/.local/share/amsil/models/` (`AMSIL_MODELS`로 바꿀 수 있다) |
| 로그 | `~/.local/state/amsil/log.txt` |
| 설치한 프로그램 (`install.sh`) | `~/.local/lib/amsil/`, 명령은 `~/.local/bin/amsil`, 메뉴 항목은 `~/.local/share/applications/amsil.desktop`, 아이콘은 `~/.local/share/icons/hicolor/` |
| 스크린샷 (F12) | 프로젝트 파일 옆의 `스크린샷` 폴더 (영어 화면에서는 `screenshots`). 프로젝트를 열지 않았을 때는 `~/.config/amsil/` 안에 만든다 |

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
- Linux 전용이다.
- 화면의 언어를 고른 적이 없으면 시스템 언어를 따른다 (한국어 로캘이면 한국어, 그 밖에는 영어).

[← 사용 안내](index.md)
