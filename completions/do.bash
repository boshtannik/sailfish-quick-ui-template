_quick_do_complete() {
    local cur prev first second opts
    cur="${COMP_WORDS[COMP_CWORD]}"
    prev="${COMP_WORDS[COMP_CWORD-1]}"
    first="${COMP_WORDS[1]:-}"
    second="${COMP_WORDS[2]:-}"

    if [[ ${COMP_CWORD} -eq 1 ]]; then
        COMPREPLY=( $(compgen -W "check dev qui rpm help completion" -- "$cur") )
        return 0
    fi

    if [[ ${COMP_CWORD} -eq 2 ]]; then
        case "$first" in
            qui) COMPREPLY=( $(compgen -W "documentation help" -- "$cur") ); return 0 ;;
            rpm) COMPREPLY=( $(compgen -W "build deploy" -- "$cur") ); return 0 ;;
        esac
    fi

    if [[ "$prev" == "--backend" ]]; then
        COMPREPLY=( $(compgen -W "sdl2 sdl native" -- "$cur") )
        return 0
    fi
    if [[ "$prev" == "--output" || "$prev" == "-o" ]]; then
        COMPREPLY=( $(compgen -f -- "$cur") )
        return 0
    fi

    opts=""
    case "$first:$second" in
        check:*) opts="--dry-run" ;;
        dev:*) opts="--backend --bin --dry-run" ;;
        rpm:build) opts="--bin --dry-run" ;;
        rpm:deploy) opts="--sshlogin --sshpass --shhpass --bin --dry-run" ;;
        qui:documentation) opts="--print --output -o" ;;
        completion:*) opts="bash zsh fish" ;;
    esac
    if [[ "$first" == "help" || "$second" == "help" || "$second" == "--help" || "$second" == "-h" ]]; then
        return 0
    fi
    if [[ -n "$opts" && "$cur" == -* || "$first" == "completion" ]]; then
        COMPREPLY=( $(compgen -W "$opts" -- "$cur") )
    fi
    return 0
}
complete -F _quick_do_complete ./do
complete -F _quick_do_complete do
