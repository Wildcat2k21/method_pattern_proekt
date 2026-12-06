#!/usr/bin/env bash
# Рендер диаграмм PlantUML: каждый lbN/docs/*.puml → .svg рядом.
# Нужен локальный PlantUML-сервер (docker-образ plantuml/plantuml-server:jetty).
#
#   scripts/uml.sh                        диаграммы всех работ
#   scripts/uml.sh lb3                    диаграммы одной работы
#   scripts/uml.sh path/to/diagram.puml   одна диаграмма
#   PLANTUML_SERVER=http://host:port scripts/uml.sh

set -euo pipefail
cd "$(dirname "$0")/.."

server=${PLANTUML_SERVER:-http://localhost:8080}
curl -sf -o /dev/null "$server/" || { echo "PlantUML-сервер $server недоступен" >&2; exit 1; }

shopt -s nullglob
files=()
if [[ $# -eq 0 ]]; then
    files=(lb*/docs/*.puml)
else
    for arg in "$@"; do
        if [[ -d $arg ]]; then files+=("$arg"/docs/*.puml); else files+=("$arg"); fi
    done
fi

for src in "${files[@]}"; do
    dst="${src%.puml}.svg"
    curl -sf -X POST -H "Content-Type: text/plain; charset=utf-8" \
        --data-binary "@$src" "$server/svg" -o "$dst"
    echo "$dst ($(du -h "$dst" | cut -f1))"
done
