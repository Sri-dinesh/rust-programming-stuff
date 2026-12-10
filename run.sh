#!/usr/bin/env bash
# Run every program in one week folder.
#
# Usage (from the rust-programming-stuff/ folder):
#   ./run.sh 2     run all programs in week2/ (ex03, ex04, ...)
#   ./run.sh       prompt for a week number (1-14)
#
# Only a week number (1-14) is accepted - individual experiments
# cannot be run through this script anymore.
#
# Note: week14 (web server) runs until you press Ctrl+C.
#       Then test it from another terminal:  curl http://127.0.0.1:8080/

cd "$(dirname "$0")" || exit 1

usage() {
    cat <<'EOF'
Usage: ./run.sh <week>
  <week>   week number only: 1-14 (runs every program in week<week>/)

Examples:
  ./run.sh 2    # all programs in week2/
  ./run.sh      # prompt for a week number
EOF
}

# Sets WEEK if $1 is a week number 1-14, otherwise returns 1.
parse_week() {
    # ^0*... allows leading zeros (02 -> 2); the 1-2 digit limit
    # also rejects huge numbers such as 99999999999999999999.
    if [[ "$1" =~ ^0*([0-9]{1,2})$ ]]; then
        WEEK=$((10#${BASH_REMATCH[1]}))
        (( WEEK >= 1 && WEEK <= 14 ))
        return
    fi
    return 1
}

choice="${1:-}"

if [ "$choice" = "-h" ] || [ "$choice" = "--help" ]; then
    usage
    exit 0
fi

if [ -z "$choice" ]; then
    # No argument: keep asking until a valid week number is entered.
    while :; do
        printf "Enter week number (1-14): "
        if ! read -r choice; then
            echo >&2
            exit 1
        fi
        if parse_week "$choice"; then
            break
        fi
        echo "Invalid week '$choice'. Enter a number 1-14." >&2
    done
elif ! parse_week "$choice"; then
    echo "Invalid week '$choice'. Only week numbers 1-14 are accepted." >&2
    usage >&2
    exit 2
fi

week_dir="week${WEEK}"

if [ ! -d "$week_dir" ]; then
    echo "Folder '$week_dir/' not found." >&2
    exit 1
fi

shopt -s nullglob
files=("$week_dir"/*.rs)

if [ "${#files[@]}" -eq 0 ]; then
    echo "No .rs programs found in '$week_dir/'." >&2
    exit 1
fi

echo
echo "Running all ${#files[@]} program(s) in $week_dir/:"
echo

failed=()

# Every .rs file in the week folder is a Cargo binary named after
# the file (week2/ex03_type_casting.rs -> ex03_type_casting), and
# the array above is already sorted by file name.
for file in "${files[@]}"; do
    bin="$(basename "$file" .rs)"
    echo "=== $file ($bin) ==="
    if ! cargo run --quiet --bin "$bin"; then
        failed+=("$bin")
        echo "FAILED: $bin" >&2
    fi
    echo
done

if [ "${#failed[@]}" -gt 0 ]; then
    echo "Week ${WEEK} finished with errors in: ${failed[*]}" >&2
    exit 1
fi

echo "Week ${WEEK} done: all ${#files[@]} program(s) ran successfully."
