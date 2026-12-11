#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Seg {
    Num(u64),
    /// A digit run wider than `u64`, kept as canonical digits so that two
    /// such components compare exactly instead of both saturating.
    Wide(String),
    Text(String),
}

pub(crate) fn tag_weight(s: &str) -> Option<i32> {
    match s {
        "~" => Some(-10),
        "dev" => Some(-5),
        "alpha" | "a" => Some(0),
        "beta" | "b" => Some(10),
        "milestone" | "m" => Some(15),
        "rc" | "cr" | "c" | "preview" | "pre" => Some(20),
        "snapshot" => Some(25),
        // Release-aliases: Maven `final`/`ga`/`release` and PEP 440 `r`/`rev`
        // mean "the release itself" — weight exactly 30 so they compare equal
        // to no qualifier. `normalized()` strips them trailing-wise.
        "final" | "ga" | "release" => Some(30),
        "^" => Some(32),
        "post" | "sp" | "patch" | "p" => Some(35),
        _ => None,
    }
}

pub(crate) fn is_prerelease_tag(s: &str) -> bool {
    tag_weight(s).is_some_and(|w| w < 30)
}

pub(crate) fn is_postrelease_tag(s: &str) -> bool {
    tag_weight(s).is_some_and(|w| w > 30)
}

pub(crate) fn strip_v(s: &str) -> &str {
    let b = s.as_bytes();
    if b.len() > 1 && (b[0] == b'v' || b[0] == b'V') && b[1].is_ascii_digit() { &s[1..] } else { s }
}

// API aliases, VERS spelling and PURL types. An alias need not be a package type.
macro_rules! ecosystems {
    ($($kind:ident: $name:literal $(| $alias:literal)* => $vers:literal, [$($purl:literal)|*];)*) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub(crate) enum Ecosystem { $($kind,)* }

        impl Ecosystem {
            pub(crate) fn from_str(input: &str) -> Result<Self, String> {
                match input.to_ascii_lowercase().as_str() {
                    $($name $(| $alias)* => Ok(Self::$kind),)*
                    other => Err(format!("unsupported ecosystem '{other}'; expected one of: {}", [$($name),*].join(", "))),
                }
            }

            pub(crate) fn as_str(self) -> &'static str {
                match self { $(Self::$kind => $name,)* }
            }

            pub(crate) fn vers_scheme(self) -> &'static str {
                match self { $(Self::$kind => $vers,)* }
            }

            pub(crate) fn from_purl_type(name: &str) -> Option<Self> {
                match name {
                    $($($purl => Some(Self::$kind),)*)*
                    _ => None,
                }
            }
        }
    };
}

ecosystems! {
    Generic: "generic" => "generic", ["generic" | "cocoapods" | "otp"];
    Semver: "semver" | "semver_strict" | "semver-strict" => "semver", ["vscode-extension"];
    Pep440: "pep440" | "pep-440" | "python" | "pypi" => "pypi", ["pypi" | "python"];
    Debian: "debian" | "dpkg" | "deb" => "deb", ["deb" | "debian" | "opam"];
    Rpm: "rpm" | "redhat" => "rpm", ["rpm"];
    Ruby: "ruby" | "gem" | "rubygems" => "gem", ["gem" | "rubygems"];
    Maven: "maven" | "mvn" => "maven", ["maven"];
    Go: "go" | "golang" => "golang", ["golang" | "go"];
    Npm: "npm" | "node" | "nodejs" => "npm", ["npm"];
    Nuget: "nuget" | "dotnet" => "nuget", ["nuget"];
    Composer: "composer" | "packagist" | "php" => "composer", ["composer"];
    Crates: "crates" | "cargo" | "crates.io" => "cargo", ["cargo" | "crates"];
    Hex: "hex" | "elixir" | "erlang" => "hex", ["hex"];
    Swift: "swift" | "swiftpm" => "swift", ["swift"];
    Calver: "calver" => "calver", [];
    Alpine: "alpine" | "apk" => "apk", ["alpine" | "apk"];
    Docker: "docker" | "oci" => "docker", ["docker" | "oci"];
    Conda: "conda" | "mamba" => "conda", ["conda"];
    Arch: "arch" | "pacman" | "archlinux" => "arch", ["arch" | "pacman" | "alpm"];
    Gentoo: "gentoo" | "portage" => "gentoo", ["gentoo" | "portage"];
    Cran: "cran" | "r" | "r-cran" => "cran", ["cran" | "r"];
    Spack: "spack" => "spack", ["spack"];
    Dart: "dart" | "pub" | "flutter" => "dart", ["pub" | "dart"];
    Julia: "julia" | "pkg" => "julia", ["julia"];
    Terraform: "terraform" | "opentofu" => "terraform", ["terraform" | "opentofu"];
    Helm: "helm" | "chart" | "charts" => "helm", ["helm"];
    Cpan: "cpan" | "perl" => "cpan", ["cpan" | "perl"];
    Nix: "nix" | "nixpkgs" => "nix", ["nix" | "nixpkgs"];
    Homebrew: "homebrew" | "brew" => "homebrew", ["brew" | "homebrew"];
    Freebsd: "freebsd" | "freebsd-pkg" => "freebsd", ["freebsd" | "pkg"];
    Hackage: "hackage" | "cabal" => "hackage", ["hackage"];
    Jdk: "jdk" | "openjdk" | "java-runtime" => "jdk", [];
    Android: "android" => "android", [];
    Bitnami: "bitnami" => "bitnami", ["bitnami"];
}

impl Ecosystem {
    pub(crate) fn uses_semver(self) -> bool {
        matches!(
            self,
            Self::Semver
                | Self::Npm
                | Self::Crates
                | Self::Hex
                | Self::Swift
                | Self::Dart
                | Self::Julia
                | Self::Helm
                | Self::Go
        )
    }
}

pub(crate) fn autodetect_ecosystem(version: &str) -> Ecosystem {
    let lower = version.to_ascii_lowercase();

    // 1. Unambiguous characters
    if lower.contains('!') {
        return Ecosystem::Pep440;
    }
    if lower.contains('~') {
        return Ecosystem::Debian;
    }
    if lower.contains('^') {
        return Ecosystem::Rpm;
    }

    // 2. Strong Substring Markers
    if lower.contains(".post") || lower.contains(".dev") {
        return Ecosystem::Pep440;
    }
    if lower.ends_with("+incompatible") {
        return Ecosystem::Go;
    }
    if lower.ends_with("-snapshot") {
        return Ecosystem::Maven;
    }
    // Conda build strings (`1.0-py38_0`). `.post`/`.dev` are *not* tested here:
    // the PEP 440 check above already claimed them, so repeating them would be
    // dead weight rather than an additional signal.
    if lower.contains("py") && lower.contains('_') {
        return Ecosystem::Conda;
    }
    if lower.contains("_alpha")
        || lower.contains("_beta")
        || lower.contains("_p")
        || lower.contains("_rc")
        || lower.contains("_pre")
    {
        return Ecosystem::Alpine;
    }
    if lower.contains("+deb") || lower.contains("+ubuntu") {
        return Ecosystem::Debian;
    }
    // Check .elN, .fcN, .amznN — require trailing digit to avoid false positives
    // (e.g. "1.0.elegant" should not match .el)
    for (marker, mlen) in [(".el", 3), (".fc", 3), (".amzn", 5)] {
        if let Some(pos) = lower.find(marker) {
            let after = pos + mlen;
            if after < lower.len() && lower.as_bytes()[after].is_ascii_digit() {
                return Ecosystem::Rpm;
            }
        }
    }

    // 3. Regex / Pattern matching
    let bytes = lower.as_bytes();
    for i in 1..bytes.len().saturating_sub(1) {
        if (bytes[i] == b'a' || bytes[i] == b'b')
            && bytes[i - 1].is_ascii_digit()
            && bytes[i + 1].is_ascii_digit()
        {
            return Ecosystem::Pep440;
        }
        if i >= 2
            && bytes[i - 1] == b'r'
            && bytes[i] == b'c'
            && bytes[i - 2].is_ascii_digit()
            && bytes[i + 1].is_ascii_digit()
        {
            return Ecosystem::Pep440;
        }
    }

    if let Some(pos) = lower.rfind("-r")
        && pos > 0
        && pos + 2 < lower.len()
        && lower[pos + 2..].bytes().all(|b| b.is_ascii_digit())
    {
        return Ecosystem::Alpine;
    }

    if !lower.contains('-') && !lower.contains('_') {
        for part in lower.split('.') {
            if part.bytes().any(|b| b.is_ascii_alphabetic())
                && (part == "pre"
                    || part == "rc"
                    || part.starts_with("beta")
                    || part.starts_with("alpha"))
            {
                return Ecosystem::Ruby;
            }
        }
    }

    // 4. Structural Fallbacks
    if let Some(first_part) = lower.split(|c: char| !c.is_ascii_digit()).next()
        && let Ok(year) = first_part.parse::<u32>()
        && (1990..=2100).contains(&year)
        && lower.contains('.')
    {
        return Ecosystem::Calver;
    }

    Ecosystem::Generic
}

#[derive(Debug, Clone)]
pub(crate) struct ParsedVersion {
    pub(crate) raw: String,
    pub(crate) epoch: u64,
    pub(crate) segments: Vec<Seg>,
    pub(crate) build: String,
    pub(crate) is_prerelease: bool,
    pub(crate) is_postrelease: bool,
}

pub(crate) fn parse_generic(input: &str) -> ParsedVersion {
    let raw = input.to_string();
    let trimmed = strip_v(input.trim());

    let (epoch, after_epoch) = {
        let mut found = None;
        for (i, ch) in trimmed.char_indices() {
            if ch == ':' || ch == '!' {
                if let Ok(e) = trimmed[..i].parse::<u64>() {
                    found = Some((e, &trimmed[i + 1..]));
                }
                break;
            }
            if !ch.is_ascii_digit() {
                break;
            }
        }
        found.unwrap_or((0, trimmed))
    };

    let (ver_part, build) = match after_epoch.find('+') {
        Some(pos) => (&after_epoch[..pos], after_epoch[pos + 1..].to_string()),
        None => (after_epoch, String::new()),
    };

    let lower = ver_part.to_ascii_lowercase();
    let bytes = lower.as_bytes();
    let len = bytes.len();
    let mut segs: Vec<Seg> = Vec::with_capacity(16);
    let mut is_pre = false;
    let mut is_post = false;
    let mut i = 0;

    while i < len {
        let ch = bytes[i];
        if ch == b'.' || ch == b'-' || ch == b'_' {
            i += 1;
            continue;
        }
        if ch == b'~' {
            segs.push(Seg::Text("~".into()));
            is_pre = true;
            i += 1;
            continue;
        }
        if ch == b'^' {
            segs.push(Seg::Text("^".into()));
            is_post = true;
            i += 1;
            continue;
        }
        if ch.is_ascii_digit() {
            let start = i;
            while i < len && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let digits = lower[start..i].trim_start_matches('0');
            segs.push(match digits.parse::<u64>() {
                Ok(n) => Seg::Num(n),
                // A zero run leaves no digits; anything else is wider than u64.
                Err(_) if digits.is_empty() => Seg::Num(0),
                Err(_) => Seg::Wide(digits.to_string()),
            });
            continue;
        }
        if ch.is_ascii_alphabetic() {
            let start = i;
            while i < len && bytes[i].is_ascii_alphabetic() {
                i += 1;
            }
            let word = lower[start..i].to_string();
            if is_prerelease_tag(&word) {
                is_pre = true;
            }
            if is_postrelease_tag(&word) {
                is_post = true;
            }
            segs.push(Seg::Text(word));
            continue;
        }
        i += 1;
    }

    ParsedVersion {
        raw,
        epoch,
        segments: segs,
        build,
        is_prerelease: is_pre,
        is_postrelease: is_post,
    }
}

pub(crate) fn parse(input: &str) -> ParsedVersion {
    parse_generic(input)
}
