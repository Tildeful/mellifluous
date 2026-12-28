require(game:GetService("ServerScriptService").Runtime):Init()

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
