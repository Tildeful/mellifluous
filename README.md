# mellifluous

play outside music in [TRIA.os](https://www.roblox.com/games/6311279644/TRIA-os-Escape)

**v1.2.0: linux (sober), mac and windows\*!** windows is *mostly* working: mellifluous fails to exit with roblox, so close it with ctrl+c.

**NOTE: while reading this README, you will encounter linux terminology. to simplify:**

- in file paths, `~` means your home directory (where your downloads and documents are).
- `~/.config` is your operating system's application config directory. on mac it is `~/Library/Application Support` and on windows it is `%APPDATA%`

## what does it actually do

mellifluous allows map makers to specify that their map is better played with another song. An example case of this is using a song that isnt available on roblox (or in unique cases, it allows your map to have mashups like in gd!!). the map still has to use a remix, but players can get the intended experience of the full song with mellifluous. **mellifluous does not automatically fetch music. you must supply it with your own music files.**

**NOTE: map makers still MUST include a remix/replacement song to give your map a shot at being verified.**

## usage

**for map makers, see [For map makers](#for-map-makers) (still read this section too!!)**

**something not working? see [something isnt working](#something-isnt-working)**

## for players/everyone i guess

### dependency

mellifluous requires the `mpv` package. if you're on mac (with `homebrew`) or windows, it will install automatically. if you're on linux, you must install it through your distro's package manager. if you are on mac without `homebrew`, you are on your own to install `mpv`. consider installing `homebrew`

### installation

#### linux & mac

run the install script via a terminal:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://raw.githubusercontent.com/Tildeful/mellifluous/refs/heads/main/scripts/install_unix.sh | sh
```

if for whatever reason you prefer not to use the script, you can [view it line by line](https://github.com/tildeful/mellifluous/blob/main/scripts/install_unix.sh) and run each line yourself.

#### windows

run the install script via a powershell terminal:<br>
**do not run the script as administrator**

```ps1
irm https://raw.githubusercontent.com/tildeful/mellifluous/refs/heads/main/scripts/install_windows.ps1 | iex
```


if for whatever reason you prefer not to use the script, you can [view it line by line](https://github.com/tildeful/mellifluous/blob/main/scripts/install_windows.ps1) and run each line yourself.

### updating

#### linux & mac

in your terminal, run:

```bash
cargo install --git https://github.com/tildeful/mellifluous
```

#### windows

in your terminal, rerun the install script:

```ps1
irm https://raw.githubusercontent.com/tildeful/mellifluous/refs/heads/main/scripts/install_windows.ps1 | iex
```

### attaching the player to roblox

**NOTE: mellifluous will error if roblox is not open on your device.**

Open roblox via a terminal or launcher, **wait for roblox to load**, then in your terminal run:

```bash
mellifluous
```

mellifluous will automatically close within 5 seconds of closing roblox.<br>
<sub>**mellifluous will NOT automatically close on windows in the current version**</sub>

**mellifluous does not inject into or modify roblox in ANY way,** neither is it affiliated with or endorsed by roblox. We cant promise how roblox or tria will view it, so **use mellifluous at your own risk** although we sincerely believe that risk to be very minimal. **if roblox EVER decides to ban mellifluous, we will fully comply. this includes asking map makers to remove mellifluous, however we can reach them**

### files and stuff

the music files used by mellifluous are located at `~/Music/.mellifluous/` on linux and the equivalent home directory on other operating systems. most SongIDs should use the format: `tld.creatorsite.MapName`.<br>
on windows, they should be located at `C:\Users\YourName\Music\.mellifluous\`.

all mellifluous files must be `.mp3`. an example file might look like: `com.tildeful.Example_Map_Name.mp3`.

remember that mellifluous does not automatically supply music for you, you are responsible for supplying the files yourself.

### skipping songs

don't want custom music for a certain map? put its SongID in `~/.config/mellifluous/exceptions.txt`. separate SongIDs with a new line. **mellifluous must be restarted after modifying `exceptions.txt`**

## for map makers

to use mellifluous you must do a few things:

### setting up mellifluous in a map

to use mellifluous, add `Mellifluous.luau` as a ModuleScript child of your map's `EffectScript`. Alternatively download `Mellifluous.rbxm` from the latest [release](https://github.com/tildeful/mellifluous/releases) and add it as a child there. <br>
<sub>you may use your `LocalMapScript`, however it wont replicate to spectators which honestly might not even be an issue but Idk :sob:</sub><br>
Inside your `EffectScript`, `local mellifluous = require(script.Mellifluous)`.

**NOTE: technically there is nothing stopping you from generating and printing your own mellifluous commands. this being said, the ModuleScript is Heavily recommended because a non-perfect command will usually be silently skipped. a tutorial for writing your own commands will not be written, you'll have to study the code yourself.**

### functions

mellifluous has two functions:

```lua
local mellifluous = require(script.Mellifluous)

mellifluous.Play(id, offset) -- plays music, <id> is your SongID and <offset> is your start offset, in seconds. your SongID MUST match the ID used in the filename. Play() will be ignored if a song is already playing.
mellifluous.Stop() -- stops the currently playing music, or does nothing if none is playing.
```

### file locations, naming conventions, etc

your music files will need to be located in `~/Music/.mellifluous/` to play. we strongly recommend using a SongID UNIQUE to your map. multiple maps may have the same name, so make sure your SongID is not just `MapName`. we recommend using `tld.yoursite.MapName` because thats industry standard or whatever idk. theres not Really any format rules but using that format will make life easier for everyone<br>
<sub>`/.mellifluous/` was originally intended to be `/mellifluous/` but due to a typo it has the `.` and im not changing it because its funny</sub>

There are a few rules on how you may name your SongID:

- no double periods (`..`)
- no forward slashes or backslashes (`/` & `\`)
- no non-UTF-8 characters
- no whitespace of any kind

if your SongID doesn't adhere to these rules, mellifluous will ignore it.

an example SongID and filename: `com.tildeful.Example_Map_Name` would be located at `~/Music/.mellifluous/com.tildeful.Example_Map_Name.mp3`

### publishing to an index?

Soon. obviously we cant host a bunch of copyrighted music or whatever but a way to share what music is used in maps would be cool and is like the next step i guess

## something isnt working

before opening an issue, see the section for your usecase. then [open an issue](https://github.com/tildeful/mellifluous/issues)

### i'm a player

before opening an issue, please please Please re-read this readme because Yes mellifluous is gimmicky and its probably some weird step you messed up :sob:

### i'm a map maker

before opening an issue as a map maker, make sure you have tried using the ModuleScript. If you are not using the ModuleScript and have not tried, do not open an issue.

## License

ALL parts of mellifluous are licensed under GNU GPL 3.0, including the ModuleScript.

**Additional permission under GPL 3.0 section 7:** you may include `Mellifluous.luau` in a Roblox map or model, and share it, without the rest of that work needing to be GPL licensed. `Mellifluous.luau` itself stays under GPL 3.0.