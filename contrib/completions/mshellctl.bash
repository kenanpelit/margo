_mshellctl() {
    local i cur prev opts cmd
    COMPREPLY=()
    if [[ "${BASH_VERSINFO[0]}" -ge 4 ]]; then
        cur="$2"
    else
        cur="${COMP_WORDS[COMP_CWORD]}"
    fi
    prev="$3"
    cmd=""
    opts=""

    for i in "${COMP_WORDS[@]:0:COMP_CWORD}"
    do
        case "${cmd},${i}" in
            ",$1")
                cmd="mshellctl"
                ;;
            mshellctl,audio)
                cmd="mshellctl__subcmd__audio"
                ;;
            mshellctl,bar)
                cmd="mshellctl__subcmd__bar"
                ;;
            mshellctl,bluetooth)
                cmd="mshellctl__subcmd__bluetooth"
                ;;
            mshellctl,brightness)
                cmd="mshellctl__subcmd__brightness"
                ;;
            mshellctl,calendar)
                cmd="mshellctl__subcmd__calendar"
                ;;
            mshellctl,clipboard)
                cmd="mshellctl__subcmd__clipboard"
                ;;
            mshellctl,color)
                cmd="mshellctl__subcmd__color"
                ;;
            mshellctl,completions)
                cmd="mshellctl__subcmd__completions"
                ;;
            mshellctl,custom-refresh)
                cmd="mshellctl__subcmd__custom__subcmd__refresh"
                ;;
            mshellctl,dock)
                cmd="mshellctl__subcmd__dock"
                ;;
            mshellctl,doctor)
                cmd="mshellctl__subcmd__doctor"
                ;;
            mshellctl,eyecare)
                cmd="mshellctl__subcmd__eyecare"
                ;;
            mshellctl,gamemode)
                cmd="mshellctl__subcmd__gamemode"
                ;;
            mshellctl,help)
                cmd="mshellctl__subcmd__help"
                ;;
            mshellctl,hidden-bar)
                cmd="mshellctl__subcmd__hidden__subcmd__bar"
                ;;
            mshellctl,inspect)
                cmd="mshellctl__subcmd__inspect"
                ;;
            mshellctl,layout)
                cmd="mshellctl__subcmd__layout"
                ;;
            mshellctl,lock)
                cmd="mshellctl__subcmd__lock"
                ;;
            mshellctl,log)
                cmd="mshellctl__subcmd__log"
                ;;
            mshellctl,media)
                cmd="mshellctl__subcmd__media"
                ;;
            mshellctl,menu)
                cmd="mshellctl__subcmd__menu"
                ;;
            mshellctl,mtune)
                cmd="mshellctl__subcmd__mtune"
                ;;
            mshellctl,notification)
                cmd="mshellctl__subcmd__notification"
                ;;
            mshellctl,osk)
                cmd="mshellctl__subcmd__osk"
                ;;
            mshellctl,play)
                cmd="mshellctl__subcmd__play"
                ;;
            mshellctl,plugin)
                cmd="mshellctl__subcmd__plugin"
                ;;
            mshellctl,pomodoro)
                cmd="mshellctl__subcmd__pomodoro"
                ;;
            mshellctl,power)
                cmd="mshellctl__subcmd__power"
                ;;
            mshellctl,qr)
                cmd="mshellctl__subcmd__qr"
                ;;
            mshellctl,quit)
                cmd="mshellctl__subcmd__quit"
                ;;
            mshellctl,screenrecord)
                cmd="mshellctl__subcmd__screenrecord"
                ;;
            mshellctl,screenshot)
                cmd="mshellctl__subcmd__screenshot"
                ;;
            mshellctl,session)
                cmd="mshellctl__subcmd__session"
                ;;
            mshellctl,set-wallpaper)
                cmd="mshellctl__subcmd__set__subcmd__wallpaper"
                ;;
            mshellctl,settings)
                cmd="mshellctl__subcmd__settings"
                ;;
            mshellctl,sleep-timer)
                cmd="mshellctl__subcmd__sleep__subcmd__timer"
                ;;
            mshellctl,theme)
                cmd="mshellctl__subcmd__theme"
                ;;
            mshellctl,timer)
                cmd="mshellctl__subcmd__timer"
                ;;
            mshellctl,toast)
                cmd="mshellctl__subcmd__toast"
                ;;
            mshellctl,translate)
                cmd="mshellctl__subcmd__translate"
                ;;
            mshellctl,ufw)
                cmd="mshellctl__subcmd__ufw"
                ;;
            mshellctl,vpn)
                cmd="mshellctl__subcmd__vpn"
                ;;
            mshellctl,wallpaper)
                cmd="mshellctl__subcmd__wallpaper"
                ;;
            mshellctl,wizard)
                cmd="mshellctl__subcmd__wizard"
                ;;
            mshellctl__subcmd__audio,help)
                cmd="mshellctl__subcmd__audio__subcmd__help"
                ;;
            mshellctl__subcmd__audio,input)
                cmd="mshellctl__subcmd__audio__subcmd__input"
                ;;
            mshellctl__subcmd__audio,list)
                cmd="mshellctl__subcmd__audio__subcmd__list"
                ;;
            mshellctl__subcmd__audio,mic)
                cmd="mshellctl__subcmd__audio__subcmd__mic"
                ;;
            mshellctl__subcmd__audio,mic-down)
                cmd="mshellctl__subcmd__audio__subcmd__mic__subcmd__down"
                ;;
            mshellctl__subcmd__audio,mic-mute)
                cmd="mshellctl__subcmd__audio__subcmd__mic__subcmd__mute"
                ;;
            mshellctl__subcmd__audio,mic-up)
                cmd="mshellctl__subcmd__audio__subcmd__mic__subcmd__up"
                ;;
            mshellctl__subcmd__audio,mute)
                cmd="mshellctl__subcmd__audio__subcmd__mute"
                ;;
            mshellctl__subcmd__audio,output)
                cmd="mshellctl__subcmd__audio__subcmd__output"
                ;;
            mshellctl__subcmd__audio,route-next)
                cmd="mshellctl__subcmd__audio__subcmd__route__subcmd__next"
                ;;
            mshellctl__subcmd__audio,status)
                cmd="mshellctl__subcmd__audio__subcmd__status"
                ;;
            mshellctl__subcmd__audio,switch)
                cmd="mshellctl__subcmd__audio__subcmd__switch"
                ;;
            mshellctl__subcmd__audio,switch-mic)
                cmd="mshellctl__subcmd__audio__subcmd__switch__subcmd__mic"
                ;;
            mshellctl__subcmd__audio,volume)
                cmd="mshellctl__subcmd__audio__subcmd__volume"
                ;;
            mshellctl__subcmd__audio,volume-down)
                cmd="mshellctl__subcmd__audio__subcmd__volume__subcmd__down"
                ;;
            mshellctl__subcmd__audio,volume-up)
                cmd="mshellctl__subcmd__audio__subcmd__volume__subcmd__up"
                ;;
            mshellctl__subcmd__audio__subcmd__help,help)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__audio__subcmd__help,input)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__input"
                ;;
            mshellctl__subcmd__audio__subcmd__help,list)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__list"
                ;;
            mshellctl__subcmd__audio__subcmd__help,mic)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__mic"
                ;;
            mshellctl__subcmd__audio__subcmd__help,mic-down)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__mic__subcmd__down"
                ;;
            mshellctl__subcmd__audio__subcmd__help,mic-mute)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__mic__subcmd__mute"
                ;;
            mshellctl__subcmd__audio__subcmd__help,mic-up)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__mic__subcmd__up"
                ;;
            mshellctl__subcmd__audio__subcmd__help,mute)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__mute"
                ;;
            mshellctl__subcmd__audio__subcmd__help,output)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__output"
                ;;
            mshellctl__subcmd__audio__subcmd__help,route-next)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__route__subcmd__next"
                ;;
            mshellctl__subcmd__audio__subcmd__help,status)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__status"
                ;;
            mshellctl__subcmd__audio__subcmd__help,switch)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__switch"
                ;;
            mshellctl__subcmd__audio__subcmd__help,switch-mic)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__switch__subcmd__mic"
                ;;
            mshellctl__subcmd__audio__subcmd__help,volume)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__volume"
                ;;
            mshellctl__subcmd__audio__subcmd__help,volume-down)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__volume__subcmd__down"
                ;;
            mshellctl__subcmd__audio__subcmd__help,volume-up)
                cmd="mshellctl__subcmd__audio__subcmd__help__subcmd__volume__subcmd__up"
                ;;
            mshellctl__subcmd__bar,bottom)
                cmd="mshellctl__subcmd__bar__subcmd__bottom"
                ;;
            mshellctl__subcmd__bar,help)
                cmd="mshellctl__subcmd__bar__subcmd__help"
                ;;
            mshellctl__subcmd__bar,hide)
                cmd="mshellctl__subcmd__bar__subcmd__hide__subcmd__all"
                ;;
            mshellctl__subcmd__bar,hide-all)
                cmd="mshellctl__subcmd__bar__subcmd__hide__subcmd__all"
                ;;
            mshellctl__subcmd__bar,reveal)
                cmd="mshellctl__subcmd__bar__subcmd__reveal__subcmd__all"
                ;;
            mshellctl__subcmd__bar,reveal-all)
                cmd="mshellctl__subcmd__bar__subcmd__reveal__subcmd__all"
                ;;
            mshellctl__subcmd__bar,show)
                cmd="mshellctl__subcmd__bar__subcmd__reveal__subcmd__all"
                ;;
            mshellctl__subcmd__bar,show-all)
                cmd="mshellctl__subcmd__bar__subcmd__reveal__subcmd__all"
                ;;
            mshellctl__subcmd__bar,toggle)
                cmd="mshellctl__subcmd__bar__subcmd__toggle__subcmd__all"
                ;;
            mshellctl__subcmd__bar,toggle-all)
                cmd="mshellctl__subcmd__bar__subcmd__toggle__subcmd__all"
                ;;
            mshellctl__subcmd__bar,top)
                cmd="mshellctl__subcmd__bar__subcmd__top"
                ;;
            mshellctl__subcmd__bar__subcmd__help,bottom)
                cmd="mshellctl__subcmd__bar__subcmd__help__subcmd__bottom"
                ;;
            mshellctl__subcmd__bar__subcmd__help,help)
                cmd="mshellctl__subcmd__bar__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__bar__subcmd__help,hide-all)
                cmd="mshellctl__subcmd__bar__subcmd__help__subcmd__hide__subcmd__all"
                ;;
            mshellctl__subcmd__bar__subcmd__help,reveal-all)
                cmd="mshellctl__subcmd__bar__subcmd__help__subcmd__reveal__subcmd__all"
                ;;
            mshellctl__subcmd__bar__subcmd__help,toggle-all)
                cmd="mshellctl__subcmd__bar__subcmd__help__subcmd__toggle__subcmd__all"
                ;;
            mshellctl__subcmd__bar__subcmd__help,top)
                cmd="mshellctl__subcmd__bar__subcmd__help__subcmd__top"
                ;;
            mshellctl__subcmd__bluetooth,connect)
                cmd="mshellctl__subcmd__bluetooth__subcmd__connect"
                ;;
            mshellctl__subcmd__bluetooth,connect-number)
                cmd="mshellctl__subcmd__bluetooth__subcmd__connect__subcmd__number"
                ;;
            mshellctl__subcmd__bluetooth,disconnect)
                cmd="mshellctl__subcmd__bluetooth__subcmd__disconnect"
                ;;
            mshellctl__subcmd__bluetooth,help)
                cmd="mshellctl__subcmd__bluetooth__subcmd__help"
                ;;
            mshellctl__subcmd__bluetooth,toggle)
                cmd="mshellctl__subcmd__bluetooth__subcmd__toggle"
                ;;
            mshellctl__subcmd__bluetooth__subcmd__help,connect)
                cmd="mshellctl__subcmd__bluetooth__subcmd__help__subcmd__connect"
                ;;
            mshellctl__subcmd__bluetooth__subcmd__help,connect-number)
                cmd="mshellctl__subcmd__bluetooth__subcmd__help__subcmd__connect__subcmd__number"
                ;;
            mshellctl__subcmd__bluetooth__subcmd__help,disconnect)
                cmd="mshellctl__subcmd__bluetooth__subcmd__help__subcmd__disconnect"
                ;;
            mshellctl__subcmd__bluetooth__subcmd__help,help)
                cmd="mshellctl__subcmd__bluetooth__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__bluetooth__subcmd__help,toggle)
                cmd="mshellctl__subcmd__bluetooth__subcmd__help__subcmd__toggle"
                ;;
            mshellctl__subcmd__brightness,down)
                cmd="mshellctl__subcmd__brightness__subcmd__down"
                ;;
            mshellctl__subcmd__brightness,help)
                cmd="mshellctl__subcmd__brightness__subcmd__help"
                ;;
            mshellctl__subcmd__brightness,up)
                cmd="mshellctl__subcmd__brightness__subcmd__up"
                ;;
            mshellctl__subcmd__brightness__subcmd__help,down)
                cmd="mshellctl__subcmd__brightness__subcmd__help__subcmd__down"
                ;;
            mshellctl__subcmd__brightness__subcmd__help,help)
                cmd="mshellctl__subcmd__brightness__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__brightness__subcmd__help,up)
                cmd="mshellctl__subcmd__brightness__subcmd__help__subcmd__up"
                ;;
            mshellctl__subcmd__calendar,account)
                cmd="mshellctl__subcmd__calendar__subcmd__account"
                ;;
            mshellctl__subcmd__calendar,agenda)
                cmd="mshellctl__subcmd__calendar__subcmd__agenda"
                ;;
            mshellctl__subcmd__calendar,help)
                cmd="mshellctl__subcmd__calendar__subcmd__help"
                ;;
            mshellctl__subcmd__calendar,on)
                cmd="mshellctl__subcmd__calendar__subcmd__on"
                ;;
            mshellctl__subcmd__calendar,today)
                cmd="mshellctl__subcmd__calendar__subcmd__today"
                ;;
            mshellctl__subcmd__calendar__subcmd__help,account)
                cmd="mshellctl__subcmd__calendar__subcmd__help__subcmd__account"
                ;;
            mshellctl__subcmd__calendar__subcmd__help,agenda)
                cmd="mshellctl__subcmd__calendar__subcmd__help__subcmd__agenda"
                ;;
            mshellctl__subcmd__calendar__subcmd__help,help)
                cmd="mshellctl__subcmd__calendar__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__calendar__subcmd__help,on)
                cmd="mshellctl__subcmd__calendar__subcmd__help__subcmd__on"
                ;;
            mshellctl__subcmd__calendar__subcmd__help,today)
                cmd="mshellctl__subcmd__calendar__subcmd__help__subcmd__today"
                ;;
            mshellctl__subcmd__clipboard,clear)
                cmd="mshellctl__subcmd__clipboard__subcmd__clear"
                ;;
            mshellctl__subcmd__clipboard,copy)
                cmd="mshellctl__subcmd__clipboard__subcmd__copy"
                ;;
            mshellctl__subcmd__clipboard,delete)
                cmd="mshellctl__subcmd__clipboard__subcmd__delete"
                ;;
            mshellctl__subcmd__clipboard,help)
                cmd="mshellctl__subcmd__clipboard__subcmd__help"
                ;;
            mshellctl__subcmd__clipboard,list)
                cmd="mshellctl__subcmd__clipboard__subcmd__list"
                ;;
            mshellctl__subcmd__clipboard,pin)
                cmd="mshellctl__subcmd__clipboard__subcmd__pin"
                ;;
            mshellctl__subcmd__clipboard,unpin)
                cmd="mshellctl__subcmd__clipboard__subcmd__unpin"
                ;;
            mshellctl__subcmd__clipboard,wipe)
                cmd="mshellctl__subcmd__clipboard__subcmd__wipe"
                ;;
            mshellctl__subcmd__clipboard__subcmd__help,clear)
                cmd="mshellctl__subcmd__clipboard__subcmd__help__subcmd__clear"
                ;;
            mshellctl__subcmd__clipboard__subcmd__help,copy)
                cmd="mshellctl__subcmd__clipboard__subcmd__help__subcmd__copy"
                ;;
            mshellctl__subcmd__clipboard__subcmd__help,delete)
                cmd="mshellctl__subcmd__clipboard__subcmd__help__subcmd__delete"
                ;;
            mshellctl__subcmd__clipboard__subcmd__help,help)
                cmd="mshellctl__subcmd__clipboard__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__clipboard__subcmd__help,list)
                cmd="mshellctl__subcmd__clipboard__subcmd__help__subcmd__list"
                ;;
            mshellctl__subcmd__clipboard__subcmd__help,pin)
                cmd="mshellctl__subcmd__clipboard__subcmd__help__subcmd__pin"
                ;;
            mshellctl__subcmd__clipboard__subcmd__help,unpin)
                cmd="mshellctl__subcmd__clipboard__subcmd__help__subcmd__unpin"
                ;;
            mshellctl__subcmd__clipboard__subcmd__help,wipe)
                cmd="mshellctl__subcmd__clipboard__subcmd__help__subcmd__wipe"
                ;;
            mshellctl__subcmd__dock,activate)
                cmd="mshellctl__subcmd__dock__subcmd__activate"
                ;;
            mshellctl__subcmd__dock,help)
                cmd="mshellctl__subcmd__dock__subcmd__help"
                ;;
            mshellctl__subcmd__dock,hide)
                cmd="mshellctl__subcmd__dock__subcmd__hide"
                ;;
            mshellctl__subcmd__dock,show)
                cmd="mshellctl__subcmd__dock__subcmd__show"
                ;;
            mshellctl__subcmd__dock,toggle)
                cmd="mshellctl__subcmd__dock__subcmd__toggle"
                ;;
            mshellctl__subcmd__dock__subcmd__help,activate)
                cmd="mshellctl__subcmd__dock__subcmd__help__subcmd__activate"
                ;;
            mshellctl__subcmd__dock__subcmd__help,help)
                cmd="mshellctl__subcmd__dock__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__dock__subcmd__help,hide)
                cmd="mshellctl__subcmd__dock__subcmd__help__subcmd__hide"
                ;;
            mshellctl__subcmd__dock__subcmd__help,show)
                cmd="mshellctl__subcmd__dock__subcmd__help__subcmd__show"
                ;;
            mshellctl__subcmd__dock__subcmd__help,toggle)
                cmd="mshellctl__subcmd__dock__subcmd__help__subcmd__toggle"
                ;;
            mshellctl__subcmd__help,audio)
                cmd="mshellctl__subcmd__help__subcmd__audio"
                ;;
            mshellctl__subcmd__help,bar)
                cmd="mshellctl__subcmd__help__subcmd__bar"
                ;;
            mshellctl__subcmd__help,bluetooth)
                cmd="mshellctl__subcmd__help__subcmd__bluetooth"
                ;;
            mshellctl__subcmd__help,brightness)
                cmd="mshellctl__subcmd__help__subcmd__brightness"
                ;;
            mshellctl__subcmd__help,calendar)
                cmd="mshellctl__subcmd__help__subcmd__calendar"
                ;;
            mshellctl__subcmd__help,clipboard)
                cmd="mshellctl__subcmd__help__subcmd__clipboard"
                ;;
            mshellctl__subcmd__help,color)
                cmd="mshellctl__subcmd__help__subcmd__color"
                ;;
            mshellctl__subcmd__help,completions)
                cmd="mshellctl__subcmd__help__subcmd__completions"
                ;;
            mshellctl__subcmd__help,custom-refresh)
                cmd="mshellctl__subcmd__help__subcmd__custom__subcmd__refresh"
                ;;
            mshellctl__subcmd__help,dock)
                cmd="mshellctl__subcmd__help__subcmd__dock"
                ;;
            mshellctl__subcmd__help,doctor)
                cmd="mshellctl__subcmd__help__subcmd__doctor"
                ;;
            mshellctl__subcmd__help,eyecare)
                cmd="mshellctl__subcmd__help__subcmd__eyecare"
                ;;
            mshellctl__subcmd__help,gamemode)
                cmd="mshellctl__subcmd__help__subcmd__gamemode"
                ;;
            mshellctl__subcmd__help,help)
                cmd="mshellctl__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__help,hidden-bar)
                cmd="mshellctl__subcmd__help__subcmd__hidden__subcmd__bar"
                ;;
            mshellctl__subcmd__help,inspect)
                cmd="mshellctl__subcmd__help__subcmd__inspect"
                ;;
            mshellctl__subcmd__help,layout)
                cmd="mshellctl__subcmd__help__subcmd__layout"
                ;;
            mshellctl__subcmd__help,lock)
                cmd="mshellctl__subcmd__help__subcmd__lock"
                ;;
            mshellctl__subcmd__help,log)
                cmd="mshellctl__subcmd__help__subcmd__log"
                ;;
            mshellctl__subcmd__help,media)
                cmd="mshellctl__subcmd__help__subcmd__media"
                ;;
            mshellctl__subcmd__help,menu)
                cmd="mshellctl__subcmd__help__subcmd__menu"
                ;;
            mshellctl__subcmd__help,mtune)
                cmd="mshellctl__subcmd__help__subcmd__mtune"
                ;;
            mshellctl__subcmd__help,notification)
                cmd="mshellctl__subcmd__help__subcmd__notification"
                ;;
            mshellctl__subcmd__help,osk)
                cmd="mshellctl__subcmd__help__subcmd__osk"
                ;;
            mshellctl__subcmd__help,play)
                cmd="mshellctl__subcmd__help__subcmd__play"
                ;;
            mshellctl__subcmd__help,plugin)
                cmd="mshellctl__subcmd__help__subcmd__plugin"
                ;;
            mshellctl__subcmd__help,pomodoro)
                cmd="mshellctl__subcmd__help__subcmd__pomodoro"
                ;;
            mshellctl__subcmd__help,power)
                cmd="mshellctl__subcmd__help__subcmd__power"
                ;;
            mshellctl__subcmd__help,qr)
                cmd="mshellctl__subcmd__help__subcmd__qr"
                ;;
            mshellctl__subcmd__help,quit)
                cmd="mshellctl__subcmd__help__subcmd__quit"
                ;;
            mshellctl__subcmd__help,screenrecord)
                cmd="mshellctl__subcmd__help__subcmd__screenrecord"
                ;;
            mshellctl__subcmd__help,screenshot)
                cmd="mshellctl__subcmd__help__subcmd__screenshot"
                ;;
            mshellctl__subcmd__help,session)
                cmd="mshellctl__subcmd__help__subcmd__session"
                ;;
            mshellctl__subcmd__help,set-wallpaper)
                cmd="mshellctl__subcmd__help__subcmd__set__subcmd__wallpaper"
                ;;
            mshellctl__subcmd__help,settings)
                cmd="mshellctl__subcmd__help__subcmd__settings"
                ;;
            mshellctl__subcmd__help,sleep-timer)
                cmd="mshellctl__subcmd__help__subcmd__sleep__subcmd__timer"
                ;;
            mshellctl__subcmd__help,theme)
                cmd="mshellctl__subcmd__help__subcmd__theme"
                ;;
            mshellctl__subcmd__help,timer)
                cmd="mshellctl__subcmd__help__subcmd__timer"
                ;;
            mshellctl__subcmd__help,toast)
                cmd="mshellctl__subcmd__help__subcmd__toast"
                ;;
            mshellctl__subcmd__help,translate)
                cmd="mshellctl__subcmd__help__subcmd__translate"
                ;;
            mshellctl__subcmd__help,ufw)
                cmd="mshellctl__subcmd__help__subcmd__ufw"
                ;;
            mshellctl__subcmd__help,vpn)
                cmd="mshellctl__subcmd__help__subcmd__vpn"
                ;;
            mshellctl__subcmd__help,wallpaper)
                cmd="mshellctl__subcmd__help__subcmd__wallpaper"
                ;;
            mshellctl__subcmd__help,wizard)
                cmd="mshellctl__subcmd__help__subcmd__wizard"
                ;;
            mshellctl__subcmd__help__subcmd__audio,input)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__input"
                ;;
            mshellctl__subcmd__help__subcmd__audio,list)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__list"
                ;;
            mshellctl__subcmd__help__subcmd__audio,mic)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__mic"
                ;;
            mshellctl__subcmd__help__subcmd__audio,mic-down)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__mic__subcmd__down"
                ;;
            mshellctl__subcmd__help__subcmd__audio,mic-mute)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__mic__subcmd__mute"
                ;;
            mshellctl__subcmd__help__subcmd__audio,mic-up)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__mic__subcmd__up"
                ;;
            mshellctl__subcmd__help__subcmd__audio,mute)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__mute"
                ;;
            mshellctl__subcmd__help__subcmd__audio,output)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__output"
                ;;
            mshellctl__subcmd__help__subcmd__audio,route-next)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__route__subcmd__next"
                ;;
            mshellctl__subcmd__help__subcmd__audio,status)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__status"
                ;;
            mshellctl__subcmd__help__subcmd__audio,switch)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__switch"
                ;;
            mshellctl__subcmd__help__subcmd__audio,switch-mic)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__switch__subcmd__mic"
                ;;
            mshellctl__subcmd__help__subcmd__audio,volume)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__volume"
                ;;
            mshellctl__subcmd__help__subcmd__audio,volume-down)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__volume__subcmd__down"
                ;;
            mshellctl__subcmd__help__subcmd__audio,volume-up)
                cmd="mshellctl__subcmd__help__subcmd__audio__subcmd__volume__subcmd__up"
                ;;
            mshellctl__subcmd__help__subcmd__bar,bottom)
                cmd="mshellctl__subcmd__help__subcmd__bar__subcmd__bottom"
                ;;
            mshellctl__subcmd__help__subcmd__bar,hide-all)
                cmd="mshellctl__subcmd__help__subcmd__bar__subcmd__hide__subcmd__all"
                ;;
            mshellctl__subcmd__help__subcmd__bar,reveal-all)
                cmd="mshellctl__subcmd__help__subcmd__bar__subcmd__reveal__subcmd__all"
                ;;
            mshellctl__subcmd__help__subcmd__bar,toggle-all)
                cmd="mshellctl__subcmd__help__subcmd__bar__subcmd__toggle__subcmd__all"
                ;;
            mshellctl__subcmd__help__subcmd__bar,top)
                cmd="mshellctl__subcmd__help__subcmd__bar__subcmd__top"
                ;;
            mshellctl__subcmd__help__subcmd__bluetooth,connect)
                cmd="mshellctl__subcmd__help__subcmd__bluetooth__subcmd__connect"
                ;;
            mshellctl__subcmd__help__subcmd__bluetooth,connect-number)
                cmd="mshellctl__subcmd__help__subcmd__bluetooth__subcmd__connect__subcmd__number"
                ;;
            mshellctl__subcmd__help__subcmd__bluetooth,disconnect)
                cmd="mshellctl__subcmd__help__subcmd__bluetooth__subcmd__disconnect"
                ;;
            mshellctl__subcmd__help__subcmd__bluetooth,toggle)
                cmd="mshellctl__subcmd__help__subcmd__bluetooth__subcmd__toggle"
                ;;
            mshellctl__subcmd__help__subcmd__brightness,down)
                cmd="mshellctl__subcmd__help__subcmd__brightness__subcmd__down"
                ;;
            mshellctl__subcmd__help__subcmd__brightness,up)
                cmd="mshellctl__subcmd__help__subcmd__brightness__subcmd__up"
                ;;
            mshellctl__subcmd__help__subcmd__calendar,account)
                cmd="mshellctl__subcmd__help__subcmd__calendar__subcmd__account"
                ;;
            mshellctl__subcmd__help__subcmd__calendar,agenda)
                cmd="mshellctl__subcmd__help__subcmd__calendar__subcmd__agenda"
                ;;
            mshellctl__subcmd__help__subcmd__calendar,on)
                cmd="mshellctl__subcmd__help__subcmd__calendar__subcmd__on"
                ;;
            mshellctl__subcmd__help__subcmd__calendar,today)
                cmd="mshellctl__subcmd__help__subcmd__calendar__subcmd__today"
                ;;
            mshellctl__subcmd__help__subcmd__clipboard,clear)
                cmd="mshellctl__subcmd__help__subcmd__clipboard__subcmd__clear"
                ;;
            mshellctl__subcmd__help__subcmd__clipboard,copy)
                cmd="mshellctl__subcmd__help__subcmd__clipboard__subcmd__copy"
                ;;
            mshellctl__subcmd__help__subcmd__clipboard,delete)
                cmd="mshellctl__subcmd__help__subcmd__clipboard__subcmd__delete"
                ;;
            mshellctl__subcmd__help__subcmd__clipboard,list)
                cmd="mshellctl__subcmd__help__subcmd__clipboard__subcmd__list"
                ;;
            mshellctl__subcmd__help__subcmd__clipboard,pin)
                cmd="mshellctl__subcmd__help__subcmd__clipboard__subcmd__pin"
                ;;
            mshellctl__subcmd__help__subcmd__clipboard,unpin)
                cmd="mshellctl__subcmd__help__subcmd__clipboard__subcmd__unpin"
                ;;
            mshellctl__subcmd__help__subcmd__clipboard,wipe)
                cmd="mshellctl__subcmd__help__subcmd__clipboard__subcmd__wipe"
                ;;
            mshellctl__subcmd__help__subcmd__dock,activate)
                cmd="mshellctl__subcmd__help__subcmd__dock__subcmd__activate"
                ;;
            mshellctl__subcmd__help__subcmd__dock,hide)
                cmd="mshellctl__subcmd__help__subcmd__dock__subcmd__hide"
                ;;
            mshellctl__subcmd__help__subcmd__dock,show)
                cmd="mshellctl__subcmd__help__subcmd__dock__subcmd__show"
                ;;
            mshellctl__subcmd__help__subcmd__dock,toggle)
                cmd="mshellctl__subcmd__help__subcmd__dock__subcmd__toggle"
                ;;
            mshellctl__subcmd__help__subcmd__layout,current)
                cmd="mshellctl__subcmd__help__subcmd__layout__subcmd__current"
                ;;
            mshellctl__subcmd__help__subcmd__layout,list)
                cmd="mshellctl__subcmd__help__subcmd__layout__subcmd__list"
                ;;
            mshellctl__subcmd__help__subcmd__layout,next)
                cmd="mshellctl__subcmd__help__subcmd__layout__subcmd__next"
                ;;
            mshellctl__subcmd__help__subcmd__layout,pick)
                cmd="mshellctl__subcmd__help__subcmd__layout__subcmd__pick"
                ;;
            mshellctl__subcmd__help__subcmd__layout,prev)
                cmd="mshellctl__subcmd__help__subcmd__layout__subcmd__prev"
                ;;
            mshellctl__subcmd__help__subcmd__layout,preview)
                cmd="mshellctl__subcmd__help__subcmd__layout__subcmd__preview"
                ;;
            mshellctl__subcmd__help__subcmd__layout,set)
                cmd="mshellctl__subcmd__help__subcmd__layout__subcmd__set"
                ;;
            mshellctl__subcmd__help__subcmd__lock,activate)
                cmd="mshellctl__subcmd__help__subcmd__lock__subcmd__activate"
                ;;
            mshellctl__subcmd__help__subcmd__lock,check)
                cmd="mshellctl__subcmd__help__subcmd__lock__subcmd__check"
                ;;
            mshellctl__subcmd__help__subcmd__log,disable)
                cmd="mshellctl__subcmd__help__subcmd__log__subcmd__disable"
                ;;
            mshellctl__subcmd__help__subcmd__log,enable)
                cmd="mshellctl__subcmd__help__subcmd__log__subcmd__enable"
                ;;
            mshellctl__subcmd__help__subcmd__log,level)
                cmd="mshellctl__subcmd__help__subcmd__log__subcmd__level"
                ;;
            mshellctl__subcmd__help__subcmd__log,open)
                cmd="mshellctl__subcmd__help__subcmd__log__subcmd__open"
                ;;
            mshellctl__subcmd__help__subcmd__log,path)
                cmd="mshellctl__subcmd__help__subcmd__log__subcmd__path"
                ;;
            mshellctl__subcmd__help__subcmd__media,list)
                cmd="mshellctl__subcmd__help__subcmd__media__subcmd__list"
                ;;
            mshellctl__subcmd__help__subcmd__media,next)
                cmd="mshellctl__subcmd__help__subcmd__media__subcmd__next"
                ;;
            mshellctl__subcmd__help__subcmd__media,prev)
                cmd="mshellctl__subcmd__help__subcmd__media__subcmd__prev"
                ;;
            mshellctl__subcmd__help__subcmd__media,status)
                cmd="mshellctl__subcmd__help__subcmd__media__subcmd__status"
                ;;
            mshellctl__subcmd__help__subcmd__media,toggle)
                cmd="mshellctl__subcmd__help__subcmd__media__subcmd__toggle"
                ;;
            mshellctl__subcmd__help__subcmd__menu,agents)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__agents"
                ;;
            mshellctl__subcmd__help__subcmd__menu,ai)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__ai"
                ;;
            mshellctl__subcmd__help__subcmd__menu,alarm-clock)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__alarm__subcmd__clock"
                ;;
            mshellctl__subcmd__help__subcmd__menu,audio-dashboard)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__audio__subcmd__dashboard"
                ;;
            mshellctl__subcmd__help__subcmd__menu,bluetooth)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__bluetooth"
                ;;
            mshellctl__subcmd__help__subcmd__menu,clipboard)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__clipboard"
                ;;
            mshellctl__subcmd__help__subcmd__menu,clock)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__clock"
                ;;
            mshellctl__subcmd__help__subcmd__menu,close-all)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__close__subcmd__all"
                ;;
            mshellctl__subcmd__help__subcmd__menu,color-picker)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__color__subcmd__picker"
                ;;
            mshellctl__subcmd__help__subcmd__menu,control-center)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__control__subcmd__center"
                ;;
            mshellctl__subcmd__help__subcmd__menu,cpu-dashboard)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__cpu__subcmd__dashboard"
                ;;
            mshellctl__subcmd__help__subcmd__menu,crashes)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__crashes"
                ;;
            mshellctl__subcmd__help__subcmd__menu,dictation)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__dictation"
                ;;
            mshellctl__subcmd__help__subcmd__menu,discord-voice)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__discord__subcmd__voice"
                ;;
            mshellctl__subcmd__help__subcmd__menu,dns)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__dns"
                ;;
            mshellctl__subcmd__help__subcmd__menu,downloads)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__downloads"
                ;;
            mshellctl__subcmd__help__subcmd__menu,flatpak-background)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__flatpak__subcmd__background"
                ;;
            mshellctl__subcmd__help__subcmd__menu,github)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__github"
                ;;
            mshellctl__subcmd__help__subcmd__menu,host-monitor)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__host__subcmd__monitor"
                ;;
            mshellctl__subcmd__help__subcmd__menu,ip)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__ip"
                ;;
            mshellctl__subcmd__help__subcmd__menu,keep-awake)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__keep__subcmd__awake"
                ;;
            mshellctl__subcmd__help__subcmd__menu,keybinds)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__keybinds"
                ;;
            mshellctl__subcmd__help__subcmd__menu,launcher)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__launcher"
                ;;
            mshellctl__subcmd__help__subcmd__menu,lyrics)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__lyrics"
                ;;
            mshellctl__subcmd__help__subcmd__menu,margo-layout)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__margo__subcmd__layout"
                ;;
            mshellctl__subcmd__help__subcmd__menu,mdash)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__mdash"
                ;;
            mshellctl__subcmd__help__subcmd__menu,media-player)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__media__subcmd__player"
                ;;
            mshellctl__subcmd__help__subcmd__menu,mtune)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__mtune"
                ;;
            mshellctl__subcmd__help__subcmd__menu,network)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__network"
                ;;
            mshellctl__subcmd__help__subcmd__menu,notes)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__notes"
                ;;
            mshellctl__subcmd__help__subcmd__menu,notifications)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__notifications"
                ;;
            mshellctl__subcmd__help__subcmd__menu,plugin)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__plugin"
                ;;
            mshellctl__subcmd__help__subcmd__menu,podman)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__podman"
                ;;
            mshellctl__subcmd__help__subcmd__menu,power)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__power"
                ;;
            mshellctl__subcmd__help__subcmd__menu,privacy)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__privacy"
                ;;
            mshellctl__subcmd__help__subcmd__menu,qr)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__qr"
                ;;
            mshellctl__subcmd__help__subcmd__menu,screen-time)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__screen__subcmd__time"
                ;;
            mshellctl__subcmd__help__subcmd__menu,screenshot)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__screenshot"
                ;;
            mshellctl__subcmd__help__subcmd__menu,session)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__session"
                ;;
            mshellctl__subcmd__help__subcmd__menu,shelf)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__shelf"
                ;;
            mshellctl__subcmd__help__subcmd__menu,ssh-sessions)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__ssh__subcmd__sessions"
                ;;
            mshellctl__subcmd__help__subcmd__menu,storage)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__storage"
                ;;
            mshellctl__subcmd__help__subcmd__menu,system-update)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__system__subcmd__update"
                ;;
            mshellctl__subcmd__help__subcmd__menu,translate)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__translate"
                ;;
            mshellctl__subcmd__help__subcmd__menu,twilight)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__twilight"
                ;;
            mshellctl__subcmd__help__subcmd__menu,ufw)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__ufw"
                ;;
            mshellctl__subcmd__help__subcmd__menu,usb)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__usb"
                ;;
            mshellctl__subcmd__help__subcmd__menu,valent)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__valent"
                ;;
            mshellctl__subcmd__help__subcmd__menu,vpn)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__vpn"
                ;;
            mshellctl__subcmd__help__subcmd__menu,vpn-indicator)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__vpn__subcmd__indicator"
                ;;
            mshellctl__subcmd__help__subcmd__menu,wallpaper)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__wallpaper"
                ;;
            mshellctl__subcmd__help__subcmd__menu,weather)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__weather"
                ;;
            mshellctl__subcmd__help__subcmd__menu__subcmd__notifications,clears)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__notifications__subcmd__clears"
                ;;
            mshellctl__subcmd__help__subcmd__menu__subcmd__notifications,count)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__notifications__subcmd__count"
                ;;
            mshellctl__subcmd__help__subcmd__menu__subcmd__notifications,dnd)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__notifications__subcmd__dnd"
                ;;
            mshellctl__subcmd__help__subcmd__menu__subcmd__notifications,read)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__notifications__subcmd__read"
                ;;
            mshellctl__subcmd__help__subcmd__menu__subcmd__session,lock)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__lock"
                ;;
            mshellctl__subcmd__help__subcmd__menu__subcmd__session,logout)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__logout"
                ;;
            mshellctl__subcmd__help__subcmd__menu__subcmd__session,reboot)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__reboot"
                ;;
            mshellctl__subcmd__help__subcmd__menu__subcmd__session,shutdown)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__shutdown"
                ;;
            mshellctl__subcmd__help__subcmd__menu__subcmd__session,suspend)
                cmd="mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__suspend"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,jump)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__jump"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,library)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__library"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,menu)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__menu"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,metadata)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__metadata"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,next)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__next"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,open)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__open"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,pause)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__pause"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,play)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__play"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,play-pause)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__play__subcmd__pause"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,playlist-load)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__playlist__subcmd__load"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,playlist-save)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__playlist__subcmd__save"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,playlists)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__playlists"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,previous)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__previous"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,quit)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__quit"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,raise)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__raise"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,rate)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__rate"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,repeat)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__repeat"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,repeat-count)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__repeat__subcmd__count"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,rescan)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__rescan"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,seek)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__seek"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,shuffle)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__shuffle"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,status)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__status"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,stop)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__stop"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,toggle-window)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__toggle__subcmd__window"
                ;;
            mshellctl__subcmd__help__subcmd__mtune,volume)
                cmd="mshellctl__subcmd__help__subcmd__mtune__subcmd__volume"
                ;;
            mshellctl__subcmd__help__subcmd__notification,clear)
                cmd="mshellctl__subcmd__help__subcmd__notification__subcmd__clear"
                ;;
            mshellctl__subcmd__help__subcmd__notification,count)
                cmd="mshellctl__subcmd__help__subcmd__notification__subcmd__count"
                ;;
            mshellctl__subcmd__help__subcmd__notification,dnd)
                cmd="mshellctl__subcmd__help__subcmd__notification__subcmd__dnd"
                ;;
            mshellctl__subcmd__help__subcmd__notification,open)
                cmd="mshellctl__subcmd__help__subcmd__notification__subcmd__open"
                ;;
            mshellctl__subcmd__help__subcmd__notification,read)
                cmd="mshellctl__subcmd__help__subcmd__notification__subcmd__read"
                ;;
            mshellctl__subcmd__help__subcmd__osk,hide)
                cmd="mshellctl__subcmd__help__subcmd__osk__subcmd__hide"
                ;;
            mshellctl__subcmd__help__subcmd__osk,show)
                cmd="mshellctl__subcmd__help__subcmd__osk__subcmd__show"
                ;;
            mshellctl__subcmd__help__subcmd__osk,toggle)
                cmd="mshellctl__subcmd__help__subcmd__osk__subcmd__toggle"
                ;;
            mshellctl__subcmd__help__subcmd__play,__track)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd____track"
                ;;
            mshellctl__subcmd__help__subcmd__play,__ytdlp)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd____ytdlp"
                ;;
            mshellctl__subcmd__help__subcmd__play,download)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__download"
                ;;
            mshellctl__subcmd__help__subcmd__play,focus)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__focus"
                ;;
            mshellctl__subcmd__help__subcmd__play,forget)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__forget"
                ;;
            mshellctl__subcmd__help__subcmd__play,pin)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__pin"
                ;;
            mshellctl__subcmd__help__subcmd__play,play)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__play"
                ;;
            mshellctl__subcmd__help__subcmd__play,queue)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__queue"
                ;;
            mshellctl__subcmd__help__subcmd__play,snap)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__snap"
                ;;
            mshellctl__subcmd__help__subcmd__play,start)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__start"
                ;;
            mshellctl__subcmd__help__subcmd__play,stop)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__stop"
                ;;
            mshellctl__subcmd__help__subcmd__play,toggle)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__toggle"
                ;;
            mshellctl__subcmd__help__subcmd__play,wallpaper)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__wallpaper"
                ;;
            mshellctl__subcmd__help__subcmd__play__subcmd__wallpaper,start)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__wallpaper__subcmd__start"
                ;;
            mshellctl__subcmd__help__subcmd__play__subcmd__wallpaper,stop)
                cmd="mshellctl__subcmd__help__subcmd__play__subcmd__wallpaper__subcmd__stop"
                ;;
            mshellctl__subcmd__help__subcmd__plugin,keybind)
                cmd="mshellctl__subcmd__help__subcmd__plugin__subcmd__keybind"
                ;;
            mshellctl__subcmd__help__subcmd__plugin,list)
                cmd="mshellctl__subcmd__help__subcmd__plugin__subcmd__list"
                ;;
            mshellctl__subcmd__help__subcmd__plugin,reload)
                cmd="mshellctl__subcmd__help__subcmd__plugin__subcmd__reload"
                ;;
            mshellctl__subcmd__help__subcmd__power,auto)
                cmd="mshellctl__subcmd__help__subcmd__power__subcmd__auto"
                ;;
            mshellctl__subcmd__help__subcmd__power,cycle)
                cmd="mshellctl__subcmd__help__subcmd__power__subcmd__cycle"
                ;;
            mshellctl__subcmd__help__subcmd__power,pause)
                cmd="mshellctl__subcmd__help__subcmd__power__subcmd__pause"
                ;;
            mshellctl__subcmd__help__subcmd__power,resume)
                cmd="mshellctl__subcmd__help__subcmd__power__subcmd__resume"
                ;;
            mshellctl__subcmd__help__subcmd__power,set)
                cmd="mshellctl__subcmd__help__subcmd__power__subcmd__set"
                ;;
            mshellctl__subcmd__help__subcmd__power,status)
                cmd="mshellctl__subcmd__help__subcmd__power__subcmd__status"
                ;;
            mshellctl__subcmd__help__subcmd__screenrecord,start)
                cmd="mshellctl__subcmd__help__subcmd__screenrecord__subcmd__start"
                ;;
            mshellctl__subcmd__help__subcmd__screenrecord,stop)
                cmd="mshellctl__subcmd__help__subcmd__screenrecord__subcmd__stop"
                ;;
            mshellctl__subcmd__help__subcmd__screenrecord,toggle)
                cmd="mshellctl__subcmd__help__subcmd__screenrecord__subcmd__toggle"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,cancel)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__cancel"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,full)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__full"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,measure)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__measure"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,ocr)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__ocr"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,output)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__output"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,palette)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__palette"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,qr)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__qr"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,region)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__region"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,repeat)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__repeat"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,select-region)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__select__subcmd__region"
                ;;
            mshellctl__subcmd__help__subcmd__screenshot,window)
                cmd="mshellctl__subcmd__help__subcmd__screenshot__subcmd__window"
                ;;
            mshellctl__subcmd__help__subcmd__session,boot-entries)
                cmd="mshellctl__subcmd__help__subcmd__session__subcmd__boot__subcmd__entries"
                ;;
            mshellctl__subcmd__help__subcmd__session,lock)
                cmd="mshellctl__subcmd__help__subcmd__session__subcmd__lock"
                ;;
            mshellctl__subcmd__help__subcmd__session,logout)
                cmd="mshellctl__subcmd__help__subcmd__session__subcmd__logout"
                ;;
            mshellctl__subcmd__help__subcmd__session,menu)
                cmd="mshellctl__subcmd__help__subcmd__session__subcmd__menu"
                ;;
            mshellctl__subcmd__help__subcmd__session,reboot)
                cmd="mshellctl__subcmd__help__subcmd__session__subcmd__reboot"
                ;;
            mshellctl__subcmd__help__subcmd__session,reboot-into)
                cmd="mshellctl__subcmd__help__subcmd__session__subcmd__reboot__subcmd__into"
                ;;
            mshellctl__subcmd__help__subcmd__session,shutdown)
                cmd="mshellctl__subcmd__help__subcmd__session__subcmd__shutdown"
                ;;
            mshellctl__subcmd__help__subcmd__session,suspend)
                cmd="mshellctl__subcmd__help__subcmd__session__subcmd__suspend"
                ;;
            mshellctl__subcmd__help__subcmd__settings,close)
                cmd="mshellctl__subcmd__help__subcmd__settings__subcmd__close"
                ;;
            mshellctl__subcmd__help__subcmd__settings,open)
                cmd="mshellctl__subcmd__help__subcmd__settings__subcmd__open"
                ;;
            mshellctl__subcmd__help__subcmd__sleep__subcmd__timer,action)
                cmd="mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__action"
                ;;
            mshellctl__subcmd__help__subcmd__sleep__subcmd__timer,add)
                cmd="mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__add"
                ;;
            mshellctl__subcmd__help__subcmd__sleep__subcmd__timer,start)
                cmd="mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__start"
                ;;
            mshellctl__subcmd__help__subcmd__sleep__subcmd__timer,status)
                cmd="mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__status"
                ;;
            mshellctl__subcmd__help__subcmd__sleep__subcmd__timer,stop)
                cmd="mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__stop"
                ;;
            mshellctl__subcmd__help__subcmd__theme,bundle)
                cmd="mshellctl__subcmd__help__subcmd__theme__subcmd__bundle"
                ;;
            mshellctl__subcmd__help__subcmd__theme,get)
                cmd="mshellctl__subcmd__help__subcmd__theme__subcmd__get"
                ;;
            mshellctl__subcmd__help__subcmd__theme,list)
                cmd="mshellctl__subcmd__help__subcmd__theme__subcmd__list"
                ;;
            mshellctl__subcmd__help__subcmd__theme,set)
                cmd="mshellctl__subcmd__help__subcmd__theme__subcmd__set"
                ;;
            mshellctl__subcmd__help__subcmd__theme__subcmd__bundle,apply)
                cmd="mshellctl__subcmd__help__subcmd__theme__subcmd__bundle__subcmd__apply"
                ;;
            mshellctl__subcmd__help__subcmd__theme__subcmd__bundle,list)
                cmd="mshellctl__subcmd__help__subcmd__theme__subcmd__bundle__subcmd__list"
                ;;
            mshellctl__subcmd__help__subcmd__timer,add)
                cmd="mshellctl__subcmd__help__subcmd__timer__subcmd__add"
                ;;
            mshellctl__subcmd__help__subcmd__timer,cancel)
                cmd="mshellctl__subcmd__help__subcmd__timer__subcmd__cancel"
                ;;
            mshellctl__subcmd__help__subcmd__timer,clear)
                cmd="mshellctl__subcmd__help__subcmd__timer__subcmd__clear"
                ;;
            mshellctl__subcmd__help__subcmd__timer,list)
                cmd="mshellctl__subcmd__help__subcmd__timer__subcmd__list"
                ;;
            mshellctl__subcmd__help__subcmd__translate,clipboard)
                cmd="mshellctl__subcmd__help__subcmd__translate__subcmd__clipboard"
                ;;
            mshellctl__subcmd__help__subcmd__translate,selection)
                cmd="mshellctl__subcmd__help__subcmd__translate__subcmd__selection"
                ;;
            mshellctl__subcmd__help__subcmd__translate,text)
                cmd="mshellctl__subcmd__help__subcmd__translate__subcmd__text"
                ;;
            mshellctl__subcmd__help__subcmd__ufw,allow)
                cmd="mshellctl__subcmd__help__subcmd__ufw__subcmd__allow"
                ;;
            mshellctl__subcmd__help__subcmd__ufw,delete)
                cmd="mshellctl__subcmd__help__subcmd__ufw__subcmd__delete"
                ;;
            mshellctl__subcmd__help__subcmd__ufw,deny)
                cmd="mshellctl__subcmd__help__subcmd__ufw__subcmd__deny"
                ;;
            mshellctl__subcmd__help__subcmd__ufw,disable)
                cmd="mshellctl__subcmd__help__subcmd__ufw__subcmd__disable"
                ;;
            mshellctl__subcmd__help__subcmd__ufw,enable)
                cmd="mshellctl__subcmd__help__subcmd__ufw__subcmd__enable"
                ;;
            mshellctl__subcmd__help__subcmd__ufw,limit)
                cmd="mshellctl__subcmd__help__subcmd__ufw__subcmd__limit"
                ;;
            mshellctl__subcmd__help__subcmd__ufw,reject)
                cmd="mshellctl__subcmd__help__subcmd__ufw__subcmd__reject"
                ;;
            mshellctl__subcmd__help__subcmd__ufw,status)
                cmd="mshellctl__subcmd__help__subcmd__ufw__subcmd__status"
                ;;
            mshellctl__subcmd__help__subcmd__vpn,connect)
                cmd="mshellctl__subcmd__help__subcmd__vpn__subcmd__connect"
                ;;
            mshellctl__subcmd__help__subcmd__vpn,disconnect)
                cmd="mshellctl__subcmd__help__subcmd__vpn__subcmd__disconnect"
                ;;
            mshellctl__subcmd__help__subcmd__vpn,fastest)
                cmd="mshellctl__subcmd__help__subcmd__vpn__subcmd__fastest"
                ;;
            mshellctl__subcmd__help__subcmd__vpn,menu)
                cmd="mshellctl__subcmd__help__subcmd__vpn__subcmd__menu"
                ;;
            mshellctl__subcmd__help__subcmd__vpn,random)
                cmd="mshellctl__subcmd__help__subcmd__vpn__subcmd__random"
                ;;
            mshellctl__subcmd__help__subcmd__vpn,reconnect)
                cmd="mshellctl__subcmd__help__subcmd__vpn__subcmd__reconnect"
                ;;
            mshellctl__subcmd__help__subcmd__vpn,status)
                cmd="mshellctl__subcmd__help__subcmd__vpn__subcmd__status"
                ;;
            mshellctl__subcmd__help__subcmd__vpn,toggle)
                cmd="mshellctl__subcmd__help__subcmd__vpn__subcmd__toggle"
                ;;
            mshellctl__subcmd__help__subcmd__wallpaper,next)
                cmd="mshellctl__subcmd__help__subcmd__wallpaper__subcmd__next"
                ;;
            mshellctl__subcmd__help__subcmd__wallpaper,prev)
                cmd="mshellctl__subcmd__help__subcmd__wallpaper__subcmd__prev"
                ;;
            mshellctl__subcmd__help__subcmd__wallpaper,random)
                cmd="mshellctl__subcmd__help__subcmd__wallpaper__subcmd__random"
                ;;
            mshellctl__subcmd__layout,current)
                cmd="mshellctl__subcmd__layout__subcmd__current"
                ;;
            mshellctl__subcmd__layout,help)
                cmd="mshellctl__subcmd__layout__subcmd__help"
                ;;
            mshellctl__subcmd__layout,list)
                cmd="mshellctl__subcmd__layout__subcmd__list"
                ;;
            mshellctl__subcmd__layout,next)
                cmd="mshellctl__subcmd__layout__subcmd__next"
                ;;
            mshellctl__subcmd__layout,pick)
                cmd="mshellctl__subcmd__layout__subcmd__pick"
                ;;
            mshellctl__subcmd__layout,prev)
                cmd="mshellctl__subcmd__layout__subcmd__prev"
                ;;
            mshellctl__subcmd__layout,preview)
                cmd="mshellctl__subcmd__layout__subcmd__preview"
                ;;
            mshellctl__subcmd__layout,set)
                cmd="mshellctl__subcmd__layout__subcmd__set"
                ;;
            mshellctl__subcmd__layout__subcmd__help,current)
                cmd="mshellctl__subcmd__layout__subcmd__help__subcmd__current"
                ;;
            mshellctl__subcmd__layout__subcmd__help,help)
                cmd="mshellctl__subcmd__layout__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__layout__subcmd__help,list)
                cmd="mshellctl__subcmd__layout__subcmd__help__subcmd__list"
                ;;
            mshellctl__subcmd__layout__subcmd__help,next)
                cmd="mshellctl__subcmd__layout__subcmd__help__subcmd__next"
                ;;
            mshellctl__subcmd__layout__subcmd__help,pick)
                cmd="mshellctl__subcmd__layout__subcmd__help__subcmd__pick"
                ;;
            mshellctl__subcmd__layout__subcmd__help,prev)
                cmd="mshellctl__subcmd__layout__subcmd__help__subcmd__prev"
                ;;
            mshellctl__subcmd__layout__subcmd__help,preview)
                cmd="mshellctl__subcmd__layout__subcmd__help__subcmd__preview"
                ;;
            mshellctl__subcmd__layout__subcmd__help,set)
                cmd="mshellctl__subcmd__layout__subcmd__help__subcmd__set"
                ;;
            mshellctl__subcmd__lock,activate)
                cmd="mshellctl__subcmd__lock__subcmd__activate"
                ;;
            mshellctl__subcmd__lock,check)
                cmd="mshellctl__subcmd__lock__subcmd__check"
                ;;
            mshellctl__subcmd__lock,help)
                cmd="mshellctl__subcmd__lock__subcmd__help"
                ;;
            mshellctl__subcmd__lock__subcmd__help,activate)
                cmd="mshellctl__subcmd__lock__subcmd__help__subcmd__activate"
                ;;
            mshellctl__subcmd__lock__subcmd__help,check)
                cmd="mshellctl__subcmd__lock__subcmd__help__subcmd__check"
                ;;
            mshellctl__subcmd__lock__subcmd__help,help)
                cmd="mshellctl__subcmd__lock__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__log,disable)
                cmd="mshellctl__subcmd__log__subcmd__disable"
                ;;
            mshellctl__subcmd__log,enable)
                cmd="mshellctl__subcmd__log__subcmd__enable"
                ;;
            mshellctl__subcmd__log,help)
                cmd="mshellctl__subcmd__log__subcmd__help"
                ;;
            mshellctl__subcmd__log,level)
                cmd="mshellctl__subcmd__log__subcmd__level"
                ;;
            mshellctl__subcmd__log,open)
                cmd="mshellctl__subcmd__log__subcmd__open"
                ;;
            mshellctl__subcmd__log,path)
                cmd="mshellctl__subcmd__log__subcmd__path"
                ;;
            mshellctl__subcmd__log__subcmd__help,disable)
                cmd="mshellctl__subcmd__log__subcmd__help__subcmd__disable"
                ;;
            mshellctl__subcmd__log__subcmd__help,enable)
                cmd="mshellctl__subcmd__log__subcmd__help__subcmd__enable"
                ;;
            mshellctl__subcmd__log__subcmd__help,help)
                cmd="mshellctl__subcmd__log__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__log__subcmd__help,level)
                cmd="mshellctl__subcmd__log__subcmd__help__subcmd__level"
                ;;
            mshellctl__subcmd__log__subcmd__help,open)
                cmd="mshellctl__subcmd__log__subcmd__help__subcmd__open"
                ;;
            mshellctl__subcmd__log__subcmd__help,path)
                cmd="mshellctl__subcmd__log__subcmd__help__subcmd__path"
                ;;
            mshellctl__subcmd__media,help)
                cmd="mshellctl__subcmd__media__subcmd__help"
                ;;
            mshellctl__subcmd__media,list)
                cmd="mshellctl__subcmd__media__subcmd__list"
                ;;
            mshellctl__subcmd__media,next)
                cmd="mshellctl__subcmd__media__subcmd__next"
                ;;
            mshellctl__subcmd__media,prev)
                cmd="mshellctl__subcmd__media__subcmd__prev"
                ;;
            mshellctl__subcmd__media,status)
                cmd="mshellctl__subcmd__media__subcmd__status"
                ;;
            mshellctl__subcmd__media,toggle)
                cmd="mshellctl__subcmd__media__subcmd__toggle"
                ;;
            mshellctl__subcmd__media__subcmd__help,help)
                cmd="mshellctl__subcmd__media__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__media__subcmd__help,list)
                cmd="mshellctl__subcmd__media__subcmd__help__subcmd__list"
                ;;
            mshellctl__subcmd__media__subcmd__help,next)
                cmd="mshellctl__subcmd__media__subcmd__help__subcmd__next"
                ;;
            mshellctl__subcmd__media__subcmd__help,prev)
                cmd="mshellctl__subcmd__media__subcmd__help__subcmd__prev"
                ;;
            mshellctl__subcmd__media__subcmd__help,status)
                cmd="mshellctl__subcmd__media__subcmd__help__subcmd__status"
                ;;
            mshellctl__subcmd__media__subcmd__help,toggle)
                cmd="mshellctl__subcmd__media__subcmd__help__subcmd__toggle"
                ;;
            mshellctl__subcmd__menu,agents)
                cmd="mshellctl__subcmd__menu__subcmd__agents"
                ;;
            mshellctl__subcmd__menu,ai)
                cmd="mshellctl__subcmd__menu__subcmd__ai"
                ;;
            mshellctl__subcmd__menu,alarm-clock)
                cmd="mshellctl__subcmd__menu__subcmd__alarm__subcmd__clock"
                ;;
            mshellctl__subcmd__menu,audio-dashboard)
                cmd="mshellctl__subcmd__menu__subcmd__audio__subcmd__dashboard"
                ;;
            mshellctl__subcmd__menu,bluetooth)
                cmd="mshellctl__subcmd__menu__subcmd__bluetooth"
                ;;
            mshellctl__subcmd__menu,clipboard)
                cmd="mshellctl__subcmd__menu__subcmd__clipboard"
                ;;
            mshellctl__subcmd__menu,clock)
                cmd="mshellctl__subcmd__menu__subcmd__clock"
                ;;
            mshellctl__subcmd__menu,close-all)
                cmd="mshellctl__subcmd__menu__subcmd__close__subcmd__all"
                ;;
            mshellctl__subcmd__menu,color-picker)
                cmd="mshellctl__subcmd__menu__subcmd__color__subcmd__picker"
                ;;
            mshellctl__subcmd__menu,control-center)
                cmd="mshellctl__subcmd__menu__subcmd__control__subcmd__center"
                ;;
            mshellctl__subcmd__menu,cpu-dashboard)
                cmd="mshellctl__subcmd__menu__subcmd__cpu__subcmd__dashboard"
                ;;
            mshellctl__subcmd__menu,crashes)
                cmd="mshellctl__subcmd__menu__subcmd__crashes"
                ;;
            mshellctl__subcmd__menu,dictation)
                cmd="mshellctl__subcmd__menu__subcmd__dictation"
                ;;
            mshellctl__subcmd__menu,discord-voice)
                cmd="mshellctl__subcmd__menu__subcmd__discord__subcmd__voice"
                ;;
            mshellctl__subcmd__menu,dns)
                cmd="mshellctl__subcmd__menu__subcmd__dns"
                ;;
            mshellctl__subcmd__menu,downloads)
                cmd="mshellctl__subcmd__menu__subcmd__downloads"
                ;;
            mshellctl__subcmd__menu,flatpak-background)
                cmd="mshellctl__subcmd__menu__subcmd__flatpak__subcmd__background"
                ;;
            mshellctl__subcmd__menu,github)
                cmd="mshellctl__subcmd__menu__subcmd__github"
                ;;
            mshellctl__subcmd__menu,help)
                cmd="mshellctl__subcmd__menu__subcmd__help"
                ;;
            mshellctl__subcmd__menu,host-monitor)
                cmd="mshellctl__subcmd__menu__subcmd__host__subcmd__monitor"
                ;;
            mshellctl__subcmd__menu,ip)
                cmd="mshellctl__subcmd__menu__subcmd__ip"
                ;;
            mshellctl__subcmd__menu,keep-awake)
                cmd="mshellctl__subcmd__menu__subcmd__keep__subcmd__awake"
                ;;
            mshellctl__subcmd__menu,keybinds)
                cmd="mshellctl__subcmd__menu__subcmd__keybinds"
                ;;
            mshellctl__subcmd__menu,launcher)
                cmd="mshellctl__subcmd__menu__subcmd__launcher"
                ;;
            mshellctl__subcmd__menu,lyrics)
                cmd="mshellctl__subcmd__menu__subcmd__lyrics"
                ;;
            mshellctl__subcmd__menu,margo-layout)
                cmd="mshellctl__subcmd__menu__subcmd__margo__subcmd__layout"
                ;;
            mshellctl__subcmd__menu,mdash)
                cmd="mshellctl__subcmd__menu__subcmd__mdash"
                ;;
            mshellctl__subcmd__menu,media-player)
                cmd="mshellctl__subcmd__menu__subcmd__media__subcmd__player"
                ;;
            mshellctl__subcmd__menu,mtune)
                cmd="mshellctl__subcmd__menu__subcmd__mtune"
                ;;
            mshellctl__subcmd__menu,network)
                cmd="mshellctl__subcmd__menu__subcmd__network"
                ;;
            mshellctl__subcmd__menu,notes)
                cmd="mshellctl__subcmd__menu__subcmd__notes"
                ;;
            mshellctl__subcmd__menu,notifications)
                cmd="mshellctl__subcmd__menu__subcmd__notifications"
                ;;
            mshellctl__subcmd__menu,plugin)
                cmd="mshellctl__subcmd__menu__subcmd__plugin"
                ;;
            mshellctl__subcmd__menu,podman)
                cmd="mshellctl__subcmd__menu__subcmd__podman"
                ;;
            mshellctl__subcmd__menu,power)
                cmd="mshellctl__subcmd__menu__subcmd__power"
                ;;
            mshellctl__subcmd__menu,privacy)
                cmd="mshellctl__subcmd__menu__subcmd__privacy"
                ;;
            mshellctl__subcmd__menu,qr)
                cmd="mshellctl__subcmd__menu__subcmd__qr"
                ;;
            mshellctl__subcmd__menu,screen-time)
                cmd="mshellctl__subcmd__menu__subcmd__screen__subcmd__time"
                ;;
            mshellctl__subcmd__menu,screenshot)
                cmd="mshellctl__subcmd__menu__subcmd__screenshot"
                ;;
            mshellctl__subcmd__menu,session)
                cmd="mshellctl__subcmd__menu__subcmd__session"
                ;;
            mshellctl__subcmd__menu,shelf)
                cmd="mshellctl__subcmd__menu__subcmd__shelf"
                ;;
            mshellctl__subcmd__menu,ssh-sessions)
                cmd="mshellctl__subcmd__menu__subcmd__ssh__subcmd__sessions"
                ;;
            mshellctl__subcmd__menu,storage)
                cmd="mshellctl__subcmd__menu__subcmd__storage"
                ;;
            mshellctl__subcmd__menu,system-update)
                cmd="mshellctl__subcmd__menu__subcmd__system__subcmd__update"
                ;;
            mshellctl__subcmd__menu,translate)
                cmd="mshellctl__subcmd__menu__subcmd__translate"
                ;;
            mshellctl__subcmd__menu,twilight)
                cmd="mshellctl__subcmd__menu__subcmd__twilight"
                ;;
            mshellctl__subcmd__menu,ufw)
                cmd="mshellctl__subcmd__menu__subcmd__ufw"
                ;;
            mshellctl__subcmd__menu,usb)
                cmd="mshellctl__subcmd__menu__subcmd__usb"
                ;;
            mshellctl__subcmd__menu,valent)
                cmd="mshellctl__subcmd__menu__subcmd__valent"
                ;;
            mshellctl__subcmd__menu,vpn)
                cmd="mshellctl__subcmd__menu__subcmd__vpn"
                ;;
            mshellctl__subcmd__menu,vpn-indicator)
                cmd="mshellctl__subcmd__menu__subcmd__vpn__subcmd__indicator"
                ;;
            mshellctl__subcmd__menu,wallpaper)
                cmd="mshellctl__subcmd__menu__subcmd__wallpaper"
                ;;
            mshellctl__subcmd__menu,weather)
                cmd="mshellctl__subcmd__menu__subcmd__weather"
                ;;
            mshellctl__subcmd__menu__subcmd__help,agents)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__agents"
                ;;
            mshellctl__subcmd__menu__subcmd__help,ai)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__ai"
                ;;
            mshellctl__subcmd__menu__subcmd__help,alarm-clock)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__alarm__subcmd__clock"
                ;;
            mshellctl__subcmd__menu__subcmd__help,audio-dashboard)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__audio__subcmd__dashboard"
                ;;
            mshellctl__subcmd__menu__subcmd__help,bluetooth)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__bluetooth"
                ;;
            mshellctl__subcmd__menu__subcmd__help,clipboard)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__clipboard"
                ;;
            mshellctl__subcmd__menu__subcmd__help,clock)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__clock"
                ;;
            mshellctl__subcmd__menu__subcmd__help,close-all)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__close__subcmd__all"
                ;;
            mshellctl__subcmd__menu__subcmd__help,color-picker)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__color__subcmd__picker"
                ;;
            mshellctl__subcmd__menu__subcmd__help,control-center)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__control__subcmd__center"
                ;;
            mshellctl__subcmd__menu__subcmd__help,cpu-dashboard)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__cpu__subcmd__dashboard"
                ;;
            mshellctl__subcmd__menu__subcmd__help,crashes)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__crashes"
                ;;
            mshellctl__subcmd__menu__subcmd__help,dictation)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__dictation"
                ;;
            mshellctl__subcmd__menu__subcmd__help,discord-voice)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__discord__subcmd__voice"
                ;;
            mshellctl__subcmd__menu__subcmd__help,dns)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__dns"
                ;;
            mshellctl__subcmd__menu__subcmd__help,downloads)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__downloads"
                ;;
            mshellctl__subcmd__menu__subcmd__help,flatpak-background)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__flatpak__subcmd__background"
                ;;
            mshellctl__subcmd__menu__subcmd__help,github)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__github"
                ;;
            mshellctl__subcmd__menu__subcmd__help,help)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__menu__subcmd__help,host-monitor)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__host__subcmd__monitor"
                ;;
            mshellctl__subcmd__menu__subcmd__help,ip)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__ip"
                ;;
            mshellctl__subcmd__menu__subcmd__help,keep-awake)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__keep__subcmd__awake"
                ;;
            mshellctl__subcmd__menu__subcmd__help,keybinds)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__keybinds"
                ;;
            mshellctl__subcmd__menu__subcmd__help,launcher)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__launcher"
                ;;
            mshellctl__subcmd__menu__subcmd__help,lyrics)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__lyrics"
                ;;
            mshellctl__subcmd__menu__subcmd__help,margo-layout)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__margo__subcmd__layout"
                ;;
            mshellctl__subcmd__menu__subcmd__help,mdash)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__mdash"
                ;;
            mshellctl__subcmd__menu__subcmd__help,media-player)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__media__subcmd__player"
                ;;
            mshellctl__subcmd__menu__subcmd__help,mtune)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__mtune"
                ;;
            mshellctl__subcmd__menu__subcmd__help,network)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__network"
                ;;
            mshellctl__subcmd__menu__subcmd__help,notes)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__notes"
                ;;
            mshellctl__subcmd__menu__subcmd__help,notifications)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__notifications"
                ;;
            mshellctl__subcmd__menu__subcmd__help,plugin)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__plugin"
                ;;
            mshellctl__subcmd__menu__subcmd__help,podman)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__podman"
                ;;
            mshellctl__subcmd__menu__subcmd__help,power)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__power"
                ;;
            mshellctl__subcmd__menu__subcmd__help,privacy)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__privacy"
                ;;
            mshellctl__subcmd__menu__subcmd__help,qr)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__qr"
                ;;
            mshellctl__subcmd__menu__subcmd__help,screen-time)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__screen__subcmd__time"
                ;;
            mshellctl__subcmd__menu__subcmd__help,screenshot)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__screenshot"
                ;;
            mshellctl__subcmd__menu__subcmd__help,session)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__session"
                ;;
            mshellctl__subcmd__menu__subcmd__help,shelf)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__shelf"
                ;;
            mshellctl__subcmd__menu__subcmd__help,ssh-sessions)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__ssh__subcmd__sessions"
                ;;
            mshellctl__subcmd__menu__subcmd__help,storage)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__storage"
                ;;
            mshellctl__subcmd__menu__subcmd__help,system-update)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__system__subcmd__update"
                ;;
            mshellctl__subcmd__menu__subcmd__help,translate)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__translate"
                ;;
            mshellctl__subcmd__menu__subcmd__help,twilight)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__twilight"
                ;;
            mshellctl__subcmd__menu__subcmd__help,ufw)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__ufw"
                ;;
            mshellctl__subcmd__menu__subcmd__help,usb)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__usb"
                ;;
            mshellctl__subcmd__menu__subcmd__help,valent)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__valent"
                ;;
            mshellctl__subcmd__menu__subcmd__help,vpn)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__vpn"
                ;;
            mshellctl__subcmd__menu__subcmd__help,vpn-indicator)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__vpn__subcmd__indicator"
                ;;
            mshellctl__subcmd__menu__subcmd__help,wallpaper)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__wallpaper"
                ;;
            mshellctl__subcmd__menu__subcmd__help,weather)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__weather"
                ;;
            mshellctl__subcmd__menu__subcmd__help__subcmd__notifications,clears)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__notifications__subcmd__clears"
                ;;
            mshellctl__subcmd__menu__subcmd__help__subcmd__notifications,count)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__notifications__subcmd__count"
                ;;
            mshellctl__subcmd__menu__subcmd__help__subcmd__notifications,dnd)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__notifications__subcmd__dnd"
                ;;
            mshellctl__subcmd__menu__subcmd__help__subcmd__notifications,read)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__notifications__subcmd__read"
                ;;
            mshellctl__subcmd__menu__subcmd__help__subcmd__session,lock)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__lock"
                ;;
            mshellctl__subcmd__menu__subcmd__help__subcmd__session,logout)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__logout"
                ;;
            mshellctl__subcmd__menu__subcmd__help__subcmd__session,reboot)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__reboot"
                ;;
            mshellctl__subcmd__menu__subcmd__help__subcmd__session,shutdown)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__shutdown"
                ;;
            mshellctl__subcmd__menu__subcmd__help__subcmd__session,suspend)
                cmd="mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__suspend"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications,clears)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__clears"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications,count)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__count"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications,dnd)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__dnd"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications,help)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__help"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications,read)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__read"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications__subcmd__help,clears)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__clears"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications__subcmd__help,count)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__count"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications__subcmd__help,dnd)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__dnd"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications__subcmd__help,help)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__menu__subcmd__notifications__subcmd__help,read)
                cmd="mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__read"
                ;;
            mshellctl__subcmd__menu__subcmd__session,help)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__help"
                ;;
            mshellctl__subcmd__menu__subcmd__session,lock)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__lock"
                ;;
            mshellctl__subcmd__menu__subcmd__session,logout)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__logout"
                ;;
            mshellctl__subcmd__menu__subcmd__session,reboot)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__reboot"
                ;;
            mshellctl__subcmd__menu__subcmd__session,shutdown)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__shutdown"
                ;;
            mshellctl__subcmd__menu__subcmd__session,suspend)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__suspend"
                ;;
            mshellctl__subcmd__menu__subcmd__session__subcmd__help,help)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__menu__subcmd__session__subcmd__help,lock)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__lock"
                ;;
            mshellctl__subcmd__menu__subcmd__session__subcmd__help,logout)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__logout"
                ;;
            mshellctl__subcmd__menu__subcmd__session__subcmd__help,reboot)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__reboot"
                ;;
            mshellctl__subcmd__menu__subcmd__session__subcmd__help,shutdown)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__shutdown"
                ;;
            mshellctl__subcmd__menu__subcmd__session__subcmd__help,suspend)
                cmd="mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__suspend"
                ;;
            mshellctl__subcmd__mtune,help)
                cmd="mshellctl__subcmd__mtune__subcmd__help"
                ;;
            mshellctl__subcmd__mtune,jump)
                cmd="mshellctl__subcmd__mtune__subcmd__jump"
                ;;
            mshellctl__subcmd__mtune,library)
                cmd="mshellctl__subcmd__mtune__subcmd__library"
                ;;
            mshellctl__subcmd__mtune,menu)
                cmd="mshellctl__subcmd__mtune__subcmd__menu"
                ;;
            mshellctl__subcmd__mtune,metadata)
                cmd="mshellctl__subcmd__mtune__subcmd__metadata"
                ;;
            mshellctl__subcmd__mtune,next)
                cmd="mshellctl__subcmd__mtune__subcmd__next"
                ;;
            mshellctl__subcmd__mtune,open)
                cmd="mshellctl__subcmd__mtune__subcmd__open"
                ;;
            mshellctl__subcmd__mtune,pause)
                cmd="mshellctl__subcmd__mtune__subcmd__pause"
                ;;
            mshellctl__subcmd__mtune,play)
                cmd="mshellctl__subcmd__mtune__subcmd__play"
                ;;
            mshellctl__subcmd__mtune,play-pause)
                cmd="mshellctl__subcmd__mtune__subcmd__play__subcmd__pause"
                ;;
            mshellctl__subcmd__mtune,playlist-load)
                cmd="mshellctl__subcmd__mtune__subcmd__playlist__subcmd__load"
                ;;
            mshellctl__subcmd__mtune,playlist-save)
                cmd="mshellctl__subcmd__mtune__subcmd__playlist__subcmd__save"
                ;;
            mshellctl__subcmd__mtune,playlists)
                cmd="mshellctl__subcmd__mtune__subcmd__playlists"
                ;;
            mshellctl__subcmd__mtune,previous)
                cmd="mshellctl__subcmd__mtune__subcmd__previous"
                ;;
            mshellctl__subcmd__mtune,quit)
                cmd="mshellctl__subcmd__mtune__subcmd__quit"
                ;;
            mshellctl__subcmd__mtune,raise)
                cmd="mshellctl__subcmd__mtune__subcmd__raise"
                ;;
            mshellctl__subcmd__mtune,rate)
                cmd="mshellctl__subcmd__mtune__subcmd__rate"
                ;;
            mshellctl__subcmd__mtune,repeat)
                cmd="mshellctl__subcmd__mtune__subcmd__repeat"
                ;;
            mshellctl__subcmd__mtune,repeat-count)
                cmd="mshellctl__subcmd__mtune__subcmd__repeat__subcmd__count"
                ;;
            mshellctl__subcmd__mtune,rescan)
                cmd="mshellctl__subcmd__mtune__subcmd__rescan"
                ;;
            mshellctl__subcmd__mtune,seek)
                cmd="mshellctl__subcmd__mtune__subcmd__seek"
                ;;
            mshellctl__subcmd__mtune,shuffle)
                cmd="mshellctl__subcmd__mtune__subcmd__shuffle"
                ;;
            mshellctl__subcmd__mtune,status)
                cmd="mshellctl__subcmd__mtune__subcmd__status"
                ;;
            mshellctl__subcmd__mtune,stop)
                cmd="mshellctl__subcmd__mtune__subcmd__stop"
                ;;
            mshellctl__subcmd__mtune,toggle-window)
                cmd="mshellctl__subcmd__mtune__subcmd__toggle__subcmd__window"
                ;;
            mshellctl__subcmd__mtune,volume)
                cmd="mshellctl__subcmd__mtune__subcmd__volume"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,help)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,jump)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__jump"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,library)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__library"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,menu)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__menu"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,metadata)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__metadata"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,next)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__next"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,open)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__open"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,pause)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__pause"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,play)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__play"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,play-pause)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__play__subcmd__pause"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,playlist-load)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__playlist__subcmd__load"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,playlist-save)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__playlist__subcmd__save"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,playlists)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__playlists"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,previous)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__previous"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,quit)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__quit"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,raise)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__raise"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,rate)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__rate"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,repeat)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__repeat"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,repeat-count)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__repeat__subcmd__count"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,rescan)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__rescan"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,seek)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__seek"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,shuffle)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__shuffle"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,status)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__status"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,stop)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__stop"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,toggle-window)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__toggle__subcmd__window"
                ;;
            mshellctl__subcmd__mtune__subcmd__help,volume)
                cmd="mshellctl__subcmd__mtune__subcmd__help__subcmd__volume"
                ;;
            mshellctl__subcmd__notification,clear)
                cmd="mshellctl__subcmd__notification__subcmd__clear"
                ;;
            mshellctl__subcmd__notification,count)
                cmd="mshellctl__subcmd__notification__subcmd__count"
                ;;
            mshellctl__subcmd__notification,dnd)
                cmd="mshellctl__subcmd__notification__subcmd__dnd"
                ;;
            mshellctl__subcmd__notification,help)
                cmd="mshellctl__subcmd__notification__subcmd__help"
                ;;
            mshellctl__subcmd__notification,open)
                cmd="mshellctl__subcmd__notification__subcmd__open"
                ;;
            mshellctl__subcmd__notification,read)
                cmd="mshellctl__subcmd__notification__subcmd__read"
                ;;
            mshellctl__subcmd__notification__subcmd__help,clear)
                cmd="mshellctl__subcmd__notification__subcmd__help__subcmd__clear"
                ;;
            mshellctl__subcmd__notification__subcmd__help,count)
                cmd="mshellctl__subcmd__notification__subcmd__help__subcmd__count"
                ;;
            mshellctl__subcmd__notification__subcmd__help,dnd)
                cmd="mshellctl__subcmd__notification__subcmd__help__subcmd__dnd"
                ;;
            mshellctl__subcmd__notification__subcmd__help,help)
                cmd="mshellctl__subcmd__notification__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__notification__subcmd__help,open)
                cmd="mshellctl__subcmd__notification__subcmd__help__subcmd__open"
                ;;
            mshellctl__subcmd__notification__subcmd__help,read)
                cmd="mshellctl__subcmd__notification__subcmd__help__subcmd__read"
                ;;
            mshellctl__subcmd__osk,help)
                cmd="mshellctl__subcmd__osk__subcmd__help"
                ;;
            mshellctl__subcmd__osk,hide)
                cmd="mshellctl__subcmd__osk__subcmd__hide"
                ;;
            mshellctl__subcmd__osk,show)
                cmd="mshellctl__subcmd__osk__subcmd__show"
                ;;
            mshellctl__subcmd__osk,toggle)
                cmd="mshellctl__subcmd__osk__subcmd__toggle"
                ;;
            mshellctl__subcmd__osk__subcmd__help,help)
                cmd="mshellctl__subcmd__osk__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__osk__subcmd__help,hide)
                cmd="mshellctl__subcmd__osk__subcmd__help__subcmd__hide"
                ;;
            mshellctl__subcmd__osk__subcmd__help,show)
                cmd="mshellctl__subcmd__osk__subcmd__help__subcmd__show"
                ;;
            mshellctl__subcmd__osk__subcmd__help,toggle)
                cmd="mshellctl__subcmd__osk__subcmd__help__subcmd__toggle"
                ;;
            mshellctl__subcmd__play,__track)
                cmd="mshellctl__subcmd__play__subcmd____track"
                ;;
            mshellctl__subcmd__play,__ytdlp)
                cmd="mshellctl__subcmd__play__subcmd____ytdlp"
                ;;
            mshellctl__subcmd__play,download)
                cmd="mshellctl__subcmd__play__subcmd__download"
                ;;
            mshellctl__subcmd__play,focus)
                cmd="mshellctl__subcmd__play__subcmd__focus"
                ;;
            mshellctl__subcmd__play,forget)
                cmd="mshellctl__subcmd__play__subcmd__forget"
                ;;
            mshellctl__subcmd__play,help)
                cmd="mshellctl__subcmd__play__subcmd__help"
                ;;
            mshellctl__subcmd__play,pin)
                cmd="mshellctl__subcmd__play__subcmd__pin"
                ;;
            mshellctl__subcmd__play,play)
                cmd="mshellctl__subcmd__play__subcmd__play"
                ;;
            mshellctl__subcmd__play,queue)
                cmd="mshellctl__subcmd__play__subcmd__queue"
                ;;
            mshellctl__subcmd__play,snap)
                cmd="mshellctl__subcmd__play__subcmd__snap"
                ;;
            mshellctl__subcmd__play,start)
                cmd="mshellctl__subcmd__play__subcmd__start"
                ;;
            mshellctl__subcmd__play,stop)
                cmd="mshellctl__subcmd__play__subcmd__stop"
                ;;
            mshellctl__subcmd__play,toggle)
                cmd="mshellctl__subcmd__play__subcmd__toggle"
                ;;
            mshellctl__subcmd__play,wallpaper)
                cmd="mshellctl__subcmd__play__subcmd__wallpaper"
                ;;
            mshellctl__subcmd__play__subcmd__help,__track)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd____track"
                ;;
            mshellctl__subcmd__play__subcmd__help,__ytdlp)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd____ytdlp"
                ;;
            mshellctl__subcmd__play__subcmd__help,download)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__download"
                ;;
            mshellctl__subcmd__play__subcmd__help,focus)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__focus"
                ;;
            mshellctl__subcmd__play__subcmd__help,forget)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__forget"
                ;;
            mshellctl__subcmd__play__subcmd__help,help)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__play__subcmd__help,pin)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__pin"
                ;;
            mshellctl__subcmd__play__subcmd__help,play)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__play"
                ;;
            mshellctl__subcmd__play__subcmd__help,queue)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__queue"
                ;;
            mshellctl__subcmd__play__subcmd__help,snap)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__snap"
                ;;
            mshellctl__subcmd__play__subcmd__help,start)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__start"
                ;;
            mshellctl__subcmd__play__subcmd__help,stop)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__stop"
                ;;
            mshellctl__subcmd__play__subcmd__help,toggle)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__toggle"
                ;;
            mshellctl__subcmd__play__subcmd__help,wallpaper)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__wallpaper"
                ;;
            mshellctl__subcmd__play__subcmd__help__subcmd__wallpaper,start)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__wallpaper__subcmd__start"
                ;;
            mshellctl__subcmd__play__subcmd__help__subcmd__wallpaper,stop)
                cmd="mshellctl__subcmd__play__subcmd__help__subcmd__wallpaper__subcmd__stop"
                ;;
            mshellctl__subcmd__play__subcmd__wallpaper,help)
                cmd="mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help"
                ;;
            mshellctl__subcmd__play__subcmd__wallpaper,start)
                cmd="mshellctl__subcmd__play__subcmd__wallpaper__subcmd__start"
                ;;
            mshellctl__subcmd__play__subcmd__wallpaper,stop)
                cmd="mshellctl__subcmd__play__subcmd__wallpaper__subcmd__stop"
                ;;
            mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help,help)
                cmd="mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help,start)
                cmd="mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help__subcmd__start"
                ;;
            mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help,stop)
                cmd="mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help__subcmd__stop"
                ;;
            mshellctl__subcmd__plugin,help)
                cmd="mshellctl__subcmd__plugin__subcmd__help"
                ;;
            mshellctl__subcmd__plugin,keybind)
                cmd="mshellctl__subcmd__plugin__subcmd__keybind"
                ;;
            mshellctl__subcmd__plugin,list)
                cmd="mshellctl__subcmd__plugin__subcmd__list"
                ;;
            mshellctl__subcmd__plugin,reload)
                cmd="mshellctl__subcmd__plugin__subcmd__reload"
                ;;
            mshellctl__subcmd__plugin__subcmd__help,help)
                cmd="mshellctl__subcmd__plugin__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__plugin__subcmd__help,keybind)
                cmd="mshellctl__subcmd__plugin__subcmd__help__subcmd__keybind"
                ;;
            mshellctl__subcmd__plugin__subcmd__help,list)
                cmd="mshellctl__subcmd__plugin__subcmd__help__subcmd__list"
                ;;
            mshellctl__subcmd__plugin__subcmd__help,reload)
                cmd="mshellctl__subcmd__plugin__subcmd__help__subcmd__reload"
                ;;
            mshellctl__subcmd__power,auto)
                cmd="mshellctl__subcmd__power__subcmd__auto"
                ;;
            mshellctl__subcmd__power,cycle)
                cmd="mshellctl__subcmd__power__subcmd__cycle"
                ;;
            mshellctl__subcmd__power,help)
                cmd="mshellctl__subcmd__power__subcmd__help"
                ;;
            mshellctl__subcmd__power,pause)
                cmd="mshellctl__subcmd__power__subcmd__pause"
                ;;
            mshellctl__subcmd__power,resume)
                cmd="mshellctl__subcmd__power__subcmd__resume"
                ;;
            mshellctl__subcmd__power,set)
                cmd="mshellctl__subcmd__power__subcmd__set"
                ;;
            mshellctl__subcmd__power,status)
                cmd="mshellctl__subcmd__power__subcmd__status"
                ;;
            mshellctl__subcmd__power__subcmd__help,auto)
                cmd="mshellctl__subcmd__power__subcmd__help__subcmd__auto"
                ;;
            mshellctl__subcmd__power__subcmd__help,cycle)
                cmd="mshellctl__subcmd__power__subcmd__help__subcmd__cycle"
                ;;
            mshellctl__subcmd__power__subcmd__help,help)
                cmd="mshellctl__subcmd__power__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__power__subcmd__help,pause)
                cmd="mshellctl__subcmd__power__subcmd__help__subcmd__pause"
                ;;
            mshellctl__subcmd__power__subcmd__help,resume)
                cmd="mshellctl__subcmd__power__subcmd__help__subcmd__resume"
                ;;
            mshellctl__subcmd__power__subcmd__help,set)
                cmd="mshellctl__subcmd__power__subcmd__help__subcmd__set"
                ;;
            mshellctl__subcmd__power__subcmd__help,status)
                cmd="mshellctl__subcmd__power__subcmd__help__subcmd__status"
                ;;
            mshellctl__subcmd__screenrecord,help)
                cmd="mshellctl__subcmd__screenrecord__subcmd__help"
                ;;
            mshellctl__subcmd__screenrecord,start)
                cmd="mshellctl__subcmd__screenrecord__subcmd__start"
                ;;
            mshellctl__subcmd__screenrecord,stop)
                cmd="mshellctl__subcmd__screenrecord__subcmd__stop"
                ;;
            mshellctl__subcmd__screenrecord,toggle)
                cmd="mshellctl__subcmd__screenrecord__subcmd__toggle"
                ;;
            mshellctl__subcmd__screenrecord__subcmd__help,help)
                cmd="mshellctl__subcmd__screenrecord__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__screenrecord__subcmd__help,start)
                cmd="mshellctl__subcmd__screenrecord__subcmd__help__subcmd__start"
                ;;
            mshellctl__subcmd__screenrecord__subcmd__help,stop)
                cmd="mshellctl__subcmd__screenrecord__subcmd__help__subcmd__stop"
                ;;
            mshellctl__subcmd__screenrecord__subcmd__help,toggle)
                cmd="mshellctl__subcmd__screenrecord__subcmd__help__subcmd__toggle"
                ;;
            mshellctl__subcmd__screenshot,cancel)
                cmd="mshellctl__subcmd__screenshot__subcmd__cancel"
                ;;
            mshellctl__subcmd__screenshot,full)
                cmd="mshellctl__subcmd__screenshot__subcmd__full"
                ;;
            mshellctl__subcmd__screenshot,help)
                cmd="mshellctl__subcmd__screenshot__subcmd__help"
                ;;
            mshellctl__subcmd__screenshot,measure)
                cmd="mshellctl__subcmd__screenshot__subcmd__measure"
                ;;
            mshellctl__subcmd__screenshot,ocr)
                cmd="mshellctl__subcmd__screenshot__subcmd__ocr"
                ;;
            mshellctl__subcmd__screenshot,output)
                cmd="mshellctl__subcmd__screenshot__subcmd__output"
                ;;
            mshellctl__subcmd__screenshot,palette)
                cmd="mshellctl__subcmd__screenshot__subcmd__palette"
                ;;
            mshellctl__subcmd__screenshot,qr)
                cmd="mshellctl__subcmd__screenshot__subcmd__qr"
                ;;
            mshellctl__subcmd__screenshot,region)
                cmd="mshellctl__subcmd__screenshot__subcmd__region"
                ;;
            mshellctl__subcmd__screenshot,repeat)
                cmd="mshellctl__subcmd__screenshot__subcmd__repeat"
                ;;
            mshellctl__subcmd__screenshot,select-region)
                cmd="mshellctl__subcmd__screenshot__subcmd__select__subcmd__region"
                ;;
            mshellctl__subcmd__screenshot,window)
                cmd="mshellctl__subcmd__screenshot__subcmd__window"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,cancel)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__cancel"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,full)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__full"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,help)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,measure)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__measure"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,ocr)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__ocr"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,output)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__output"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,palette)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__palette"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,qr)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__qr"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,region)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__region"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,repeat)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__repeat"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,select-region)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__select__subcmd__region"
                ;;
            mshellctl__subcmd__screenshot__subcmd__help,window)
                cmd="mshellctl__subcmd__screenshot__subcmd__help__subcmd__window"
                ;;
            mshellctl__subcmd__session,boot-entries)
                cmd="mshellctl__subcmd__session__subcmd__boot__subcmd__entries"
                ;;
            mshellctl__subcmd__session,help)
                cmd="mshellctl__subcmd__session__subcmd__help"
                ;;
            mshellctl__subcmd__session,lock)
                cmd="mshellctl__subcmd__session__subcmd__lock"
                ;;
            mshellctl__subcmd__session,logout)
                cmd="mshellctl__subcmd__session__subcmd__logout"
                ;;
            mshellctl__subcmd__session,menu)
                cmd="mshellctl__subcmd__session__subcmd__menu"
                ;;
            mshellctl__subcmd__session,reboot)
                cmd="mshellctl__subcmd__session__subcmd__reboot"
                ;;
            mshellctl__subcmd__session,reboot-into)
                cmd="mshellctl__subcmd__session__subcmd__reboot__subcmd__into"
                ;;
            mshellctl__subcmd__session,shutdown)
                cmd="mshellctl__subcmd__session__subcmd__shutdown"
                ;;
            mshellctl__subcmd__session,suspend)
                cmd="mshellctl__subcmd__session__subcmd__suspend"
                ;;
            mshellctl__subcmd__session__subcmd__help,boot-entries)
                cmd="mshellctl__subcmd__session__subcmd__help__subcmd__boot__subcmd__entries"
                ;;
            mshellctl__subcmd__session__subcmd__help,help)
                cmd="mshellctl__subcmd__session__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__session__subcmd__help,lock)
                cmd="mshellctl__subcmd__session__subcmd__help__subcmd__lock"
                ;;
            mshellctl__subcmd__session__subcmd__help,logout)
                cmd="mshellctl__subcmd__session__subcmd__help__subcmd__logout"
                ;;
            mshellctl__subcmd__session__subcmd__help,menu)
                cmd="mshellctl__subcmd__session__subcmd__help__subcmd__menu"
                ;;
            mshellctl__subcmd__session__subcmd__help,reboot)
                cmd="mshellctl__subcmd__session__subcmd__help__subcmd__reboot"
                ;;
            mshellctl__subcmd__session__subcmd__help,reboot-into)
                cmd="mshellctl__subcmd__session__subcmd__help__subcmd__reboot__subcmd__into"
                ;;
            mshellctl__subcmd__session__subcmd__help,shutdown)
                cmd="mshellctl__subcmd__session__subcmd__help__subcmd__shutdown"
                ;;
            mshellctl__subcmd__session__subcmd__help,suspend)
                cmd="mshellctl__subcmd__session__subcmd__help__subcmd__suspend"
                ;;
            mshellctl__subcmd__settings,close)
                cmd="mshellctl__subcmd__settings__subcmd__close"
                ;;
            mshellctl__subcmd__settings,help)
                cmd="mshellctl__subcmd__settings__subcmd__help"
                ;;
            mshellctl__subcmd__settings,open)
                cmd="mshellctl__subcmd__settings__subcmd__open"
                ;;
            mshellctl__subcmd__settings__subcmd__help,close)
                cmd="mshellctl__subcmd__settings__subcmd__help__subcmd__close"
                ;;
            mshellctl__subcmd__settings__subcmd__help,help)
                cmd="mshellctl__subcmd__settings__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__settings__subcmd__help,open)
                cmd="mshellctl__subcmd__settings__subcmd__help__subcmd__open"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer,action)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__action"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer,add)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__add"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer,help)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__help"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer,start)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__start"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer,status)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__status"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer,stop)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__stop"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer__subcmd__help,action)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__action"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer__subcmd__help,add)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__add"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer__subcmd__help,help)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer__subcmd__help,start)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__start"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer__subcmd__help,status)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__status"
                ;;
            mshellctl__subcmd__sleep__subcmd__timer__subcmd__help,stop)
                cmd="mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__stop"
                ;;
            mshellctl__subcmd__theme,bundle)
                cmd="mshellctl__subcmd__theme__subcmd__bundle"
                ;;
            mshellctl__subcmd__theme,get)
                cmd="mshellctl__subcmd__theme__subcmd__get"
                ;;
            mshellctl__subcmd__theme,help)
                cmd="mshellctl__subcmd__theme__subcmd__help"
                ;;
            mshellctl__subcmd__theme,list)
                cmd="mshellctl__subcmd__theme__subcmd__list"
                ;;
            mshellctl__subcmd__theme,set)
                cmd="mshellctl__subcmd__theme__subcmd__set"
                ;;
            mshellctl__subcmd__theme__subcmd__bundle,apply)
                cmd="mshellctl__subcmd__theme__subcmd__bundle__subcmd__apply"
                ;;
            mshellctl__subcmd__theme__subcmd__bundle,help)
                cmd="mshellctl__subcmd__theme__subcmd__bundle__subcmd__help"
                ;;
            mshellctl__subcmd__theme__subcmd__bundle,list)
                cmd="mshellctl__subcmd__theme__subcmd__bundle__subcmd__list"
                ;;
            mshellctl__subcmd__theme__subcmd__bundle__subcmd__help,apply)
                cmd="mshellctl__subcmd__theme__subcmd__bundle__subcmd__help__subcmd__apply"
                ;;
            mshellctl__subcmd__theme__subcmd__bundle__subcmd__help,help)
                cmd="mshellctl__subcmd__theme__subcmd__bundle__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__theme__subcmd__bundle__subcmd__help,list)
                cmd="mshellctl__subcmd__theme__subcmd__bundle__subcmd__help__subcmd__list"
                ;;
            mshellctl__subcmd__theme__subcmd__help,bundle)
                cmd="mshellctl__subcmd__theme__subcmd__help__subcmd__bundle"
                ;;
            mshellctl__subcmd__theme__subcmd__help,get)
                cmd="mshellctl__subcmd__theme__subcmd__help__subcmd__get"
                ;;
            mshellctl__subcmd__theme__subcmd__help,help)
                cmd="mshellctl__subcmd__theme__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__theme__subcmd__help,list)
                cmd="mshellctl__subcmd__theme__subcmd__help__subcmd__list"
                ;;
            mshellctl__subcmd__theme__subcmd__help,set)
                cmd="mshellctl__subcmd__theme__subcmd__help__subcmd__set"
                ;;
            mshellctl__subcmd__theme__subcmd__help__subcmd__bundle,apply)
                cmd="mshellctl__subcmd__theme__subcmd__help__subcmd__bundle__subcmd__apply"
                ;;
            mshellctl__subcmd__theme__subcmd__help__subcmd__bundle,list)
                cmd="mshellctl__subcmd__theme__subcmd__help__subcmd__bundle__subcmd__list"
                ;;
            mshellctl__subcmd__timer,add)
                cmd="mshellctl__subcmd__timer__subcmd__add"
                ;;
            mshellctl__subcmd__timer,cancel)
                cmd="mshellctl__subcmd__timer__subcmd__cancel"
                ;;
            mshellctl__subcmd__timer,clear)
                cmd="mshellctl__subcmd__timer__subcmd__clear"
                ;;
            mshellctl__subcmd__timer,help)
                cmd="mshellctl__subcmd__timer__subcmd__help"
                ;;
            mshellctl__subcmd__timer,list)
                cmd="mshellctl__subcmd__timer__subcmd__list"
                ;;
            mshellctl__subcmd__timer__subcmd__help,add)
                cmd="mshellctl__subcmd__timer__subcmd__help__subcmd__add"
                ;;
            mshellctl__subcmd__timer__subcmd__help,cancel)
                cmd="mshellctl__subcmd__timer__subcmd__help__subcmd__cancel"
                ;;
            mshellctl__subcmd__timer__subcmd__help,clear)
                cmd="mshellctl__subcmd__timer__subcmd__help__subcmd__clear"
                ;;
            mshellctl__subcmd__timer__subcmd__help,help)
                cmd="mshellctl__subcmd__timer__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__timer__subcmd__help,list)
                cmd="mshellctl__subcmd__timer__subcmd__help__subcmd__list"
                ;;
            mshellctl__subcmd__translate,clipboard)
                cmd="mshellctl__subcmd__translate__subcmd__clipboard"
                ;;
            mshellctl__subcmd__translate,help)
                cmd="mshellctl__subcmd__translate__subcmd__help"
                ;;
            mshellctl__subcmd__translate,selection)
                cmd="mshellctl__subcmd__translate__subcmd__selection"
                ;;
            mshellctl__subcmd__translate,text)
                cmd="mshellctl__subcmd__translate__subcmd__text"
                ;;
            mshellctl__subcmd__translate__subcmd__help,clipboard)
                cmd="mshellctl__subcmd__translate__subcmd__help__subcmd__clipboard"
                ;;
            mshellctl__subcmd__translate__subcmd__help,help)
                cmd="mshellctl__subcmd__translate__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__translate__subcmd__help,selection)
                cmd="mshellctl__subcmd__translate__subcmd__help__subcmd__selection"
                ;;
            mshellctl__subcmd__translate__subcmd__help,text)
                cmd="mshellctl__subcmd__translate__subcmd__help__subcmd__text"
                ;;
            mshellctl__subcmd__ufw,allow)
                cmd="mshellctl__subcmd__ufw__subcmd__allow"
                ;;
            mshellctl__subcmd__ufw,delete)
                cmd="mshellctl__subcmd__ufw__subcmd__delete"
                ;;
            mshellctl__subcmd__ufw,deny)
                cmd="mshellctl__subcmd__ufw__subcmd__deny"
                ;;
            mshellctl__subcmd__ufw,disable)
                cmd="mshellctl__subcmd__ufw__subcmd__disable"
                ;;
            mshellctl__subcmd__ufw,enable)
                cmd="mshellctl__subcmd__ufw__subcmd__enable"
                ;;
            mshellctl__subcmd__ufw,help)
                cmd="mshellctl__subcmd__ufw__subcmd__help"
                ;;
            mshellctl__subcmd__ufw,limit)
                cmd="mshellctl__subcmd__ufw__subcmd__limit"
                ;;
            mshellctl__subcmd__ufw,reject)
                cmd="mshellctl__subcmd__ufw__subcmd__reject"
                ;;
            mshellctl__subcmd__ufw,status)
                cmd="mshellctl__subcmd__ufw__subcmd__status"
                ;;
            mshellctl__subcmd__ufw__subcmd__help,allow)
                cmd="mshellctl__subcmd__ufw__subcmd__help__subcmd__allow"
                ;;
            mshellctl__subcmd__ufw__subcmd__help,delete)
                cmd="mshellctl__subcmd__ufw__subcmd__help__subcmd__delete"
                ;;
            mshellctl__subcmd__ufw__subcmd__help,deny)
                cmd="mshellctl__subcmd__ufw__subcmd__help__subcmd__deny"
                ;;
            mshellctl__subcmd__ufw__subcmd__help,disable)
                cmd="mshellctl__subcmd__ufw__subcmd__help__subcmd__disable"
                ;;
            mshellctl__subcmd__ufw__subcmd__help,enable)
                cmd="mshellctl__subcmd__ufw__subcmd__help__subcmd__enable"
                ;;
            mshellctl__subcmd__ufw__subcmd__help,help)
                cmd="mshellctl__subcmd__ufw__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__ufw__subcmd__help,limit)
                cmd="mshellctl__subcmd__ufw__subcmd__help__subcmd__limit"
                ;;
            mshellctl__subcmd__ufw__subcmd__help,reject)
                cmd="mshellctl__subcmd__ufw__subcmd__help__subcmd__reject"
                ;;
            mshellctl__subcmd__ufw__subcmd__help,status)
                cmd="mshellctl__subcmd__ufw__subcmd__help__subcmd__status"
                ;;
            mshellctl__subcmd__vpn,connect)
                cmd="mshellctl__subcmd__vpn__subcmd__connect"
                ;;
            mshellctl__subcmd__vpn,disconnect)
                cmd="mshellctl__subcmd__vpn__subcmd__disconnect"
                ;;
            mshellctl__subcmd__vpn,fastest)
                cmd="mshellctl__subcmd__vpn__subcmd__fastest"
                ;;
            mshellctl__subcmd__vpn,help)
                cmd="mshellctl__subcmd__vpn__subcmd__help"
                ;;
            mshellctl__subcmd__vpn,menu)
                cmd="mshellctl__subcmd__vpn__subcmd__menu"
                ;;
            mshellctl__subcmd__vpn,random)
                cmd="mshellctl__subcmd__vpn__subcmd__random"
                ;;
            mshellctl__subcmd__vpn,reconnect)
                cmd="mshellctl__subcmd__vpn__subcmd__reconnect"
                ;;
            mshellctl__subcmd__vpn,status)
                cmd="mshellctl__subcmd__vpn__subcmd__status"
                ;;
            mshellctl__subcmd__vpn,toggle)
                cmd="mshellctl__subcmd__vpn__subcmd__toggle"
                ;;
            mshellctl__subcmd__vpn__subcmd__help,connect)
                cmd="mshellctl__subcmd__vpn__subcmd__help__subcmd__connect"
                ;;
            mshellctl__subcmd__vpn__subcmd__help,disconnect)
                cmd="mshellctl__subcmd__vpn__subcmd__help__subcmd__disconnect"
                ;;
            mshellctl__subcmd__vpn__subcmd__help,fastest)
                cmd="mshellctl__subcmd__vpn__subcmd__help__subcmd__fastest"
                ;;
            mshellctl__subcmd__vpn__subcmd__help,help)
                cmd="mshellctl__subcmd__vpn__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__vpn__subcmd__help,menu)
                cmd="mshellctl__subcmd__vpn__subcmd__help__subcmd__menu"
                ;;
            mshellctl__subcmd__vpn__subcmd__help,random)
                cmd="mshellctl__subcmd__vpn__subcmd__help__subcmd__random"
                ;;
            mshellctl__subcmd__vpn__subcmd__help,reconnect)
                cmd="mshellctl__subcmd__vpn__subcmd__help__subcmd__reconnect"
                ;;
            mshellctl__subcmd__vpn__subcmd__help,status)
                cmd="mshellctl__subcmd__vpn__subcmd__help__subcmd__status"
                ;;
            mshellctl__subcmd__vpn__subcmd__help,toggle)
                cmd="mshellctl__subcmd__vpn__subcmd__help__subcmd__toggle"
                ;;
            mshellctl__subcmd__wallpaper,help)
                cmd="mshellctl__subcmd__wallpaper__subcmd__help"
                ;;
            mshellctl__subcmd__wallpaper,next)
                cmd="mshellctl__subcmd__wallpaper__subcmd__next"
                ;;
            mshellctl__subcmd__wallpaper,prev)
                cmd="mshellctl__subcmd__wallpaper__subcmd__prev"
                ;;
            mshellctl__subcmd__wallpaper,random)
                cmd="mshellctl__subcmd__wallpaper__subcmd__random"
                ;;
            mshellctl__subcmd__wallpaper__subcmd__help,help)
                cmd="mshellctl__subcmd__wallpaper__subcmd__help__subcmd__help"
                ;;
            mshellctl__subcmd__wallpaper__subcmd__help,next)
                cmd="mshellctl__subcmd__wallpaper__subcmd__help__subcmd__next"
                ;;
            mshellctl__subcmd__wallpaper__subcmd__help,prev)
                cmd="mshellctl__subcmd__wallpaper__subcmd__help__subcmd__prev"
                ;;
            mshellctl__subcmd__wallpaper__subcmd__help,random)
                cmd="mshellctl__subcmd__wallpaper__subcmd__help__subcmd__random"
                ;;
            *)
                ;;
        esac
    done

    case "${cmd}" in
        mshellctl)
            opts="-h -V --help --version quit inspect set-wallpaper menu bar hidden-bar custom-refresh audio bluetooth mtune media brightness log dock lock session notification settings wizard wallpaper theme plugin screenshot screenrecord clipboard translate qr toast gamemode pomodoro timer sleep-timer eyecare calendar vpn power ufw layout osk color play doctor completions help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 1 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio)
            opts="-h --help list status volume-up volume-down volume mute output input switch switch-mic route-next mic-up mic-down mic mic-mute help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help)
            opts="list status volume-up volume-down volume mute output input switch switch-mic route-next mic-up mic-down mic mic-mute help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__input)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__mic)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__mic__subcmd__down)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__mic__subcmd__mute)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__mic__subcmd__up)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__mute)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__output)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__route__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__switch)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__switch__subcmd__mic)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__volume)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__volume__subcmd__down)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__help__subcmd__volume__subcmd__up)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__input)
            opts="-h --help <TARGET>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__list)
            opts="-h --json --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__mic)
            opts="-h --help <PERCENT>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__mic__subcmd__down)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__mic__subcmd__mute)
            opts="-h --help on off"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__mic__subcmd__up)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__mute)
            opts="-h --help on off"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__output)
            opts="-h --help <TARGET>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__route__subcmd__next)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__status)
            opts="-h --json --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__switch)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__switch__subcmd__mic)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__volume)
            opts="-h --help <PERCENT>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__volume__subcmd__down)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__audio__subcmd__volume__subcmd__up)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar)
            opts="-h --help top bottom toggle-all toggle reveal-all show show-all reveal hide-all hide help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__bottom)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__help)
            opts="top bottom toggle-all reveal-all hide-all help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__help__subcmd__bottom)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__help__subcmd__hide__subcmd__all)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__help__subcmd__reveal__subcmd__all)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__help__subcmd__toggle__subcmd__all)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__help__subcmd__top)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__hide__subcmd__all)
            opts="-x -h --exclude --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__reveal__subcmd__all)
            opts="-x -h --exclude --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__toggle__subcmd__all)
            opts="-x -h --exclude --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bar__subcmd__top)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth)
            opts="-h --help toggle connect disconnect connect-number help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__connect)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__connect__subcmd__number)
            opts="-h --help <NUMBER>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__disconnect)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__help)
            opts="toggle connect disconnect connect-number help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__help__subcmd__connect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__help__subcmd__connect__subcmd__number)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__help__subcmd__disconnect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__help__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__bluetooth__subcmd__toggle)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__brightness)
            opts="-h --help up down help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__brightness__subcmd__down)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__brightness__subcmd__help)
            opts="up down help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__brightness__subcmd__help__subcmd__down)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__brightness__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__brightness__subcmd__help__subcmd__up)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__brightness__subcmd__up)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar)
            opts="-h --help today agenda on account help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__account)
            opts="-h --help [ARGS]..."
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__agenda)
            opts="-h --help [DAYS]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__help)
            opts="today agenda on account help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__help__subcmd__account)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__help__subcmd__agenda)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__help__subcmd__on)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__help__subcmd__today)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__on)
            opts="-h --help <DATE>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__calendar__subcmd__today)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard)
            opts="-h --help list copy pin unpin delete clear wipe help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__clear)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__copy)
            opts="-h --help <ID>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__delete)
            opts="-h --help <ID>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__help)
            opts="list copy pin unpin delete clear wipe help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__help__subcmd__clear)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__help__subcmd__copy)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__help__subcmd__delete)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__help__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__help__subcmd__pin)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__help__subcmd__unpin)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__help__subcmd__wipe)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__list)
            opts="-h --json --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__pin)
            opts="-h --help <ID>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__unpin)
            opts="-h --help <ID>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__clipboard__subcmd__wipe)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__color)
            opts="-h --copy --notify --format --lowercase --no-zoom --quiet --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --format)
                    COMPREPLY=($(compgen -W "hex rgb hsl cmyk" -- "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__completions)
            opts="-h --help bash elvish fish powershell zsh"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__custom__subcmd__refresh)
            opts="-h --help [NAME]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock)
            opts="-h --help toggle show hide activate help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__activate)
            opts="-h --help <INDEX>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__help)
            opts="toggle show hide activate help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__help__subcmd__activate)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__help__subcmd__hide)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__help__subcmd__show)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__help__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__hide)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__show)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__dock__subcmd__toggle)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__doctor)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__eyecare)
            opts="-h --help break skip reset on off toggle status"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__gamemode)
            opts="-h --help on off toggle status"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help)
            opts="quit inspect set-wallpaper menu bar hidden-bar custom-refresh audio bluetooth mtune media brightness log dock lock session notification settings wizard wallpaper theme plugin screenshot screenrecord clipboard translate qr toast gamemode pomodoro timer sleep-timer eyecare calendar vpn power ufw layout osk color play doctor completions help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio)
            opts="list status volume-up volume-down volume mute output input switch switch-mic route-next mic-up mic-down mic mic-mute"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__input)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__mic)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__mic__subcmd__down)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__mic__subcmd__mute)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__mic__subcmd__up)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__mute)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__output)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__route__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__switch)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__switch__subcmd__mic)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__volume)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__volume__subcmd__down)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__audio__subcmd__volume__subcmd__up)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bar)
            opts="top bottom toggle-all reveal-all hide-all"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bar__subcmd__bottom)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bar__subcmd__hide__subcmd__all)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bar__subcmd__reveal__subcmd__all)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bar__subcmd__toggle__subcmd__all)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bar__subcmd__top)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bluetooth)
            opts="toggle connect disconnect connect-number"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bluetooth__subcmd__connect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bluetooth__subcmd__connect__subcmd__number)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bluetooth__subcmd__disconnect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__bluetooth__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__brightness)
            opts="up down"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__brightness__subcmd__down)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__brightness__subcmd__up)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__calendar)
            opts="today agenda on account"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__calendar__subcmd__account)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__calendar__subcmd__agenda)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__calendar__subcmd__on)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__calendar__subcmd__today)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__clipboard)
            opts="list copy pin unpin delete clear wipe"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__clipboard__subcmd__clear)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__clipboard__subcmd__copy)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__clipboard__subcmd__delete)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__clipboard__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__clipboard__subcmd__pin)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__clipboard__subcmd__unpin)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__clipboard__subcmd__wipe)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__color)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__completions)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__custom__subcmd__refresh)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__dock)
            opts="toggle show hide activate"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__dock__subcmd__activate)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__dock__subcmd__hide)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__dock__subcmd__show)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__dock__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__doctor)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__eyecare)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__gamemode)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__hidden__subcmd__bar)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__inspect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__layout)
            opts="list current set next prev preview pick"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__layout__subcmd__current)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__layout__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__layout__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__layout__subcmd__pick)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__layout__subcmd__prev)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__layout__subcmd__preview)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__layout__subcmd__set)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__lock)
            opts="activate check"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__lock__subcmd__activate)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__lock__subcmd__check)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__log)
            opts="level enable disable path open"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__log__subcmd__disable)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__log__subcmd__enable)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__log__subcmd__level)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__log__subcmd__open)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__log__subcmd__path)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__media)
            opts="toggle next prev status list"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__media__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__media__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__media__subcmd__prev)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__media__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__media__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu)
            opts="launcher clipboard clock notifications screenshot wallpaper ufw privacy bluetooth cpu-dashboard audio-dashboard system-update valent keep-awake twilight margo-layout weather keybinds alarm-clock control-center ssh-sessions usb shelf storage flatpak-background downloads dictation screen-time discord-voice crashes vpn dns ai podman github host-monitor agents qr notes ip vpn-indicator network power media-player mtune lyrics session mdash plugin translate color-picker close-all"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__agents)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__ai)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__alarm__subcmd__clock)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__audio__subcmd__dashboard)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__bluetooth)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__clipboard)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__clock)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__close__subcmd__all)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__color__subcmd__picker)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__control__subcmd__center)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__cpu__subcmd__dashboard)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__crashes)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__dictation)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__discord__subcmd__voice)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__dns)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__downloads)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__flatpak__subcmd__background)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__github)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__host__subcmd__monitor)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__ip)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__keep__subcmd__awake)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__keybinds)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__launcher)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__lyrics)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__margo__subcmd__layout)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__mdash)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__media__subcmd__player)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__mtune)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__network)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__notes)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__notifications)
            opts="clears read dnd count"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__notifications__subcmd__clears)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__notifications__subcmd__count)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__notifications__subcmd__dnd)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__notifications__subcmd__read)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__plugin)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__podman)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__power)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__privacy)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__qr)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__screen__subcmd__time)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__screenshot)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__session)
            opts="lock logout suspend reboot shutdown"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__lock)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__logout)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__reboot)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__shutdown)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__session__subcmd__suspend)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__shelf)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__ssh__subcmd__sessions)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__storage)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__system__subcmd__update)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__translate)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__twilight)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__ufw)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__usb)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__valent)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__vpn)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__vpn__subcmd__indicator)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__wallpaper)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__menu__subcmd__weather)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune)
            opts="play-pause play pause stop next previous seek volume rate repeat repeat-count shuffle jump open library rescan playlists playlist-load playlist-save status metadata raise toggle-window quit menu"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__jump)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__library)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__menu)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__metadata)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__open)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__pause)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__play)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__play__subcmd__pause)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__playlist__subcmd__load)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__playlist__subcmd__save)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__playlists)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__previous)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__quit)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__raise)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__rate)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__repeat)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__repeat__subcmd__count)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__rescan)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__seek)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__shuffle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__toggle__subcmd__window)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__mtune__subcmd__volume)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__notification)
            opts="open clear read dnd count"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__notification__subcmd__clear)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__notification__subcmd__count)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__notification__subcmd__dnd)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__notification__subcmd__open)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__notification__subcmd__read)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__osk)
            opts="show hide toggle"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__osk__subcmd__hide)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__osk__subcmd__show)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__osk__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play)
            opts="start toggle play queue forget download stop snap pin focus wallpaper __track __ytdlp"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd____track)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd____ytdlp)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__download)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__focus)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__forget)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__pin)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__play)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__queue)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__snap)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__start)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__wallpaper)
            opts="start stop"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__wallpaper__subcmd__start)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__play__subcmd__wallpaper__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__plugin)
            opts="list reload keybind"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__plugin__subcmd__keybind)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__plugin__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__plugin__subcmd__reload)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__pomodoro)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__power)
            opts="status cycle set pause resume auto"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__power__subcmd__auto)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__power__subcmd__cycle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__power__subcmd__pause)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__power__subcmd__resume)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__power__subcmd__set)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__power__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__qr)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__quit)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenrecord)
            opts="start stop toggle"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenrecord__subcmd__start)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenrecord__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenrecord__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot)
            opts="region window output full repeat cancel ocr measure qr palette select-region"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__cancel)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__full)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__measure)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__ocr)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__output)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__palette)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__qr)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__region)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__repeat)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__select__subcmd__region)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__screenshot__subcmd__window)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__session)
            opts="menu lock logout suspend reboot shutdown boot-entries reboot-into"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__session__subcmd__boot__subcmd__entries)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__session__subcmd__lock)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__session__subcmd__logout)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__session__subcmd__menu)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__session__subcmd__reboot)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__session__subcmd__reboot__subcmd__into)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__session__subcmd__shutdown)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__session__subcmd__suspend)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__set__subcmd__wallpaper)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__settings)
            opts="open close"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__settings__subcmd__close)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__settings__subcmd__open)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__sleep__subcmd__timer)
            opts="start add stop status action"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__action)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__add)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__start)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__sleep__subcmd__timer__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__theme)
            opts="list get set bundle"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__theme__subcmd__bundle)
            opts="list apply"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__theme__subcmd__bundle__subcmd__apply)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__theme__subcmd__bundle__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__theme__subcmd__get)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__theme__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__theme__subcmd__set)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__timer)
            opts="add list cancel clear"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__timer__subcmd__add)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__timer__subcmd__cancel)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__timer__subcmd__clear)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__timer__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__toast)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__translate)
            opts="selection clipboard text"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__translate__subcmd__clipboard)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__translate__subcmd__selection)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__translate__subcmd__text)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__ufw)
            opts="status enable disable allow deny reject limit delete"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__ufw__subcmd__allow)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__ufw__subcmd__delete)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__ufw__subcmd__deny)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__ufw__subcmd__disable)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__ufw__subcmd__enable)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__ufw__subcmd__limit)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__ufw__subcmd__reject)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__ufw__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__vpn)
            opts="status connect disconnect toggle reconnect random fastest menu"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__vpn__subcmd__connect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__vpn__subcmd__disconnect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__vpn__subcmd__fastest)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__vpn__subcmd__menu)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__vpn__subcmd__random)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__vpn__subcmd__reconnect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__vpn__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__vpn__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__wallpaper)
            opts="next prev random"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__wallpaper__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__wallpaper__subcmd__prev)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__wallpaper__subcmd__random)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__help__subcmd__wizard)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__hidden__subcmd__bar)
            opts="-h --help <ACTION> [NAME]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__inspect)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout)
            opts="-h --help list current set next prev preview pick help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__current)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__help)
            opts="list current set next prev preview pick help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__help__subcmd__current)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__help__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__help__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__help__subcmd__pick)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__help__subcmd__prev)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__help__subcmd__preview)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__help__subcmd__set)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__list)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__next)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__pick)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__prev)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__preview)
            opts="-h --help <NAME>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__layout__subcmd__set)
            opts="-h --help <NAME>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__lock)
            opts="-h --help activate check help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__lock__subcmd__activate)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__lock__subcmd__check)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__lock__subcmd__help)
            opts="activate check help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__lock__subcmd__help__subcmd__activate)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__lock__subcmd__help__subcmd__check)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__lock__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log)
            opts="-h --help level enable disable path open help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__disable)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__enable)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__help)
            opts="level enable disable path open help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__help__subcmd__disable)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__help__subcmd__enable)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__help__subcmd__level)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__help__subcmd__open)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__help__subcmd__path)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__level)
            opts="-h --help <LEVEL>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__open)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__log__subcmd__path)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media)
            opts="-h --help toggle next prev status list help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__help)
            opts="toggle next prev status list help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__help__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__help__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__help__subcmd__prev)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__help__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__help__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__list)
            opts="-h --json --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__next)
            opts="-h --help [PLAYER]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__prev)
            opts="-h --help [PLAYER]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__status)
            opts="-h --json --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__media__subcmd__toggle)
            opts="-h --help [PLAYER]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu)
            opts="-h --help launcher clipboard clock notifications screenshot wallpaper ufw privacy bluetooth cpu-dashboard audio-dashboard system-update valent keep-awake twilight margo-layout weather keybinds alarm-clock control-center ssh-sessions usb shelf storage flatpak-background downloads dictation screen-time discord-voice crashes vpn dns ai podman github host-monitor agents qr notes ip vpn-indicator network power media-player mtune lyrics session mdash plugin translate color-picker close-all help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__agents)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__ai)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__alarm__subcmd__clock)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__audio__subcmd__dashboard)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__bluetooth)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__clipboard)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__clock)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__close__subcmd__all)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__color__subcmd__picker)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__control__subcmd__center)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__cpu__subcmd__dashboard)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__crashes)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__dictation)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__discord__subcmd__voice)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__dns)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__downloads)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__flatpak__subcmd__background)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__github)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help)
            opts="launcher clipboard clock notifications screenshot wallpaper ufw privacy bluetooth cpu-dashboard audio-dashboard system-update valent keep-awake twilight margo-layout weather keybinds alarm-clock control-center ssh-sessions usb shelf storage flatpak-background downloads dictation screen-time discord-voice crashes vpn dns ai podman github host-monitor agents qr notes ip vpn-indicator network power media-player mtune lyrics session mdash plugin translate color-picker close-all help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__agents)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__ai)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__alarm__subcmd__clock)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__audio__subcmd__dashboard)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__bluetooth)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__clipboard)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__clock)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__close__subcmd__all)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__color__subcmd__picker)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__control__subcmd__center)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__cpu__subcmd__dashboard)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__crashes)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__dictation)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__discord__subcmd__voice)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__dns)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__downloads)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__flatpak__subcmd__background)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__github)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__host__subcmd__monitor)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__ip)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__keep__subcmd__awake)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__keybinds)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__launcher)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__lyrics)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__margo__subcmd__layout)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__mdash)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__media__subcmd__player)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__mtune)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__network)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__notes)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__notifications)
            opts="clears read dnd count"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__notifications__subcmd__clears)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__notifications__subcmd__count)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__notifications__subcmd__dnd)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__notifications__subcmd__read)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__plugin)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__podman)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__power)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__privacy)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__qr)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__screen__subcmd__time)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__screenshot)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__session)
            opts="lock logout suspend reboot shutdown"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__lock)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__logout)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__reboot)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__shutdown)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__session__subcmd__suspend)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__shelf)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__ssh__subcmd__sessions)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__storage)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__system__subcmd__update)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__translate)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__twilight)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__ufw)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__usb)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__valent)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__vpn)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__vpn__subcmd__indicator)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__wallpaper)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__help__subcmd__weather)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__host__subcmd__monitor)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__ip)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__keep__subcmd__awake)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__keybinds)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__launcher)
            opts="-h --tab --list-tabs --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --tab)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__lyrics)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__margo__subcmd__layout)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__mdash)
            opts="-h --help today controls system tools"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__media__subcmd__player)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__mtune)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__network)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notes)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications)
            opts="-h --help clears read dnd count help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__clears)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__count)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__dnd)
            opts="-h --help on off"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__help)
            opts="clears read dnd count help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__clears)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__count)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__dnd)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__help__subcmd__read)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__notifications__subcmd__read)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__plugin)
            opts="-h --help <KEY>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__podman)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__power)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__privacy)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__qr)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__screen__subcmd__time)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__screenshot)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session)
            opts="-h --help lock logout suspend reboot shutdown help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__help)
            opts="lock logout suspend reboot shutdown help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__lock)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__logout)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__reboot)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__shutdown)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__help__subcmd__suspend)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__lock)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__logout)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__reboot)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__shutdown)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__session__subcmd__suspend)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__shelf)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__ssh__subcmd__sessions)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__storage)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__system__subcmd__update)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__translate)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__twilight)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__ufw)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__usb)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__valent)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__vpn)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__vpn__subcmd__indicator)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__wallpaper)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__menu__subcmd__weather)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune)
            opts="-h --help play-pause play pause stop next previous seek volume rate repeat repeat-count shuffle jump open library rescan playlists playlist-load playlist-save status metadata raise toggle-window quit menu help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help)
            opts="play-pause play pause stop next previous seek volume rate repeat repeat-count shuffle jump open library rescan playlists playlist-load playlist-save status metadata raise toggle-window quit menu help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__jump)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__library)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__menu)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__metadata)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__open)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__pause)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__play)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__play__subcmd__pause)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__playlist__subcmd__load)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__playlist__subcmd__save)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__playlists)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__previous)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__quit)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__raise)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__rate)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__repeat)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__repeat__subcmd__count)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__rescan)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__seek)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__shuffle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__toggle__subcmd__window)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__help__subcmd__volume)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__jump)
            opts="-h --help <INDEX>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__library)
            opts="-h --help <PATH>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__menu)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__metadata)
            opts="-h --json --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__next)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__open)
            opts="-h --help <PATH>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__pause)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__play)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__play__subcmd__pause)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__playlist__subcmd__load)
            opts="-h --help <NAME>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__playlist__subcmd__save)
            opts="-h --help <NAME>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__playlists)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__previous)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__quit)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__raise)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__rate)
            opts="-h --help [VALUE]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__repeat)
            opts="-h --help [MODE]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__repeat__subcmd__count)
            opts="-h --help [VALUE]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__rescan)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__seek)
            opts="-h --help <POS>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__shuffle)
            opts="-h --help [STATE]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__status)
            opts="-h --json --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__stop)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__toggle__subcmd__window)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__mtune__subcmd__volume)
            opts="-h --help [VALUE]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification)
            opts="-h --help open clear read dnd count help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__clear)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__count)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__dnd)
            opts="-h --help on off"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__help)
            opts="open clear read dnd count help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__help__subcmd__clear)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__help__subcmd__count)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__help__subcmd__dnd)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__help__subcmd__open)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__help__subcmd__read)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__open)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__notification__subcmd__read)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__osk)
            opts="-h --help show hide toggle help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__osk__subcmd__help)
            opts="show hide toggle help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__osk__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__osk__subcmd__help__subcmd__hide)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__osk__subcmd__help__subcmd__show)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__osk__subcmd__help__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__osk__subcmd__hide)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__osk__subcmd__show)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__osk__subcmd__toggle)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play)
            opts="-h --help start toggle play queue forget download stop snap pin focus wallpaper __track __ytdlp help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd____track)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd____ytdlp)
            opts="-h --help [ARGS]..."
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__download)
            opts="-h --help [TARGET]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__focus)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__forget)
            opts="-h --all --help [ID]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help)
            opts="start toggle play queue forget download stop snap pin focus wallpaper __track __ytdlp help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd____track)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd____ytdlp)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__download)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__focus)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__forget)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__pin)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__play)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__queue)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__snap)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__start)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__wallpaper)
            opts="start stop"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__wallpaper__subcmd__start)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__help__subcmd__wallpaper__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__pin)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__play)
            opts="-h --title --channel --channel-id --duration --help [TARGET]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --title)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --channel)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --channel-id)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --duration)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__queue)
            opts="-h --title --channel --channel-id --duration --help [TARGET]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --title)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --channel)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --channel-id)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --duration)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__snap)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__start)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__stop)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__toggle)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__wallpaper)
            opts="-h --help start stop help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help)
            opts="start stop help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help__subcmd__start)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__wallpaper__subcmd__help__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__wallpaper__subcmd__start)
            opts="-h --output --mute --no-loop --scale --daemon --no-theme --help [SRC]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --output)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --scale)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__play__subcmd__wallpaper__subcmd__stop)
            opts="-h --output --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --output)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__plugin)
            opts="-h --help list reload keybind help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__plugin__subcmd__help)
            opts="list reload keybind help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__plugin__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__plugin__subcmd__help__subcmd__keybind)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__plugin__subcmd__help__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__plugin__subcmd__help__subcmd__reload)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__plugin__subcmd__keybind)
            opts="-h --help <KEY> <ID>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__plugin__subcmd__list)
            opts="-h --names --enabled --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__plugin__subcmd__reload)
            opts="-h --help <KEY>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__pomodoro)
            opts="-h --help toggle start pause skip reset reset-all status"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power)
            opts="-h --help status cycle set pause resume auto help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__auto)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__cycle)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__help)
            opts="status cycle set pause resume auto help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__help__subcmd__auto)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__help__subcmd__cycle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__help__subcmd__pause)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__help__subcmd__resume)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__help__subcmd__set)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__help__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__pause)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__resume)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__set)
            opts="-h --help performance balanced power-saver"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__power__subcmd__status)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__qr)
            opts="-h --clipboard --wifi --hotspot --help [TEXT]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__quit)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenrecord)
            opts="-h --help start stop toggle help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenrecord__subcmd__help)
            opts="start stop toggle help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenrecord__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenrecord__subcmd__help__subcmd__start)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenrecord__subcmd__help__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenrecord__subcmd__help__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenrecord__subcmd__start)
            opts="-h --audio --backend --webcam --help region window output full"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --audio)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --backend)
                    COMPREPLY=($(compgen -W "wf gsr" -- "${cur}"))
                    return 0
                    ;;
                --webcam)
                    COMPREPLY=($(compgen -W "off small medium large" -- "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenrecord__subcmd__stop)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenrecord__subcmd__toggle)
            opts="-h --audio --backend --webcam --help region window output full"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --audio)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --backend)
                    COMPREPLY=($(compgen -W "wf gsr" -- "${cur}"))
                    return 0
                    ;;
                --webcam)
                    COMPREPLY=($(compgen -W "off small medium large" -- "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot)
            opts="-h --help region window output full repeat cancel ocr measure qr palette select-region help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__cancel)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__full)
            opts="-d -h --copy --save --edit --pin --no-notify --delay --help [EDITOR]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --delay)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                -d)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help)
            opts="region window output full repeat cancel ocr measure qr palette select-region help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__cancel)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__full)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__measure)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__ocr)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__output)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__palette)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__qr)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__region)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__repeat)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__select__subcmd__region)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__help__subcmd__window)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__measure)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__ocr)
            opts="-l -t -h --lang --translate --to --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --lang)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                -l)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --to)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__output)
            opts="-d -h --copy --save --edit --pin --no-notify --delay --help [EDITOR]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --delay)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                -d)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__palette)
            opts="-n -h --count --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --count)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                -n)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__qr)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__region)
            opts="-d -h --copy --save --edit --pin --no-notify --delay --help [EDITOR]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --delay)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                -d)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__repeat)
            opts="-d -h --copy --save --edit --pin --no-notify --delay --help [EDITOR]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --delay)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                -d)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__select__subcmd__region)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__screenshot__subcmd__window)
            opts="-d -h --copy --save --edit --pin --no-notify --delay --help [EDITOR]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --delay)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                -d)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session)
            opts="-h --help menu lock logout suspend reboot shutdown boot-entries reboot-into help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__boot__subcmd__entries)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help)
            opts="menu lock logout suspend reboot shutdown boot-entries reboot-into help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help__subcmd__boot__subcmd__entries)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help__subcmd__lock)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help__subcmd__logout)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help__subcmd__menu)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help__subcmd__reboot)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help__subcmd__reboot__subcmd__into)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help__subcmd__shutdown)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__help__subcmd__suspend)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__lock)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__logout)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__menu)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__reboot)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__reboot__subcmd__into)
            opts="-h --help <ENTRY>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__shutdown)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__session__subcmd__suspend)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__set__subcmd__wallpaper)
            opts="-h --help <PATH>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__settings)
            opts="-h --help open close help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__settings__subcmd__close)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__settings__subcmd__help)
            opts="open close help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__settings__subcmd__help__subcmd__close)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__settings__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__settings__subcmd__help__subcmd__open)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__settings__subcmd__open)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer)
            opts="-h --help start add stop status action help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__action)
            opts="-h --help <ACTION>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__add)
            opts="-h --help [MINUTES]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__help)
            opts="start add stop status action help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__action)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__add)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__start)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__help__subcmd__stop)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__start)
            opts="-h --help <MINUTES>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__status)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__sleep__subcmd__timer__subcmd__stop)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme)
            opts="-h --help list get set bundle help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__bundle)
            opts="-h --help list apply help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__bundle__subcmd__apply)
            opts="-h --help <NAME>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__bundle__subcmd__help)
            opts="list apply help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__bundle__subcmd__help__subcmd__apply)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__bundle__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__bundle__subcmd__help__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__bundle__subcmd__list)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__get)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__help)
            opts="list get set bundle help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__help__subcmd__bundle)
            opts="list apply"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__help__subcmd__bundle__subcmd__apply)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__help__subcmd__bundle__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 5 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__help__subcmd__get)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__help__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__help__subcmd__set)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__list)
            opts="-h --names-only --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__theme__subcmd__set)
            opts="-h --help <NAME>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer)
            opts="-h --help add list cancel clear help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__add)
            opts="-h --help <TEXT>..."
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__cancel)
            opts="-h --help <ID>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__clear)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__help)
            opts="add list cancel clear help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__help__subcmd__add)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__help__subcmd__cancel)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__help__subcmd__clear)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__help__subcmd__list)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__timer__subcmd__list)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__toast)
            opts="-h --icon --severity --help <TITLE> [BODY]"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --icon)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --severity)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__translate)
            opts="-h --help selection clipboard text help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__translate__subcmd__clipboard)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__translate__subcmd__help)
            opts="selection clipboard text help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__translate__subcmd__help__subcmd__clipboard)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__translate__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__translate__subcmd__help__subcmd__selection)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__translate__subcmd__help__subcmd__text)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__translate__subcmd__selection)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__translate__subcmd__text)
            opts="-h --help <TEXT>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw)
            opts="-h --help status enable disable allow deny reject limit delete help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__allow)
            opts="-h --proto --from --comment --help <PORT>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --proto)
                    COMPREPLY=($(compgen -W "tcp udp both" -- "${cur}"))
                    return 0
                    ;;
                --from)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --comment)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__delete)
            opts="-h --yes --help <NUMBER>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__deny)
            opts="-h --proto --from --comment --help <PORT>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --proto)
                    COMPREPLY=($(compgen -W "tcp udp both" -- "${cur}"))
                    return 0
                    ;;
                --from)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --comment)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__disable)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__enable)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help)
            opts="status enable disable allow deny reject limit delete help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help__subcmd__allow)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help__subcmd__delete)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help__subcmd__deny)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help__subcmd__disable)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help__subcmd__enable)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help__subcmd__limit)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help__subcmd__reject)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__help__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__limit)
            opts="-h --proto --from --comment --help <PORT>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --proto)
                    COMPREPLY=($(compgen -W "tcp udp both" -- "${cur}"))
                    return 0
                    ;;
                --from)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --comment)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__reject)
            opts="-h --proto --from --comment --help <PORT>"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                --proto)
                    COMPREPLY=($(compgen -W "tcp udp both" -- "${cur}"))
                    return 0
                    ;;
                --from)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                --comment)
                    COMPREPLY=($(compgen -f "${cur}"))
                    return 0
                    ;;
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__ufw__subcmd__status)
            opts="-h --root --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn)
            opts="-h --help status connect disconnect toggle reconnect random fastest menu help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__connect)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__disconnect)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__fastest)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help)
            opts="status connect disconnect toggle reconnect random fastest menu help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help__subcmd__connect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help__subcmd__disconnect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help__subcmd__fastest)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help__subcmd__menu)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help__subcmd__random)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help__subcmd__reconnect)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help__subcmd__status)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__help__subcmd__toggle)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__menu)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__random)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__reconnect)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__status)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__vpn__subcmd__toggle)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wallpaper)
            opts="-h --help next prev random help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wallpaper__subcmd__help)
            opts="next prev random help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wallpaper__subcmd__help__subcmd__help)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wallpaper__subcmd__help__subcmd__next)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wallpaper__subcmd__help__subcmd__prev)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wallpaper__subcmd__help__subcmd__random)
            opts=""
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 4 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wallpaper__subcmd__next)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wallpaper__subcmd__prev)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wallpaper__subcmd__random)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 3 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
        mshellctl__subcmd__wizard)
            opts="-h --help"
            if [[ ${cur} == -* || ${COMP_CWORD} -eq 2 ]] ; then
                COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
                return 0
            fi
            case "${prev}" in
                *)
                    COMPREPLY=()
                    ;;
            esac
            COMPREPLY=( $(compgen -W "${opts}" -- "${cur}") )
            return 0
            ;;
    esac
}

if [[ "${BASH_VERSINFO[0]}" -eq 4 && "${BASH_VERSINFO[1]}" -ge 4 || "${BASH_VERSINFO[0]}" -gt 4 ]]; then
    complete -F _mshellctl -o nosort -o bashdefault -o default mshellctl
else
    complete -F _mshellctl -o bashdefault -o default mshellctl
fi
