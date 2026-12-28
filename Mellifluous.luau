-- Copyright (C) 2026 Tildeful

-- Mellifluous.luau is licensed under GNU GPL 3.0. see (https://www.gnu.org/licenses/gpl-3.0.en.html#license-text)
-- Additional permission under GPL 3.0 section 7: you may include `Mellifluous.luau` in a Roblox map or model, and share it, without the rest of that work needing to be GPL licensed. `Mellifluous.luau` itself stays under GPL 3.0.

require(game:GetService("ServerScriptService").Runtime):Init() -- this line here at the top is maybe not needed idk tria is weird

-- this is a modulescript btw for github people
-- mellifluous must run on a localscript, ideally in your maps EffectScript. LocalMapScript is fine but wont replicate to spectators.
-- please read the readme: github.com/tildeful/mellifluous

local Mellifluous = {
	Play = function(id, offset)
		if not id or not offset then
			warn("Mellifluous: Missing ID or offset")
			return
		end
		if string.find(id, "%s") then
			warn("Mellifluous: ID contains whitespace")
			return
		end
		print(
			"mellifluous-player play "
				.. id
				.. " "
				.. offset
				.. " "
				.. DateTime.now().UnixTimestampMillis
				.. " "
				.. "mellifluous-end"
		)
	end,
	Stop = function()
		print("mellifluous-player stop mellifluous-end")
	end,
}

return Mellifluous
