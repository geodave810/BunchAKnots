//! Bead photos from Bunch-a-Beads, built into the program so that they show on
//! every computer and in share links. Another one: add its picture to the
//! `beads` folder (hole from side to side, clear background) and a line here.

/// (name in design files, name to show, picture).
pub const BEADS: &[(&str, &str, &[u8])] = &[
    (
        "Amazonite-oval",
        "Amazonite, oval",
        include_bytes!("../beads/Amazonite-oval.png"),
    ),
    (
        "Amazonite-round",
        "Amazonite",
        include_bytes!("../beads/Amazonite-round.png"),
    ),
    (
        "Amazonite-tube",
        "Amazonite, tube",
        include_bytes!("../beads/Amazonite-tube.png"),
    ),
    (
        "Amethyst-faceted",
        "Amethyst, faceted",
        include_bytes!("../beads/Amethyst-faceted.png"),
    ),
    (
        "Amethyst-round",
        "Amethyst",
        include_bytes!("../beads/Amethyst-round.png"),
    ),
    (
        "Angelite-round",
        "Angelite",
        include_bytes!("../beads/Angelite-round.png"),
    ),
    (
        "Aragonite-round",
        "Aragonite",
        include_bytes!("../beads/Aragonite-round.png"),
    ),
    (
        "BlackJade-round",
        "Black jade",
        include_bytes!("../beads/BlackJade-round.png"),
    ),
    (
        "BlackOnyx-round",
        "Black onyx",
        include_bytes!("../beads/BlackOnyx-round.png"),
    ),
    (
        "BlackTourmaline-round",
        "Black tourmaline",
        include_bytes!("../beads/BlackTourmaline-round.png"),
    ),
    (
        "BleachedWhiteCoral-round",
        "Bleached white coral",
        include_bytes!("../beads/BleachedWhiteCoral-round.png"),
    ),
    (
        "BlueAventurine-round",
        "Blue aventurine",
        include_bytes!("../beads/BlueAventurine-round.png"),
    ),
    (
        "BlueQuartz-round",
        "Blue quartz",
        include_bytes!("../beads/BlueQuartz-round.png"),
    ),
    (
        "Carnelian-round",
        "Carnelian",
        include_bytes!("../beads/Carnelian-round.png"),
    ),
    (
        "ChalkTurquoise-round",
        "Chalk turquoise",
        include_bytes!("../beads/ChalkTurquoise-round.png"),
    ),
    (
        "Chrysoprase-rondelle",
        "Chrysoprase, rondelle",
        include_bytes!("../beads/Chrysoprase-rondelle.png"),
    ),
    (
        "Citrine-oval",
        "Citrine, oval",
        include_bytes!("../beads/Citrine-oval.png"),
    ),
    ("Citrine-round", "Citrine", include_bytes!("../beads/Citrine-round.png")),
    (
        "ClearQuartz-round",
        "Clear quartz",
        include_bytes!("../beads/ClearQuartz-round.png"),
    ),
    ("Coral-round", "Coral", include_bytes!("../beads/Coral-round.png")),
    (
        "DalmatianJasper-round",
        "Dalmatian jasper",
        include_bytes!("../beads/DalmatianJasper-round.png"),
    ),
    (
        "DalmatianJasper-tube",
        "Dalmatian jasper, tube",
        include_bytes!("../beads/DalmatianJasper-tube.png"),
    ),
    (
        "DenimLapis-round",
        "Denim lapis",
        include_bytes!("../beads/DenimLapis-round.png"),
    ),
    (
        "GoldenTigereye-round",
        "Golden tigereye",
        include_bytes!("../beads/GoldenTigereye-round.png"),
    ),
    (
        "GoldensheenObsidian-round",
        "Goldensheen obsidian",
        include_bytes!("../beads/GoldensheenObsidian-round.png"),
    ),
    (
        "GreenAventurine-round",
        "Green aventurine",
        include_bytes!("../beads/GreenAventurine-round.png"),
    ),
    (
        "GreenFluorite-round",
        "Green fluorite",
        include_bytes!("../beads/GreenFluorite-round.png"),
    ),
    (
        "GreenFluorite-tube",
        "Green fluorite, tube",
        include_bytes!("../beads/GreenFluorite-tube.png"),
    ),
    (
        "GreenTourmalinatedQuartz-oval",
        "Green tourmalinated quartz, oval",
        include_bytes!("../beads/GreenTourmalinatedQuartz-oval.png"),
    ),
    ("Howlite-round", "Howlite", include_bytes!("../beads/Howlite-round.png")),
    (
        "IndianBloodStone-round",
        "Indian blood stone",
        include_bytes!("../beads/IndianBloodStone-round.png"),
    ),
    (
        "LavaRocks-round",
        "Lava rocks",
        include_bytes!("../beads/LavaRocks-round.png"),
    ),
    (
        "MahoganyObsidian-round",
        "Mahogany obsidian",
        include_bytes!("../beads/MahoganyObsidian-round.png"),
    ),
    (
        "MossAgate-round",
        "Moss agate",
        include_bytes!("../beads/MossAgate-round.png"),
    ),
    (
        "MultiSerpentine-round",
        "Multi serpentine",
        include_bytes!("../beads/MultiSerpentine-round.png"),
    ),
    (
        "OrbicularJasper-round",
        "Orbicular jasper",
        include_bytes!("../beads/OrbicularJasper-round.png"),
    ),
    (
        "Pietersite-round",
        "Pietersite",
        include_bytes!("../beads/Pietersite-round.png"),
    ),
    (
        "Pyrite-oval",
        "Pyrite, oval",
        include_bytes!("../beads/Pyrite-oval.png"),
    ),
    (
        "RainbowObsidian-round",
        "Rainbow obsidian",
        include_bytes!("../beads/RainbowObsidian-round.png"),
    ),
    (
        "RedGarnet-round",
        "Red garnet",
        include_bytes!("../beads/RedGarnet-round.png"),
    ),
    (
        "RedJasper-round",
        "Red jasper",
        include_bytes!("../beads/RedJasper-round.png"),
    ),
    (
        "RedLava-round",
        "Red lava",
        include_bytes!("../beads/RedLava-round.png"),
    ),
    (
        "RedPictureJasper-round",
        "Red picture jasper",
        include_bytes!("../beads/RedPictureJasper-round.png"),
    ),
    (
        "RedTigereye-round",
        "Red tigereye",
        include_bytes!("../beads/RedTigereye-round.png"),
    ),
    (
        "Rhodonite-round",
        "Rhodonite",
        include_bytes!("../beads/Rhodonite-round.png"),
    ),
    (
        "RoseQuartz-nugget",
        "Rose quartz, nugget",
        include_bytes!("../beads/RoseQuartz-nugget.png"),
    ),
    (
        "RoseQuartz-oval",
        "Rose quartz, oval",
        include_bytes!("../beads/RoseQuartz-oval.png"),
    ),
    (
        "RoseQuartz-round",
        "Rose quartz",
        include_bytes!("../beads/RoseQuartz-round.png"),
    ),
    (
        "RubyInZoisite-round",
        "Ruby in zoisite",
        include_bytes!("../beads/RubyInZoisite-round.png"),
    ),
    (
        "SmokeyQuartz-round",
        "Smokey quartz",
        include_bytes!("../beads/SmokeyQuartz-round.png"),
    ),
    (
        "Sodalite-round",
        "Sodalite",
        include_bytes!("../beads/Sodalite-round.png"),
    ),
    (
        "StripedAgate-oval",
        "Striped agate, oval",
        include_bytes!("../beads/StripedAgate-oval.png"),
    ),
    ("Unakite-round", "Unakite", include_bytes!("../beads/Unakite-round.png")),
    (
        "YellowCalcite-round",
        "Yellow calcite",
        include_bytes!("../beads/YellowCalcite-round.png"),
    ),
];
