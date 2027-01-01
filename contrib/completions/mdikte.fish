# Print an optspec for argparse to handle cmd's options that are independent of any subcommand.
function __fish_mdikte_global_optspecs
	string join \n h/help V/version
end

function __fish_mdikte_needs_command
	# Figure out if the current invocation already has a command.
	set -l cmd (commandline -opc)
	set -e cmd[1]
	argparse -s (__fish_mdikte_global_optspecs) -- $cmd 2>/dev/null
	or return
	if set -q argv[1]
		# Also print the command, so this can be used to figure out what it is.
		echo $argv[1]
		return 1
	end
	return 0
end

function __fish_mdikte_using_subcommand
	set -l cmd (__fish_mdikte_needs_command)
	test -z "$cmd"
	and return 1
	contains -- $cmd[1] $argv
end

complete -c mdikte -n "__fish_mdikte_needs_command" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_needs_command" -s V -l version -d 'Print version'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "run" -d 'Run the service in the foreground (what the systemd unit does)'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "toggle" -d 'Start recording, or stop and write the text'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "start" -d 'Start recording'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "stop" -d 'Stop recording and write the text'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "cancel" -d 'Throw the recording away, or call off the text being made'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "pause" -d 'Hold the recording, or go on with it'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "length" -d 'Pick the text\'s length for the dictation being recorded'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "formality" -d 'Pick its formality'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "command" -d 'Speak a command to the assistant; again to end it. The answer is typed'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "question" -d 'Speak a question about the selected text; again to end it'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "new-conversation" -d 'Let the next command begin a new conversation'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "meeting" -d 'Record a meeting, and list what was recorded'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "transcribe" -d 'Write down an audio or video file'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "compare" -d 'Have every engine that listens write down the same recording: a file, or a kept dictation by its number in the history'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "models" -d 'List the whisper models there are'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "download" -d 'Get a whisper model'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "put" -d 'Put a text of the history into the window in front'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "completions" -d 'Print the completions for a shell'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "status" -d 'Say what it is doing'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "watch" -d 'Print everything that happens, a line of JSON each'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "history" -d 'List the last dictations'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "show" -d 'Print the text of a dictation: "last", or its number in the history'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "delete" -d 'Delete dictations by their number in the history'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "retry" -d 'Try a kept recording again; the text is copied'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "engines" -d 'List the engines that can listen or edit'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "key" -d 'Store the API key of an engine, read from stdin; empty deletes it'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "reload" -d 'Read the settings again'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "unload" -d 'Give back the memory the models on this computer take'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "quit" -d 'End the service'
complete -c mdikte -n "__fish_mdikte_needs_command" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mdikte -n "__fish_mdikte_using_subcommand run" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand toggle" -l second -d 'Listen for the second language'
complete -c mdikte -n "__fish_mdikte_using_subcommand toggle" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand start" -l second -d 'Listen for the second language'
complete -c mdikte -n "__fish_mdikte_using_subcommand start" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand stop" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand cancel" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand pause" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand length" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand formality" -s h -l help -d 'Print help (see more with \'--help\')'
complete -c mdikte -n "__fish_mdikte_using_subcommand command" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand question" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand new-conversation" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -f -a "toggle" -d 'Start, or stop and write the minutes'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -f -a "start"
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -f -a "stop" -d 'Stop, and write the minutes'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -f -a "cancel" -d 'Stop, and keep nothing'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -f -a "list" -d 'List them'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -f -a "show" -d 'Print the minutes and the transcript'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -f -a "write" -d 'Write the minutes of a recorded meeting again'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -f -a "delete"
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and not __fish_seen_subcommand_from toggle start stop cancel list show write delete help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from toggle" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from start" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from stop" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from cancel" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from list" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from show" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from write" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from delete" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from help" -f -a "toggle" -d 'Start, or stop and write the minutes'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from help" -f -a "start"
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from help" -f -a "stop" -d 'Stop, and write the minutes'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from help" -f -a "cancel" -d 'Stop, and keep nothing'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from help" -f -a "list" -d 'List them'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from help" -f -a "show" -d 'Print the minutes and the transcript'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from help" -f -a "write" -d 'Write the minutes of a recorded meeting again'
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from help" -f -a "delete"
complete -c mdikte -n "__fish_mdikte_using_subcommand meeting; and __fish_seen_subcommand_from help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mdikte -n "__fish_mdikte_using_subcommand transcribe" -l srt -d 'Write subtitles too'
complete -c mdikte -n "__fish_mdikte_using_subcommand transcribe" -l edit -d 'Put the text right with the engine that edits'
complete -c mdikte -n "__fish_mdikte_using_subcommand transcribe" -l speakers -d 'Say who speaks, with an engine that can tell'
complete -c mdikte -n "__fish_mdikte_using_subcommand transcribe" -l save -d 'Write next to the file, and not to the terminal'
complete -c mdikte -n "__fish_mdikte_using_subcommand transcribe" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand compare" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand models" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand download" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand put" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand completions" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand status" -l json
complete -c mdikte -n "__fish_mdikte_using_subcommand status" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand watch" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand history" -l limit -d 'How many; 0 for all' -r
complete -c mdikte -n "__fish_mdikte_using_subcommand history" -l json
complete -c mdikte -n "__fish_mdikte_using_subcommand history" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand show" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand delete" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand retry" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand engines" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand key" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand reload" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand unload" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand quit" -s h -l help -d 'Print help'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "run" -d 'Run the service in the foreground (what the systemd unit does)'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "toggle" -d 'Start recording, or stop and write the text'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "start" -d 'Start recording'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "stop" -d 'Stop recording and write the text'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "cancel" -d 'Throw the recording away, or call off the text being made'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "pause" -d 'Hold the recording, or go on with it'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "length" -d 'Pick the text\'s length for the dictation being recorded'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "formality" -d 'Pick its formality'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "command" -d 'Speak a command to the assistant; again to end it. The answer is typed'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "question" -d 'Speak a question about the selected text; again to end it'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "new-conversation" -d 'Let the next command begin a new conversation'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "meeting" -d 'Record a meeting, and list what was recorded'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "transcribe" -d 'Write down an audio or video file'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "compare" -d 'Have every engine that listens write down the same recording: a file, or a kept dictation by its number in the history'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "models" -d 'List the whisper models there are'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "download" -d 'Get a whisper model'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "put" -d 'Put a text of the history into the window in front'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "completions" -d 'Print the completions for a shell'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "status" -d 'Say what it is doing'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "watch" -d 'Print everything that happens, a line of JSON each'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "history" -d 'List the last dictations'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "show" -d 'Print the text of a dictation: "last", or its number in the history'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "delete" -d 'Delete dictations by their number in the history'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "retry" -d 'Try a kept recording again; the text is copied'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "engines" -d 'List the engines that can listen or edit'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "key" -d 'Store the API key of an engine, read from stdin; empty deletes it'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "reload" -d 'Read the settings again'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "unload" -d 'Give back the memory the models on this computer take'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "quit" -d 'End the service'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and not __fish_seen_subcommand_from run toggle start stop cancel pause length formality command question new-conversation meeting transcribe compare models download put completions status watch history show delete retry engines key reload unload quit help" -f -a "help" -d 'Print this message or the help of the given subcommand(s)'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and __fish_seen_subcommand_from meeting" -f -a "toggle" -d 'Start, or stop and write the minutes'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and __fish_seen_subcommand_from meeting" -f -a "start"
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and __fish_seen_subcommand_from meeting" -f -a "stop" -d 'Stop, and write the minutes'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and __fish_seen_subcommand_from meeting" -f -a "cancel" -d 'Stop, and keep nothing'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and __fish_seen_subcommand_from meeting" -f -a "list" -d 'List them'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and __fish_seen_subcommand_from meeting" -f -a "show" -d 'Print the minutes and the transcript'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and __fish_seen_subcommand_from meeting" -f -a "write" -d 'Write the minutes of a recorded meeting again'
complete -c mdikte -n "__fish_mdikte_using_subcommand help; and __fish_seen_subcommand_from meeting" -f -a "delete"
