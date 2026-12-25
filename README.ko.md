<div align="center">

<img src="https://raw.githubusercontent.com/elfenomenokim/host-pressure/main/docs/logo.svg" width="96" height="96" alt="바늘이 한계 가까이 간 압력계 로고">

# host-pressure

**지금 하나 더 돌려도 될까? 명령 하나가 ok, busy, overloaded로 답합니다.**

[English](https://github.com/elfenomenokim/host-pressure/blob/main/README.md) · [설치](#설치) · [처음 써 보기](#처음-써-보기) · [자세한 설명](https://github.com/elfenomenokim/host-pressure/blob/main/docs/ko/reference.md)

[![PyPI](https://img.shields.io/pypi/v/host-pressure)](https://pypi.org/project/host-pressure/) [![tests](https://github.com/elfenomenokim/host-pressure/actions/workflows/tests.yml/badge.svg)](https://github.com/elfenomenokim/host-pressure/actions/workflows/tests.yml) [![라이선스](https://img.shields.io/github/license/elfenomenokim/host-pressure)](https://github.com/elfenomenokim/host-pressure/blob/main/LICENSE)

</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/elfenomenokim/host-pressure/main/docs/demo/dark.gif">
    <img src="https://raw.githubusercontent.com/elfenomenokim/host-pressure/main/docs/demo/light.gif" width="650" alt="지어낸 측정값으로 녹화한 화면: 상태 한 줄, ok 판정, 반복 출력">
  </picture>
</p>

빌드가 세 개 돌고, 하나는 시간 초과가 났는데, 네 번째를 시작하려는 순간에 씁니다. CPU, 메모리, 부하, 디스크와 운영체제의 압력 신호를 읽고 지금 시작해도 되는지 알려 줍니다.

이렇게 씁니다.

- `host-pressure`를 실행하면 CPU, 메모리, 스왑, 압력이 한 줄에 나옵니다.
- `host-pressure check`는 ok, busy, overloaded 가운데 하나로 답하고 종료 코드 0, 1, 2를 남깁니다.
- `host-pressure wait --until ok && make`는 여유가 생기면 빌드를 시작합니다(맥, 리눅스).

## 다른 점

- **화면이 아니라 답을 줍니다.** `busy: memory 91% >= 85%`처럼 판정에 이유가 붙습니다.
- **사용률만 보지 않고 압력을 봅니다.** 맥의 메모리 압력과 리눅스의 PSI(일이 밀려 기다린 시간)를 다른 프로그램 없이 커널에서 읽습니다.
- **스크립트가 바로 씁니다.** 종료 코드, JSON, `--format`으로 만든 상태 표시줄 한 줄로 받습니다.
- **상태 표시줄에 넣어도 빠릅니다.** M5 Pro에서 `host-pressure --no-sample`은 5ms 만에 답했습니다([잰 방법](https://github.com/elfenomenokim/host-pressure/blob/main/docs/ko/reference.md#측정)).
- **CPU 값이 항상 나옵니다.** 지난 호출과 비교해 구하고, 처음 한 번은 잠깐 재서 구합니다.

어느 프로세스가 자원을 쓰는지 찾으려면 `top`이나 `htop`이 맞습니다. 파이썬 안에서 프로세스별 정보가 필요하면 [psutil](https://github.com/elfenomenokim/host-pressure/blob/main/docs/ko/reference.md#host-pressure와-psutil)을 쓰세요.

## 설치

```sh
pipx install host-pressure
```

`uv tool install host-pressure`나 가상환경 안의 `pip install host-pressure`도 됩니다. 맥에 pipx가 없으면 `brew install pipx`로 먼저 설치하세요. Python 3.9 이상이 필요합니다. 애플 실리콘 맥, 리눅스(ARM), 윈도우 11에서 돌려 봤습니다.

## 처음 써 보기

**1. 위 명령으로 설치합니다.**

**2. 지금 컴퓨터 상태를 봅니다.**

```sh
host-pressure
```

`CPU 16% MEM 72% SWAP 1.5G pressure normal` 같은 한 줄이 내 컴퓨터 값으로 나옵니다.

**3. 시작해도 되는지 묻습니다.**

```sh
host-pressure check
```

`ok`면 시작하면 됩니다. `busy`나 `overloaded`는 이유가 함께 나옵니다. `busy`가 나오는 것을 보려면 기준을 낮춰 보세요. `host-pressure check --memory-busy 10`

**4. 작업이 도는 동안 지켜봅니다.** Ctrl+C로 끝냅니다.

```sh
host-pressure --watch 1
```

코딩 에이전트를 쓴다면 "무거운 빌드 전에 `host-pressure check`를 돌리고, ok가 아니면 기다려"라고 시키세요. `.claude/skills/host-pressure/`에 복사해 쓰는 [스킬 파일](https://github.com/elfenomenokim/host-pressure/blob/main/skill/host-pressure/SKILL.md)도 있습니다.

## 알아 둘 것

- **한 번 재는 도구이지 감시 도구가 아닙니다.** 지난 CPU 카운터만 저장하고 알림은 보내지 않습니다. 지금 ok라고 한 시간 뒤도 ok는 아닙니다.
- **`n/a`는 0이 아닙니다.** 운영체제가 주지 않은 값은 비워 둡니다. 첫 호출은 1초쯤 걸릴 수 있습니다.
- **윈도우는 보는 값이 적습니다.** 부하 평균과 온도가 없고, 압력 신호는 메모리만 봅니다. CPU, 메모리, 디스크 기준은 똑같이 적용합니다.
- **메모리 비율은 psutil과 다릅니다.** 활성 상태 보기의 "사용된 메모리"처럼 앱, 와이어드, 압축 메모리를 셉니다. 다른 도구의 기준값을 그대로 옮기지 마세요.
- **인텔 맥과 x86 리눅스는 돌려 보지 않았습니다.** 설치용 패키지는 올려 두었습니다.

[옵션, 판정 기준, 파이썬 라이브러리, 측정값, 전체 한계](https://github.com/elfenomenokim/host-pressure/blob/main/docs/ko/reference.md) · [바뀐 점](https://github.com/elfenomenokim/host-pressure/blob/main/CHANGELOG.md) · [기여](https://github.com/elfenomenokim/host-pressure/blob/main/CONTRIBUTING.md)

---

무리하게 하나 더 돌리는 걸 막아 줬다면 별 하나 눌러 주세요. 다른 사람이 찾기 쉬워집니다. 내 컴퓨터에서 값이 이상하면 [이슈](https://github.com/elfenomenokim/host-pressure/issues)로 알려 주세요.

[MIT](https://github.com/elfenomenokim/host-pressure/blob/main/LICENSE)
