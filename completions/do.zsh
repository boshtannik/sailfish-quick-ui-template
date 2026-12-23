#compdef do ./do
_quick_do_complete() {
    local -a commands
    commands=(
        'check:backend/compiler tests and workspace static checks'
        'dev:build + run the app on PC'
        'qui:generate/open .qui component documentation'
        'rpm:build or deploy an aarch64 RPM'
        'help:show command help'
        'completion:print shell completion script'
    )
    if (( CURRENT == 2 )); then
        _describe 'command' commands
        return
    fi
    case $words[2] in
        qui)
            if (( CURRENT == 3 )); then
                _values 'qui command' documentation help
            elif [[ $words[3] == documentation ]]; then
                _arguments '--print[print Markdown to stdout]' '(-o --output)'{-o,--output}'[write Markdown to file]:file:_files'
            fi
            ;;
        rpm)
            if (( CURRENT == 3 )); then
                _values 'rpm command' build deploy
            elif [[ $words[3] == build ]]; then
                _arguments '--bin[binary name]:name:' '--dry-run[print commands without running]'
            elif [[ $words[3] == deploy ]]; then
                _arguments '--sshlogin[user@host]:login:' '--sshpass[device password]:password:' '--shhpass[device password]:password:' '--bin[binary name]:name:' '--dry-run[print commands without running]'
            fi
            ;;
        dev)
            _arguments '--backend[backend]:backend:(sdl2 sdl native)' '--bin[binary name]:name:' '--dry-run[print commands without running]'
            ;;
        check)
            _arguments '--dry-run[print commands without running]'
            ;;
        completion)
            _values 'shell' bash zsh fish
            ;;
    esac
}
compdef _quick_do_complete do
compdef _quick_do_complete ./do
