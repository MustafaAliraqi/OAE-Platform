//! Embedded, license-attributed OpenDBC snapshot. IDs are filenames without extension.
pub struct DatabaseAsset {
    pub id: &'static str,
    pub filename: &'static str,
    pub content: &'static str,
}
pub static DATABASES: &[DatabaseAsset] = &[
    DatabaseAsset {
        id: "ESR",
        filename: "ESR.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/ESR.dbc"),
    },
    DatabaseAsset {
        id: "FORD_CADS",
        filename: "FORD_CADS.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/FORD_CADS.dbc"),
    },
    DatabaseAsset {
        id: "FORD_CADS_64",
        filename: "FORD_CADS_64.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/FORD_CADS_64.dbc"),
    },
    DatabaseAsset {
        id: "acura_ilx_2016_nidec",
        filename: "acura_ilx_2016_nidec.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/acura_ilx_2016_nidec.dbc"),
    },
    DatabaseAsset {
        id: "bmw_e9x_e8x",
        filename: "bmw_e9x_e8x.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/bmw_e9x_e8x.dbc"),
    },
    DatabaseAsset {
        id: "byd_atto3",
        filename: "byd_atto3.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/byd_atto3.dbc"),
    },
    DatabaseAsset {
        id: "cadillac_ct6_chassis",
        filename: "cadillac_ct6_chassis.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/cadillac_ct6_chassis.dbc"),
    },
    DatabaseAsset {
        id: "cadillac_ct6_object",
        filename: "cadillac_ct6_object.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/cadillac_ct6_object.dbc"),
    },
    DatabaseAsset {
        id: "cadillac_ct6_powertrain",
        filename: "cadillac_ct6_powertrain.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/cadillac_ct6_powertrain.dbc"),
    },
    DatabaseAsset {
        id: "chrysler_cusw",
        filename: "chrysler_cusw.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/chrysler_cusw.dbc"),
    },
    DatabaseAsset {
        id: "chrysler_pacifica_2017_hybrid_private_fusion",
        filename: "chrysler_pacifica_2017_hybrid_private_fusion.dbc",
        content: include_str!(
            "../../../data/automotive/opendbc/dbc/chrysler_pacifica_2017_hybrid_private_fusion.dbc"
        ),
    },
    DatabaseAsset {
        id: "comma_body",
        filename: "comma_body.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/comma_body.dbc"),
    },
    DatabaseAsset {
        id: "fca_giorgio",
        filename: "fca_giorgio.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/fca_giorgio.dbc"),
    },
    DatabaseAsset {
        id: "ford_cgea1_2_bodycan_2011",
        filename: "ford_cgea1_2_bodycan_2011.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/ford_cgea1_2_bodycan_2011.dbc"),
    },
    DatabaseAsset {
        id: "ford_cgea1_2_ptcan_2011",
        filename: "ford_cgea1_2_ptcan_2011.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/ford_cgea1_2_ptcan_2011.dbc"),
    },
    DatabaseAsset {
        id: "ford_fusion_2018_adas",
        filename: "ford_fusion_2018_adas.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/ford_fusion_2018_adas.dbc"),
    },
    DatabaseAsset {
        id: "ford_fusion_2018_pt",
        filename: "ford_fusion_2018_pt.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/ford_fusion_2018_pt.dbc"),
    },
    DatabaseAsset {
        id: "ford_lincoln_base_pt",
        filename: "ford_lincoln_base_pt.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/ford_lincoln_base_pt.dbc"),
    },
    DatabaseAsset {
        id: "gm_global_a_chassis",
        filename: "gm_global_a_chassis.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/gm_global_a_chassis.dbc"),
    },
    DatabaseAsset {
        id: "gm_global_a_high_voltage_management",
        filename: "gm_global_a_high_voltage_management.dbc",
        content: include_str!(
            "../../../data/automotive/opendbc/dbc/gm_global_a_high_voltage_management.dbc"
        ),
    },
    DatabaseAsset {
        id: "gm_global_a_lowspeed",
        filename: "gm_global_a_lowspeed.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/gm_global_a_lowspeed.dbc"),
    },
    DatabaseAsset {
        id: "gm_global_a_lowspeed_1818125",
        filename: "gm_global_a_lowspeed_1818125.dbc",
        content: include_str!(
            "../../../data/automotive/opendbc/dbc/gm_global_a_lowspeed_1818125.dbc"
        ),
    },
    DatabaseAsset {
        id: "gm_global_a_object",
        filename: "gm_global_a_object.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/gm_global_a_object.dbc"),
    },
    DatabaseAsset {
        id: "gm_global_a_powertrain_expansion",
        filename: "gm_global_a_powertrain_expansion.dbc",
        content: include_str!(
            "../../../data/automotive/opendbc/dbc/gm_global_a_powertrain_expansion.dbc"
        ),
    },
    DatabaseAsset {
        id: "gwm_haval_h6_phev_2024",
        filename: "gwm_haval_h6_phev_2024.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/gwm_haval_h6_phev_2024.dbc"),
    },
    DatabaseAsset {
        id: "hongqi_hs5",
        filename: "hongqi_hs5.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/hongqi_hs5.dbc"),
    },
    DatabaseAsset {
        id: "hyundai_2015_ccan",
        filename: "hyundai_2015_ccan.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/hyundai_2015_ccan.dbc"),
    },
    DatabaseAsset {
        id: "hyundai_2015_mcan",
        filename: "hyundai_2015_mcan.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/hyundai_2015_mcan.dbc"),
    },
    DatabaseAsset {
        id: "hyundai_i30_2014",
        filename: "hyundai_i30_2014.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/hyundai_i30_2014.dbc"),
    },
    DatabaseAsset {
        id: "hyundai_santafe_2007",
        filename: "hyundai_santafe_2007.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/hyundai_santafe_2007.dbc"),
    },
    DatabaseAsset {
        id: "luxgen_s5_2015",
        filename: "luxgen_s5_2015.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/luxgen_s5_2015.dbc"),
    },
    DatabaseAsset {
        id: "mazda_2017",
        filename: "mazda_2017.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/mazda_2017.dbc"),
    },
    DatabaseAsset {
        id: "mazda_3_2019",
        filename: "mazda_3_2019.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/mazda_3_2019.dbc"),
    },
    DatabaseAsset {
        id: "mazda_radar",
        filename: "mazda_radar.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/mazda_radar.dbc"),
    },
    DatabaseAsset {
        id: "mazda_rx8",
        filename: "mazda_rx8.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/mazda_rx8.dbc"),
    },
    DatabaseAsset {
        id: "mercedes_benz_e350_2010",
        filename: "mercedes_benz_e350_2010.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/mercedes_benz_e350_2010.dbc"),
    },
    DatabaseAsset {
        id: "mg",
        filename: "mg.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/mg.dbc"),
    },
    DatabaseAsset {
        id: "nissan_xterra_2011",
        filename: "nissan_xterra_2011.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/nissan_xterra_2011.dbc"),
    },
    DatabaseAsset {
        id: "opel_omega_2001",
        filename: "opel_omega_2001.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/opel_omega_2001.dbc"),
    },
    DatabaseAsset {
        id: "psa_aee2010_r3",
        filename: "psa_aee2010_r3.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/psa_aee2010_r3.dbc"),
    },
    DatabaseAsset {
        id: "rivian_park_assist_can",
        filename: "rivian_park_assist_can.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/rivian_park_assist_can.dbc"),
    },
    DatabaseAsset {
        id: "rivian_primary_actuator",
        filename: "rivian_primary_actuator.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/rivian_primary_actuator.dbc"),
    },
    DatabaseAsset {
        id: "tesla_can",
        filename: "tesla_can.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/tesla_can.dbc"),
    },
    DatabaseAsset {
        id: "tesla_model3_party",
        filename: "tesla_model3_party.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/tesla_model3_party.dbc"),
    },
    DatabaseAsset {
        id: "tesla_model3_vehicle",
        filename: "tesla_model3_vehicle.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/tesla_model3_vehicle.dbc"),
    },
    DatabaseAsset {
        id: "tesla_powertrain",
        filename: "tesla_powertrain.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/tesla_powertrain.dbc"),
    },
    DatabaseAsset {
        id: "toyota_2017_ref_pt",
        filename: "toyota_2017_ref_pt.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/toyota_2017_ref_pt.dbc"),
    },
    DatabaseAsset {
        id: "toyota_adas",
        filename: "toyota_adas.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/toyota_adas.dbc"),
    },
    DatabaseAsset {
        id: "toyota_iQ_2009_can",
        filename: "toyota_iQ_2009_can.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/toyota_iQ_2009_can.dbc"),
    },
    DatabaseAsset {
        id: "toyota_prius_2010_pt",
        filename: "toyota_prius_2010_pt.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/toyota_prius_2010_pt.dbc"),
    },
    DatabaseAsset {
        id: "toyota_radar_dsu_tssp",
        filename: "toyota_radar_dsu_tssp.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/toyota_radar_dsu_tssp.dbc"),
    },
    DatabaseAsset {
        id: "toyota_tss2_adas",
        filename: "toyota_tss2_adas.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/toyota_tss2_adas.dbc"),
    },
    DatabaseAsset {
        id: "volvo_v40_2017_pt",
        filename: "volvo_v40_2017_pt.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/volvo_v40_2017_pt.dbc"),
    },
    DatabaseAsset {
        id: "volvo_v60_2015_pt",
        filename: "volvo_v60_2015_pt.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/volvo_v60_2015_pt.dbc"),
    },
    DatabaseAsset {
        id: "vw_mlb",
        filename: "vw_mlb.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/vw_mlb.dbc"),
    },
    DatabaseAsset {
        id: "vw_mqb",
        filename: "vw_mqb.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/vw_mqb.dbc"),
    },
    DatabaseAsset {
        id: "vw_mqbevo",
        filename: "vw_mqbevo.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/vw_mqbevo.dbc"),
    },
    DatabaseAsset {
        id: "vw_pq",
        filename: "vw_pq.dbc",
        content: include_str!("../../../data/automotive/opendbc/dbc/vw_pq.dbc"),
    },
];
pub fn find(id: &str) -> Option<&'static DatabaseAsset> {
    DATABASES.iter().find(|db| db.id == id)
}
