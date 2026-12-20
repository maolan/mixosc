use super::catalog::{CATALOG, ProtocolEntry};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ProtocolFamily {
    Core,
    Configuration,
    Channels,
    AuxInputs,
    FxReturns,
    Buses,
    Matrices,
    MainStereo,
    MainMono,
    Dca,
    Effects,
    Outputs,
    Headamps,
    Inserts,
    ShowsAndLibraries,
    Preferences,
    StatusAndActions,
    Usb,
    XLive,
    Meters,
    Subscriptions,
}

impl ProtocolFamily {
    pub const ALL: [Self; 21] = [
        Self::Core,
        Self::Configuration,
        Self::Channels,
        Self::AuxInputs,
        Self::FxReturns,
        Self::Buses,
        Self::Matrices,
        Self::MainStereo,
        Self::MainMono,
        Self::Dca,
        Self::Effects,
        Self::Outputs,
        Self::Headamps,
        Self::Inserts,
        Self::ShowsAndLibraries,
        Self::Preferences,
        Self::StatusAndActions,
        Self::Usb,
        Self::XLive,
        Self::Meters,
        Self::Subscriptions,
    ];

    pub fn prefixes(self) -> &'static [&'static str] {
        match self {
            Self::Core => &[
                "/",
                "/info",
                "/xinfo",
                "/status",
                "/xremote",
                "/node",
                "/showdump",
            ],
            Self::Configuration => &["/config/"],
            Self::Channels => &["/ch/"],
            Self::AuxInputs => &["/auxin/"],
            Self::FxReturns => &["/fxrtn/"],
            Self::Buses => &["/bus/"],
            Self::Matrices => &["/mtx/"],
            Self::MainStereo => &["/main/st/"],
            Self::MainMono => &["/main/m/"],
            Self::Dca => &["/dca/"],
            Self::Effects => &["/fx/"],
            Self::Outputs => &["/outputs/"],
            Self::Headamps => &["/headamp/", "/-ha/"],
            Self::Inserts => &["/-insert/"],
            Self::ShowsAndLibraries => &[
                "/-show", "/-libs", "/add", "/copy", "/save", "/load", "/delete", "/rename",
                "/-undo",
            ],
            Self::Preferences => &["/-prefs/"],
            Self::StatusAndActions => &["/-stat/", "/-action/"],
            Self::Usb => &["/-usb/"],
            Self::XLive => &["/-urec/"],
            Self::Meters => &["/meters"],
            Self::Subscriptions => &[
                "/subscribe",
                "/formatsubscribe",
                "/batchsubscribe",
                "/renew",
                "/unsubscribe",
            ],
        }
    }

    pub fn entries(self) -> impl Iterator<Item = &'static ProtocolEntry> {
        let prefixes = self.prefixes();
        CATALOG.iter().filter(move |entry| {
            prefixes.iter().any(|prefix| {
                if *prefix == "/" {
                    entry.pattern == "/"
                } else {
                    entry.pattern.starts_with(prefix)
                }
            })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_protocol_family_has_catalog_coverage() {
        for family in ProtocolFamily::ALL {
            assert!(family.entries().next().is_some(), "missing {family:?}");
        }
    }

    #[test]
    fn critical_commands_from_each_family_are_present() {
        let required = [
            "/-action/goscene",
            "/config/routing/IN/1-8",
            "/ch/01/automix/group",
            "/auxin/01/mix/1...n/mevel",
            "/fxrtn/01/eq/1...n/f",
            "/bus/01/dyn/on",
            "/mtx/01/insert/on",
            "/main/st/mix/fader",
            "/main/m/mix/fader",
            "/dca/1/fader",
            "/fx/1/par/01",
            "/outputs/main/01/delay/on",
            "/headamp/[000...127]/gain",
            "/-insert/fx[1-8]L",
            "/-show/prepos/current",
            "/-prefs/clockrate",
            "/-stat/solo",
            "/-usb/path",
            "/-urec/session/[001...100]/name",
            "/meters/16",
            "/formatsubscribe",
        ];
        for path in required {
            assert!(
                CATALOG.iter().any(|entry| entry.pattern == path),
                "missing {path}"
            );
        }
    }
}
