#!/usr/bin/env python3
"""Обновляет листинги в отчётах: перезапускает команды и подставляет их настоящий вывод.

В README.md работы листингом считается блок ```bash, первая строка которого
начинается с `$ cargo` (можно с конвейером перед ним: `$ printf ... | cargo run ...`).
Команда выполняется из корня workspace, всё после первой строки блока заменяется
выводом. Для `cargo test` берётся и stderr (строки `Running ...`/`Doc-tests`),
сообщения о компиляции отбрасываются, время выполнения обнуляется.

    scripts/listings.py            все работы
    scripts/listings.py lb3 lb7    выбранные работы
"""

import pathlib
import re
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
BLOCK = re.compile(r"```bash\n(\$ [^\n]*cargo [^\n]*)\n(.*?)```", re.S)
CARGO_NOISE = re.compile(r"^\s+(Compiling|Finished|Blocking|Checking|Building|Fresh) ")


def run(cmdline: str) -> str:
    cmd = cmdline[2:]
    if " test" in cmd:
        # stderr Cargo (`Running ...`, `Doc-tests`) идёт вперемешку с выводом тестов.
        proc = subprocess.run(cmd + " 2>&1", shell=True, cwd=ROOT, capture_output=True, text=True)
        lines = [l for l in proc.stdout.splitlines() if not CARGO_NOISE.match(l)]
        out = "\n".join(lines)
        out = re.sub(r"finished in \d+\.\d+s", "finished in 0.00s", out)
        out = re.sub(r"-[0-9a-f]{16}\)", "-…)", out)
    else:
        proc = subprocess.run(cmd, shell=True, cwd=ROOT, capture_output=True, text=True)
        out = proc.stdout + (proc.stderr if proc.returncode != 0 else "")
    return out.strip("\n") + "\n"


def update(readme: pathlib.Path) -> None:
    text = readme.read_text()
    count = 0

    def repl(m: re.Match) -> str:
        nonlocal count
        count += 1
        return f"```bash\n{m.group(1)}\n{run(m.group(1))}```"

    readme.write_text(BLOCK.sub(repl, text))
    print(f"{readme.relative_to(ROOT)}: листингов обновлено {count}")


def main() -> None:
    labs = sys.argv[1:] or sorted(p.name for p in ROOT.glob("lb*") if p.is_dir())
    subprocess.run(["cargo", "build", "-q", "--workspace", "--all-targets"], cwd=ROOT, check=True)
    for lab in labs:
        readme = ROOT / lab / "README.md"
        if readme.exists():
            update(readme)


if __name__ == "__main__":
    main()
