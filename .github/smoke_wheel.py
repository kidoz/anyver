"""Run in isolated mode against the installed release wheel."""

from importlib.resources import files

import anyver

package = files("anyver")
assert package.joinpath("py.typed").is_file()
assert package.joinpath("__init__.pyi").is_file()
assert anyver.compare("1.0.0-rc.1", "1.0.0", "semver") < 0
assert "1.2.3" in anyver.VersionRange("^1.0.0", "npm")
assert anyver.osv_affected("15", {"versions": ["15:0"]}, ecosystem="android")
