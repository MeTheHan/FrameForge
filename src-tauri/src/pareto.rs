use crate::models::{
    BottleneckAnalysis, DetectedGame, HardwareProfile, OptimizationPlan, SettingChange,
    SettingLevelOption,
};
use std::collections::HashMap;

struct SettingSpec {
    key: &'static str,
    section: Option<&'static str>,
    display_name: &'static str,
    levels: &'static [(&'static str, &'static str)],
    max_gpu_cost_pct: f32,
    max_cpu_cost_pct: f32,
    max_vram_mb: i32,
    visual_weight: f32,
    category: &'static str,
    reason_template: &'static str,
}

const UE_LEVELS: &[(&str, &str)] = &[
    ("0", "Düşük (Low)"),
    ("1", "Orta (Medium)"),
    ("2", "Yüksek (High)"),
    ("3", "Epik (Epic/Ultra)"),
];

const UE_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "sg.GlobalIlluminationQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Global Illumination (Lumen / GI)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 24.0,
        max_cpu_cost_pct: 6.0,
        max_vram_mb: 650,
        visual_weight: 10.0,
        category: "GPU",
        reason_template: "UE5 Lumen/GI en ağır GPU yüklerinden biridir. Bir kademe düşürmek görsel atmosferi koruyarak devasa FPS kazandırır.",
    },
    SettingSpec {
        key: "sg.ShadowQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Gölge Kalitesi (Shadows)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 18.0,
        max_cpu_cost_pct: 11.0,
        max_vram_mb: 550,
        visual_weight: 8.5,
        category: "CPU",
        reason_template: "Dinamik gölgeler hem GPU gölge haritalarını hem CPU draw-call yükünü zorlar. High/Medium tatlı noktadır.",
    },
    SettingSpec {
        key: "sg.ReflectionQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Yansımalar (Reflections)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 14.0,
        max_cpu_cost_pct: 3.0,
        max_vram_mb: 400,
        visual_weight: 6.0,
        category: "GPU",
        reason_template: "Epik yansımalar ekran dışı ışın hesaplayıp FPS yer; Yüksek/Orta seviyesinde akıcılık belirgin artar.",
    },
    SettingSpec {
        key: "sg.EffectsQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Efektler & Volumetrik Sis (Effects)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 15.0,
        max_cpu_cost_pct: 7.0,
        max_vram_mb: 300,
        visual_weight: 5.0,
        category: "GPU",
        reason_template: "Çatışma ve patlama anlarında %1 Low FPS'i en çok düşüren ayardır. Düşürmek akıcılığı (frame pacing) kurtarır.",
    },
    SettingSpec {
        key: "sg.FoliageQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Bitki Örtüsü (Foliage)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 10.0,
        max_cpu_cost_pct: 10.0,
        max_vram_mb: 250,
        visual_weight: 6.5,
        category: "CPU",
        reason_template: "Açık alanlarda CPU çizim çağrılarını ve GPU alpha-overdraw yükünü ciddi biçimde etkiler.",
    },
    SettingSpec {
        key: "sg.PostProcessQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Post-Processing (Blur / Bloom / AO)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 9.0,
        max_cpu_cost_pct: 1.5,
        max_vram_mb: 180,
        visual_weight: 3.5,
        category: "Clarity",
        reason_template: "Yüksek Post-Process gereksiz bulanıklık/bloom ekleyip GPU harcar; düşürmek görüntüyü daha keskin ve net yapar.",
    },
    SettingSpec {
        key: "sg.ShadingQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Gölgelendirme (Shading)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 11.0,
        max_cpu_cost_pct: 2.0,
        max_vram_mb: 150,
        visual_weight: 7.0,
        category: "GPU",
        reason_template: "Materyal shader karmaşıklığını kontrol eder; Medium/High görsel kaliteyi bozmadan GPU yükünü rahatlatır.",
    },
    SettingSpec {
        key: "sg.ViewDistanceQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Görüş Mesafesi (View Distance)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 6.0,
        max_cpu_cost_pct: 13.0,
        max_vram_mb: 350,
        visual_weight: 9.0,
        category: "CPU",
        reason_template: "Uzak objelerin LOD mesafesini belirler. CPU darboğazında en etkili ayar; rekabetçide düşman görünürlüğü için yüksek tutulur.",
    },
    SettingSpec {
        key: "sg.TextureQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Doku Kalitesi (Textures)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 2.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 2400,
        visual_weight: 30.0,
        category: "VRAM",
        reason_template: "VRAM bütçesi yettiği sürece neredeyse %0 FPS kaybıyla en yüksek görsel kaliteyi verir! Yalnızca VRAM darboğazında düşürülür.",
    },
    SettingSpec {
        key: "sg.AntiAliasingQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Kenar Yumuşatma (Anti-Aliasing)",
        levels: UE_LEVELS,
        max_gpu_cost_pct: 7.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 200,
        visual_weight: 8.0,
        category: "Clarity",
        reason_template: "DLSS/FSR/TSR kullanırken aşırı AA yerine dengeli seviye hem keskinlik hem performans sağlar.",
    },
];

const CS2_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "setting.csm_max_shadow_dist_ratio",
        section: None,
        display_name: "Dinamik Gölge Kalitesi",
        levels: &[("0", "Düşük"), ("1", "Yüksek (Rekabetçi Önerilen)")],
        max_gpu_cost_pct: 10.0,
        max_cpu_cost_pct: 4.0,
        max_vram_mb: 200,
        visual_weight: 22.0,
        category: "Clarity",
        reason_template: "CS2'de oyuncu gölgelerini köşeden görmek rekabetçi avantajdır; bu yüzden High tutulur.",
    },
    SettingSpec {
        key: "setting.msaa_samples",
        section: None,
        display_name: "MSAA Kenar Yumuşatma",
        levels: &[("0", "Kapalı"), ("2", "2x MSAA"), ("4", "4x MSAA"), ("8", "8x MSAA")],
        max_gpu_cost_pct: 26.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 450,
        visual_weight: 10.0,
        category: "GPU",
        reason_template: "8x MSAA GPU'yu aşırı zorlar. 2x veya 4x MSAA neredeyse aynı keskinlikle çok daha yüksek %1 Low FPS verir.",
    },
    SettingSpec {
        key: "setting.r_aoproxy_enable",
        section: None,
        display_name: "Ambient Occlusion (Ortam Kapatma)",
        levels: &[("0", "Kapalı"), ("1", "Açık")],
        max_gpu_cost_pct: 11.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 150,
        visual_weight: 4.0,
        category: "GPU",
        reason_template: "Rekabetçi oyunda karanlık köşeleri gereksiz koyulaştırır ve %8–12 FPS yer.",
    },
    SettingSpec {
        key: "setting.r_particle_shadows",
        section: None,
        display_name: "Partikül Gölgeleri (Smoke/Molotov)",
        levels: &[("0", "Kapalı"), ("1", "Açık")],
        max_gpu_cost_pct: 14.0,
        max_cpu_cost_pct: 5.0,
        max_vram_mb: 120,
        visual_weight: 3.0,
        category: "GPU",
        reason_template: "Smoke ve Molotov içinde yaşanan ani FPS düşüşlerinin (frame drop) 1 numaralı sebebidir.",
    },
    SettingSpec {
        key: "setting.shaderquality",
        section: None,
        display_name: "Shader Detayı",
        levels: &[("0", "Düşük"), ("1", "Yüksek")],
        max_gpu_cost_pct: 9.0,
        max_cpu_cost_pct: 2.0,
        max_vram_mb: 250,
        visual_weight: 6.0,
        category: "GPU",
        reason_template: "Düşük shader detayı görüş netliğini artırır ve GPU yükünü azaltır.",
    },
    SettingSpec {
        key: "setting.mat_vsync",
        section: None,
        display_name: "Dikey Senkronizasyon (V-Sync)",
        levels: &[("0", "Kapalı (En Düşük Gecikme)"), ("1", "Açık")],
        max_gpu_cost_pct: 0.0,
        max_cpu_cost_pct: 0.0,
        max_vram_mb: 0,
        visual_weight: 1.0,
        category: "Sync",
        reason_template: "V-Sync açıkken fare giriş gecikmesi (input lag) ciddi artar; FPS oyunlarında kapatılmalıdır.",
    },
    SettingSpec {
        key: "setting.r_low_latency",
        section: None,
        display_name: "NVIDIA Reflex Düşük Gecikme",
        levels: &[("0", "Kapalı"), ("1", "Açık"), ("2", "Açık + Boost")],
        max_gpu_cost_pct: 0.0,
        max_cpu_cost_pct: 0.0,
        max_vram_mb: 0,
        visual_weight: 25.0,
        category: "Sync",
        reason_template: "Render kuyruğunu boşaltarak sistem gecikmesini (click-to-photon) %20–35 azaltır.",
    },
];

const CP2077_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "VolumetricFogResolution",
        section: None,
        display_name: "Volumetrik Sis Çözünürlüğü",
        levels: &[("Low", "Düşük"), ("Medium", "Orta"), ("High", "Yüksek"), ("Ultra", "Ultra")],
        max_gpu_cost_pct: 22.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 320,
        visual_weight: 3.5,
        category: "GPU",
        reason_template: "Cyberpunk 2077'de Ultra→Medium düşürmek %18'e kadar FPS kazandırır, görsel fark neredeyse sıfırdır!",
    },
    SettingSpec {
        key: "VolumetricCloudsQuality",
        section: None,
        display_name: "Volumetrik Bulut Kalitesi",
        levels: &[("Off", "Kapalı"), ("Medium", "Orta"), ("High", "Yüksek"), ("Ultra", "Ultra")],
        max_gpu_cost_pct: 10.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 150,
        visual_weight: 3.0,
        category: "GPU",
        reason_template: "Gece şehrinde gökyüzüne bakmadığın sürece boş yere %8–10 GPU harcar; Medium tatlı noktadır.",
    },
    SettingSpec {
        key: "ScreenSpaceReflectionsQuality",
        section: None,
        display_name: "Ekran Alanı Yansımaları (SSR)",
        levels: &[("Off", "Kapalı"), ("Low", "Düşük"), ("Medium", "Orta"), ("High", "Yüksek"), ("Ultra", "Ultra"), ("Psycho", "Psycho")],
        max_gpu_cost_pct: 24.0,
        max_cpu_cost_pct: 2.0,
        max_vram_mb: 350,
        visual_weight: 7.5,
        category: "GPU",
        reason_template: "Psycho/Ultra SSR ıslak zeminde devasa GPU yer; High veya Medium yağmurlu sahnelerde bile akıcılığı korur.",
    },
    SettingSpec {
        key: "CascadedShadowsResolution",
        section: None,
        display_name: "Kademeli Gölge Çözünürlüğü",
        levels: &[("Low", "Düşük"), ("Medium", "Orta"), ("High", "Yüksek")],
        max_gpu_cost_pct: 12.0,
        max_cpu_cost_pct: 6.0,
        max_vram_mb: 400,
        visual_weight: 6.0,
        category: "CPU",
        reason_template: "Gündüz sürüş sahnelerinde hem GPU hem CPU yükünü dengeler.",
    },
    SettingSpec {
        key: "AmbientOcclusion",
        section: None,
        display_name: "Ortam Kapatma (Ambient Occlusion)",
        levels: &[("Off", "Kapalı"), ("Low", "Düşük"), ("Medium", "Orta"), ("High", "Yüksek")],
        max_gpu_cost_pct: 11.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 180,
        visual_weight: 6.0,
        category: "GPU",
        reason_template: "Low/Medium arası görsel derinliği korurken %8 civarı GPU rahatlatır.",
    },
    SettingSpec {
        key: "CrowdDensity",
        section: None,
        display_name: "Kalabalık Yoğunluğu (Crowd Density)",
        levels: &[("Low", "Düşük"), ("Medium", "Orta"), ("High", "Yüksek")],
        max_gpu_cost_pct: 3.0,
        max_cpu_cost_pct: 22.0,
        max_vram_mb: 250,
        visual_weight: 9.0,
        category: "CPU",
        reason_template: "Night City'de CPU darboğazının 1 numaralı sebebidir! CPU çekirdekleri tıkanıyorsa Medium yapmak %1 Low'u fırlatır.",
    },
    SettingSpec {
        key: "RayTracing",
        section: None,
        display_name: "Ray Tracing (Işın İzleme)",
        levels: &[("false", "Kapalı"), ("true", "Açık")],
        max_gpu_cost_pct: 38.0,
        max_cpu_cost_pct: 16.0,
        max_vram_mb: 1800,
        visual_weight: 16.0,
        category: "GPU",
        reason_template: "Hem GPU, hem CPU (BVH) hem de 1.8 GB+ VRAM tüketir. Yalnızca üst seviye (A/S-Tier) ve 12 GB+ VRAM kartlarda önerilir.",
    },
];

const GTAV_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "GrassQuality",
        section: None,
        display_name: "Çim Kalitesi (Grass Quality)",
        levels: &[("0", "Normal"), ("1", "Yüksek (High)"), ("2", "Çok Yüksek"), ("3", "Ultra")],
        max_gpu_cost_pct: 28.0,
        max_cpu_cost_pct: 8.0,
        max_vram_mb: 250,
        visual_weight: 5.5,
        category: "GPU",
        reason_template: "GTA V'te Ultra Grass kırsal alanlarda FPS'i yarıya düşürür! High seviyesinde neredeyse aynı görünümle +%25 FPS verir.",
    },
    SettingSpec {
        key: "ShadowQuality",
        section: None,
        display_name: "Gölge Kalitesi",
        levels: &[("1", "Normal"), ("2", "Yüksek"), ("3", "Çok Yüksek")],
        max_gpu_cost_pct: 16.0,
        max_cpu_cost_pct: 7.0,
        max_vram_mb: 350,
        visual_weight: 8.0,
        category: "CPU",
        reason_template: "Yüksek seviyesi keskin gölgelerle dengeli performans sunar.",
    },
    SettingSpec {
        key: "ReflectionMSAA",
        section: None,
        display_name: "Yansıma MSAA",
        levels: &[("0", "Kapalı"), ("2", "2x"), ("4", "4x"), ("8", "8x")],
        max_gpu_cost_pct: 18.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 200,
        visual_weight: 2.5,
        category: "GPU",
        reason_template: "Araç camı yansımalarına MSAA uygulamak neredeyse fark edilmez ama %15+ GPU harcar!",
    },
    SettingSpec {
        key: "PostFX",
        section: None,
        display_name: "Post FX",
        levels: &[("0", "Normal"), ("1", "Yüksek"), ("2", "Çok Yüksek"), ("3", "Ultra")],
        max_gpu_cost_pct: 14.0,
        max_cpu_cost_pct: 2.0,
        max_vram_mb: 150,
        visual_weight: 6.0,
        category: "GPU",
        reason_template: "High/Very High seviyesinde gece ışıkları korunur, Ultra gereksiz yük bindirir.",
    },
    SettingSpec {
        key: "TextureQuality",
        section: None,
        display_name: "Doku Kalitesi",
        levels: &[("0", "Normal"), ("1", "Yüksek"), ("2", "Çok Yüksek")],
        max_gpu_cost_pct: 2.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 1400,
        visual_weight: 28.0,
        category: "VRAM",
        reason_template: "VRAM yettiği sürece Çok Yüksek tutulmalıdır.",
    },
];

const RDR2_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "volumetricQuality",
        section: None,
        display_name: "Volumetrik Kalite (Sis & Işık)",
        levels: &[("kSettingLevel_Low", "Düşük"), ("kSettingLevel_Medium", "Orta"), ("kSettingLevel_High", "Yüksek"), ("kSettingLevel_Ultra", "Ultra")],
        max_gpu_cost_pct: 26.0,
        max_cpu_cost_pct: 2.0,
        max_vram_mb: 350,
        visual_weight: 5.0,
        category: "GPU",
        reason_template: "RDR2'nin en ünlü Hardware-Unboxed ayarı: Ultra→Medium yapmak %20+ FPS verir, sis hâlâ sinematik görünür.",
    },
    SettingSpec {
        key: "waterRefractionQuality",
        section: None,
        display_name: "Su Fiziği & Yansıma",
        levels: &[("kSettingLevel_Low", "Düşük"), ("kSettingLevel_Medium", "Orta"), ("kSettingLevel_High", "Yüksek")],
        max_gpu_cost_pct: 18.0,
        max_cpu_cost_pct: 5.0,
        max_vram_mb: 200,
        visual_weight: 6.0,
        category: "GPU",
        reason_template: "Nehir ve göl kenarlarındaki ağır FPS düşüşlerinin ana sebebidir; Medium idealdir.",
    },
    SettingSpec {
        key: "reflectionQuality",
        section: None,
        display_name: "Yansıma Kalitesi",
        levels: &[("kSettingLevel_Low", "Düşük"), ("kSettingLevel_Medium", "Orta"), ("kSettingLevel_High", "Yüksek"), ("kSettingLevel_Ultra", "Ultra")],
        max_gpu_cost_pct: 22.0,
        max_cpu_cost_pct: 3.0,
        max_vram_mb: 280,
        visual_weight: 5.5,
        category: "GPU",
        reason_template: "Medium seviyesi Ultra ile neredeyse aynı pencere yansımasını yarı maliyetle verir.",
    },
    SettingSpec {
        key: "shadowQuality",
        section: None,
        display_name: "Gölge Kalitesi",
        levels: &[("kSettingLevel_Low", "Düşük"), ("kSettingLevel_Medium", "Orta"), ("kSettingLevel_High", "Yüksek"), ("kSettingLevel_Ultra", "Ultra")],
        max_gpu_cost_pct: 14.0,
        max_cpu_cost_pct: 6.0,
        max_vram_mb: 400,
        visual_weight: 9.0,
        category: "CPU",
        reason_template: "High seviyesi RDR2'de görsel keskinlik için altın standarttır.",
    },
    SettingSpec {
        key: "textureQuality",
        section: None,
        display_name: "Doku Kalitesi (Textures)",
        levels: &[("kSettingLevel_Low", "Düşük"), ("kSettingLevel_Medium", "Orta"), ("kSettingLevel_High", "Yüksek"), ("kSettingLevel_Ultra", "Ultra")],
        max_gpu_cost_pct: 2.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 2600,
        visual_weight: 34.0,
        category: "VRAM",
        reason_template: "RDR2'de Ultra Texture neredeyse sıfır FPS maliyetiyle oyunun tüm keskinliğini belirler; 6 GB+ VRAM varsa daima Ultra bırakılır!",
    },
];

const APEX_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "setting.csm_enabled",
        section: None,
        display_name: "Güneş Gölge Kapsamı (CSM)",
        levels: &[("0", "Kapalı (Max FPS)"), ("1", "Açık")],
        max_gpu_cost_pct: 16.0,
        max_cpu_cost_pct: 6.0,
        max_vram_mb: 200,
        visual_weight: 4.0,
        category: "GPU",
        reason_template: "Apex Legends'ta açık haritalarda en büyük FPS kazancını sağlar.",
    },
    SettingSpec {
        key: "setting.r_volumetric_lighting_enabled",
        section: None,
        display_name: "Volumetrik Işıklandırma",
        levels: &[("0", "Kapalı"), ("1", "Açık")],
        max_gpu_cost_pct: 12.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 120,
        visual_weight: 2.5,
        category: "Clarity",
        reason_template: "Güneş parlamasını ve puslu görüntüyü kaldırıp hedef görünürlüğünü + FPS'i artırır.",
    },
    SettingSpec {
        key: "setting.ssao_enabled",
        section: None,
        display_name: "Ambient Occlusion (SSAO)",
        levels: &[("0", "Kapalı"), ("1", "Açık")],
        max_gpu_cost_pct: 11.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 150,
        visual_weight: 3.5,
        category: "GPU",
        reason_template: "Rekabetçi çatışmalarda gölgeli alanları açar ve GPU yükünü azaltır.",
    },
    SettingSpec {
        key: "setting.mat_vsync_mode",
        section: None,
        display_name: "V-Sync",
        levels: &[("0", "Kapalı (En Düşük Gecikme)"), ("1", "Açık")],
        max_gpu_cost_pct: 0.0,
        max_cpu_cost_pct: 0.0,
        max_vram_mb: 0,
        visual_weight: 1.0,
        category: "Sync",
        reason_template: "Giriş gecikmesini en aza indirmek için kapalı tutulur.",
    },
];

const WITCHER3_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "RTGlobalIllumination",
        section: Some("[Rendering]"),
        display_name: "Ray Traced Global Illumination",
        levels: &[("false", "Kapalı"), ("true", "Açık")],
        max_gpu_cost_pct: 42.0,
        max_cpu_cost_pct: 20.0,
        max_vram_mb: 1900,
        visual_weight: 16.0,
        category: "GPU",
        reason_template: "Witcher 3 Next-Gen'de RTGI hem GPU hem CPU'yu yarı yarıya ezer; yalnızca S-Tier kartlarda açılmalıdır.",
    },
    SettingSpec {
        key: "HairWorksLevel",
        section: Some("[Rendering]"),
        display_name: "NVIDIA HairWorks",
        levels: &[("0", "Kapalı"), ("1", "Yalnızca Geralt"), ("2", "Tümü")],
        max_gpu_cost_pct: 19.0,
        max_cpu_cost_pct: 4.0,
        max_vram_mb: 180,
        visual_weight: 4.5,
        category: "GPU",
        reason_template: "Canavar ve saç tessellation'ı aşırı FPS yer; kapatmak +%18 ücretsiz akıcılık verir.",
    },
    SettingSpec {
        key: "FoliageDistanceScale",
        section: Some("[Foliage]"),
        display_name: "Bitki Görüş Mesafesi",
        levels: &[("0.8", "Orta"), ("1.0", "Yüksek (Tatlı Nokta)"), ("1.8", "Ultra+")],
        max_gpu_cost_pct: 16.0,
        max_cpu_cost_pct: 14.0,
        max_vram_mb: 350,
        visual_weight: 8.0,
        category: "CPU",
        reason_template: "Ultra+ bitki mesafesi ormanlık alanlarda CPU ve GPU'yu boğar; High neredeyse aynı dolgunluğu verir.",
    },
    SettingSpec {
        key: "ShadowQuality",
        section: Some("[Rendering]"),
        display_name: "Gölge Kalitesi",
        levels: &[("1", "Orta"), ("2", "Yüksek"), ("3", "Ultra"), ("4", "Ultra+")],
        max_gpu_cost_pct: 14.0,
        max_cpu_cost_pct: 8.0,
        max_vram_mb: 320,
        visual_weight: 6.5,
        category: "CPU",
        reason_template: "Novigrad şehrinde Yüksek seviyesi %1 Low FPS'i belirgin iyileştirir.",
    },
    SettingSpec {
        key: "GrassDensity",
        section: Some("[Foliage]"),
        display_name: "Çim Yoğunluğu",
        levels: &[("1600", "Orta"), ("2400", "Yüksek"), ("3600", "Ultra")],
        max_gpu_cost_pct: 11.0,
        max_cpu_cost_pct: 5.0,
        max_vram_mb: 140,
        visual_weight: 5.0,
        category: "GPU",
        reason_template: "Yüksek yoğunluk görsel zenginliği korurken açık dünyada %10+ GPU kazandırır.",
    },
];

const ELDEN_RING_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "RayTracingQuality",
        section: None,
        display_name: "Ray Tracing Kalitesi",
        levels: &[("OFF", "Kapalı"), ("LOW", "Düşük"), ("MEDIUM", "Orta"), ("HIGH", "Yüksek")],
        max_gpu_cost_pct: 36.0,
        max_cpu_cost_pct: 14.0,
        max_vram_mb: 1500,
        visual_weight: 10.0,
        category: "GPU",
        reason_template: "Elden Ring 60 FPS kilitli olduğu için RT açmak çoğu sistemde 45 FPS düşüşleri ve ağır stutter yapar.",
    },
    SettingSpec {
        key: "VolumetricQuality",
        section: None,
        display_name: "Volumetrik Kalite (Sis)",
        levels: &[("LOW", "Düşük"), ("MEDIUM", "Orta"), ("HIGH", "Yüksek"), ("MAX", "Maksimum")],
        max_gpu_cost_pct: 18.0,
        max_cpu_cost_pct: 2.0,
        max_vram_mb: 250,
        visual_weight: 4.0,
        category: "GPU",
        reason_template: "Liurnia ve sisli bölgelerde %15+ FPS artışı sağlayan en verimli ayardır.",
    },
    SettingSpec {
        key: "GrassQuality",
        section: None,
        display_name: "Çim Kalitesi",
        levels: &[("MEDIUM", "Orta"), ("HIGH", "Yüksek"), ("MAX", "Maksimum")],
        max_gpu_cost_pct: 14.0,
        max_cpu_cost_pct: 7.0,
        max_vram_mb: 200,
        visual_weight: 6.5,
        category: "CPU",
        reason_template: "Limgrave açık alanında High seviyesi sabit 60 FPS için tatlı noktadır.",
    },
    SettingSpec {
        key: "ShadowQuality",
        section: None,
        display_name: "Gölge Kalitesi",
        levels: &[("LOW", "Düşük"), ("MEDIUM", "Orta"), ("HIGH", "Yüksek"), ("MAX", "Maksimum")],
        max_gpu_cost_pct: 15.0,
        max_cpu_cost_pct: 6.0,
        max_vram_mb: 350,
        visual_weight: 7.5,
        category: "CPU",
        reason_template: "High seviyesi Max ile neredeyse farksızdır ama %10 GPU rahatlığı sağlar.",
    },
    SettingSpec {
        key: "TextureQuality",
        section: None,
        display_name: "Doku Kalitesi",
        levels: &[("LOW", "Düşük"), ("MEDIUM", "Orta"), ("HIGH", "Yüksek"), ("MAX", "Maksimum")],
        max_gpu_cost_pct: 2.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 1600,
        visual_weight: 28.0,
        category: "VRAM",
        reason_template: "6 GB+ VRAM'de daima Yüksek/Maksimum bırakılmalıdır.",
    },
];

const VALORANT_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "sg.MaterialQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Materyal Kalitesi",
        levels: &[("0", "Düşük (Pro)"), ("1", "Orta"), ("2", "Yüksek")],
        max_gpu_cost_pct: 10.0,
        max_cpu_cost_pct: 3.0,
        max_vram_mb: 200,
        visual_weight: 3.0,
        category: "Clarity",
        reason_template: "VCT profesyonelleri duvar detaylarını azaltıp rakibi net görmek için Düşük kullanır.",
    },
    SettingSpec {
        key: "sg.DetailQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Detay Kalitesi",
        levels: &[("0", "Düşük (Pro)"), ("1", "Orta"), ("2", "Yüksek")],
        max_gpu_cost_pct: 9.0,
        max_cpu_cost_pct: 5.0,
        max_vram_mb: 180,
        visual_weight: 3.5,
        category: "Clarity",
        reason_template: "Gereksiz harita efektlerini ve görsel kalabalığı azaltır.",
    },
    SettingSpec {
        key: "sg.Shadows",
        section: Some("[ScalabilityGroups]"),
        display_name: "Gölgeler",
        levels: &[("0", "Kapalı"), ("1", "Açık")],
        max_gpu_cost_pct: 12.0,
        max_cpu_cost_pct: 6.0,
        max_vram_mb: 180,
        visual_weight: 4.0,
        category: "CPU",
        reason_template: "Yüksek Hz monitörlerde maksimum 1% Low FPS için kapatılır.",
    },
    SettingSpec {
        key: "sg.Bloom",
        section: Some("[ScalabilityGroups]"),
        display_name: "Bloom (Parlama)",
        levels: &[("0", "Kapalı (Net Görüş)"), ("1", "Açık")],
        max_gpu_cost_pct: 5.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 80,
        visual_weight: 2.0,
        category: "Clarity",
        reason_template: "Yetenek parlamalarının nişangâhı kapatmasını önler.",
    },
    SettingSpec {
        key: "sg.TextureQuality",
        section: Some("[ScalabilityGroups]"),
        display_name: "Doku Kalitesi",
        levels: &[("0", "Düşük"), ("1", "Orta"), ("2", "Yüksek")],
        max_gpu_cost_pct: 2.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 900,
        visual_weight: 18.0,
        category: "VRAM",
        reason_template: "Skin keskinliği için VRAM yeterliyse Orta/Yüksek tutulabilir.",
    },
];

const LOL_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "ShadowsQuality",
        section: Some("[Performance]"),
        display_name: "Gölge Kalitesi",
        levels: &[("0", "Kapalı (Max FPS)"), ("1", "Düşük"), ("2", "Orta"), ("3", "Yüksek")],
        max_gpu_cost_pct: 16.0,
        max_cpu_cost_pct: 8.0,
        max_vram_mb: 160,
        visual_weight: 3.5,
        category: "CPU",
        reason_template: "Takım savaşlarında (teamfight) %1 Low FPS'i en çok koruyan ayardır.",
    },
    SettingSpec {
        key: "EffectsQuality",
        section: Some("[Performance]"),
        display_name: "Efekt Kalitesi",
        levels: &[("0", "Çok Düşük"), ("1", "Düşük"), ("2", "Orta"), ("3", "Yüksek")],
        max_gpu_cost_pct: 14.0,
        max_cpu_cost_pct: 6.0,
        max_vram_mb: 180,
        visual_weight: 6.0,
        category: "GPU",
        reason_template: "Yetenek animasyonlarını net tutarken 5v5 savaşlarda ani drop'u önler.",
    },
    SettingSpec {
        key: "EnvironmentQuality",
        section: Some("[Performance]"),
        display_name: "Çevre Kalitesi",
        levels: &[("0", "Çok Düşük"), ("1", "Düşük"), ("2", "Orta"), ("3", "Yüksek")],
        max_gpu_cost_pct: 10.0,
        max_cpu_cost_pct: 4.0,
        max_vram_mb: 200,
        visual_weight: 7.0,
        category: "GPU",
        reason_template: "Orta/Yüksek harita netliğini bozmadan yüksek FPS sunar.",
    },
    SettingSpec {
        key: "WaitForVerticalSync",
        section: Some("[General]"),
        display_name: "V-Sync",
        levels: &[("0", "Kapalı (Düşük Gecikme)"), ("1", "Açık")],
        max_gpu_cost_pct: 0.0,
        max_cpu_cost_pct: 0.0,
        max_vram_mb: 0,
        visual_weight: 1.0,
        category: "Sync",
        reason_template: "Fare tıklama gecikmesini minimuma indirmek için kapatılır.",
    },
];

const DOTA2_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "setting.cl_globallight_shadow_mode",
        section: None,
        display_name: "Gölge Kalitesi",
        levels: &[("0", "Kapalı"), ("1", "Orta"), ("2", "Yüksek")],
        max_gpu_cost_pct: 18.0,
        max_cpu_cost_pct: 8.0,
        max_vram_mb: 250,
        visual_weight: 6.0,
        category: "CPU",
        reason_template: "Büyük takım savaşlarında Source 2 CPU yükünü ciddi azaltır.",
    },
    SettingSpec {
        key: "setting.r_ssao",
        section: None,
        display_name: "Ambient Occlusion",
        levels: &[("0", "Kapalı"), ("1", "Açık")],
        max_gpu_cost_pct: 12.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 150,
        visual_weight: 3.5,
        category: "GPU",
        reason_template: "Harita okunabilirliğini etkilemeden %10+ GPU tasarrufu sağlar.",
    },
    SettingSpec {
        key: "setting.r_dota_bloom_compute_shader",
        section: None,
        display_name: "Bloom Compute Shader",
        levels: &[("0", "Kapalı"), ("1", "Açık")],
        max_gpu_cost_pct: 9.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 100,
        visual_weight: 3.0,
        category: "Clarity",
        reason_template: "Parlama karmaşasını azaltır ve istikrarlı FPS sağlar.",
    },
    SettingSpec {
        key: "setting.mat_vsync",
        section: None,
        display_name: "V-Sync",
        levels: &[("0", "Kapalı"), ("1", "Açık")],
        max_gpu_cost_pct: 0.0,
        max_cpu_cost_pct: 0.0,
        max_vram_mb: 0,
        visual_weight: 1.0,
        category: "Sync",
        reason_template: "Düşük giriş gecikmesi için kapalı tutulur.",
    },
];

const RUST_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "graphics.shadowcascades",
        section: None,
        display_name: "Gölge Kademeleri (Cascades)",
        levels: &[("0", "Kapalı"), ("1", "2 Kademe"), ("2", "4 Kademe")],
        max_gpu_cost_pct: 19.0,
        max_cpu_cost_pct: 12.0,
        max_vram_mb: 350,
        visual_weight: 5.5,
        category: "CPU",
        reason_template: "Rust'ta büyük üslerin yanında CPU ve GPU düşüşünün 1 numaralı sebebidir.",
    },
    SettingSpec {
        key: "graphics.grassshadows",
        section: None,
        display_name: "Çim Gölgeleri",
        levels: &[("false", "Kapalı"), ("true", "Açık")],
        max_gpu_cost_pct: 12.0,
        max_cpu_cost_pct: 4.0,
        max_vram_mb: 120,
        visual_weight: 2.5,
        category: "Clarity",
        reason_template: "Çimlerin içindeki oyuncuları fark etmeyi kolaylaştırır ve %12 FPS verir.",
    },
    SettingSpec {
        key: "graphics.drawdistance",
        section: None,
        display_name: "Çizim Mesafesi (Draw Distance)",
        levels: &[("1000", "1000m"), ("1500", "1500m (Dengeli)"), ("2500", "2500m (Maks)")],
        max_gpu_cost_pct: 8.0,
        max_cpu_cost_pct: 18.0,
        max_vram_mb: 450,
        visual_weight: 12.0,
        category: "CPU",
        reason_template: "1500m PvP görüşünü korurken 2500m'deki ağır CPU darboğazını engeller.",
    },
    SettingSpec {
        key: "graphics.parallax",
        section: None,
        display_name: "Parallax Mapping",
        levels: &[("0", "Kapalı"), ("1", "Orta"), ("2", "Yüksek")],
        max_gpu_cost_pct: 11.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 150,
        visual_weight: 4.0,
        category: "GPU",
        reason_template: "Zemin derinlik shader maliyetini sıfırlar.",
    },
];

const ROCKET_LEAGUE_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "DynamicShadows",
        section: Some("[SystemSettings]"),
        display_name: "Dinamik Gölgeler",
        levels: &[("False", "Kapalı (Pro FPS)"), ("True", "Açık")],
        max_gpu_cost_pct: 15.0,
        max_cpu_cost_pct: 6.0,
        max_vram_mb: 180,
        visual_weight: 4.0,
        category: "GPU",
        reason_template: "RLCS profesyonelleri maksimum akıcılık ve net top görünürlüğü için Dinamik Gölgeleri kapatır.",
    },
    SettingSpec {
        key: "LightShafts",
        section: Some("[SystemSettings]"),
        display_name: "Işık Hüzmeleri (Light Shafts)",
        levels: &[("False", "Kapalı (Net Görüş)"), ("True", "Açık")],
        max_gpu_cost_pct: 9.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 80,
        visual_weight: 2.0,
        category: "Clarity",
        reason_template: "Stadyum ışıklarının hava toplarında (aerial) gözü almasını engeller ve ücretsiz FPS kazandırır.",
    },
    SettingSpec {
        key: "Bloom",
        section: Some("[SystemSettings]"),
        display_name: "Bloom (Parlama)",
        levels: &[("False", "Kapalı"), ("True", "Açık")],
        max_gpu_cost_pct: 6.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 60,
        visual_weight: 2.0,
        category: "Clarity",
        reason_template: "Boost ve kale parlamalarının görüntüyü bulandırmasını önler.",
    },
    SettingSpec {
        key: "AmbientOcclusion",
        section: Some("[SystemSettings]"),
        display_name: "Ambient Occlusion",
        levels: &[("False", "Kapalı"), ("True", "Açık")],
        max_gpu_cost_pct: 11.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 120,
        visual_weight: 3.0,
        category: "GPU",
        reason_template: "Rekabetçi arenalarda neredeyse fark edilmeden %10 FPS kazandırır.",
    },
    SettingSpec {
        key: "DepthOfField",
        section: Some("[SystemSettings]"),
        display_name: "Alan Derinliği (Depth of Field)",
        levels: &[("False", "Kapalı (Keskin)"), ("True", "Açık")],
        max_gpu_cost_pct: 6.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 60,
        visual_weight: 1.5,
        category: "Clarity",
        reason_template: "Uzak saha bulanıklığını kaldırır; sahayı baştan sona net görürsün.",
    },
    SettingSpec {
        key: "UseVsync",
        section: Some("[SystemSettings]"),
        display_name: "V-Sync",
        levels: &[("False", "Kapalı (En Düşük Gecikme)"), ("True", "Açık")],
        max_gpu_cost_pct: 0.0,
        max_cpu_cost_pct: 0.0,
        max_vram_mb: 0,
        visual_weight: 1.0,
        category: "Sync",
        reason_template: "Rocket League'de mekanik tepkime süresi (flip/aerial) için V-Sync mutlaka kapalı olmalıdır.",
    },
];

const COD_SPECS: &[SettingSpec] = &[
    SettingSpec {
        key: "VolumetricQuality",
        section: None,
        display_name: "Volumetrik Kalite",
        levels: &[("Low", "Düşük (Pro)"), ("Medium", "Orta"), ("High", "Yüksek")],
        max_gpu_cost_pct: 18.0,
        max_cpu_cost_pct: 2.0,
        max_vram_mb: 280,
        visual_weight: 3.0,
        category: "Clarity",
        reason_template: "Warzone'da sis/duman içi netliği artırıp +%15–18 FPS verir.",
    },
    SettingSpec {
        key: "ShadowQuality",
        section: None,
        display_name: "Gölge Harita Çözünürlüğü",
        levels: &[("Very Low", "Çok Düşük"), ("Normal", "Normal (Önerilen)"), ("High", "Yüksek")],
        max_gpu_cost_pct: 15.0,
        max_cpu_cost_pct: 7.0,
        max_vram_mb: 420,
        visual_weight: 6.0,
        category: "CPU",
        reason_template: "Normal seviyesi görsel temizliği koruyarak yüksek %1 Low verir.",
    },
    SettingSpec {
        key: "ScreenSpaceShadows",
        section: None,
        display_name: "Ekran Alanı Gölgeleri",
        levels: &[("Off", "Kapalı"), ("Low", "Düşük"), ("High", "Yüksek")],
        max_gpu_cost_pct: 10.0,
        max_cpu_cost_pct: 2.0,
        max_vram_mb: 140,
        visual_weight: 3.0,
        category: "GPU",
        reason_template: "Rekabetçi modda kapatmak ücretsiz FPS ve daha parlak köşeler sağlar.",
    },
    SettingSpec {
        key: "ParticleQuality",
        section: None,
        display_name: "Partikül Kalitesi",
        levels: &[("Very Low", "Çok Düşük"), ("Low", "Düşük"), ("High", "Yüksek")],
        max_gpu_cost_pct: 12.0,
        max_cpu_cost_pct: 5.0,
        max_vram_mb: 160,
        visual_weight: 4.0,
        category: "GPU",
        reason_template: "Patlama ve hava saldırısı anlarında FPS çöküşünü engeller.",
    },
    SettingSpec {
        key: "TextureResolution",
        section: None,
        display_name: "Doku Çözünürlüğü",
        levels: &[("Very Low", "Çok Düşük"), ("Low", "Düşük"), ("Normal", "Normal"), ("High", "Yüksek")],
        max_gpu_cost_pct: 2.0,
        max_cpu_cost_pct: 1.0,
        max_vram_mb: 2200,
        visual_weight: 26.0,
        category: "VRAM",
        reason_template: "VRAM bütçesi yetiyorsa Normal/High keskinlik için idealdir.",
    },
];

pub fn generate_optimization_plan(
    hw: &HardwareProfile,
    game: &DetectedGame,
    target_mode: &str,
    telemetry_bottleneck: Option<&BottleneckAnalysis>,
) -> OptimizationPlan {
    let gpu = hw.primary_gpu.as_ref();
    let cached_bench = crate::silicon_bench::load_cached_benchmark();
    // Silicon-Calibrated Tier: blends real measured 5-second benchmark score when available!
    let base_gpu_tier = gpu.map(|g| g.tier_score).unwrap_or(30);
    let gpu_tier = if let Some(ref b) = cached_bench {
        ((base_gpu_tier as f32 * 0.45) + (b.gpu_shader_score as f32 * 0.55)) as u32
    } else {
        base_gpu_tier
    };
    let vram_mb = gpu.map(|g| g.vram_total_mb).unwrap_or(4096);
    let cpu_tier = if let Some(ref b) = cached_bench {
        ((hw.cpu.tier_score as f32 * 0.45) + (b.single_core_score as f32 * 0.55)) as u32
    } else {
        hw.cpu.tier_score
    };
    let is_laptop = hw.os.is_laptop;

    let primary_disp = hw
        .displays
        .iter()
        .find(|d| d.is_primary)
        .or_else(|| hw.displays.first());
    let disp_w = primary_disp.map(|d| d.width).unwrap_or(1920);
    let disp_h = primary_disp.map(|d| d.height).unwrap_or(1080);
    let disp_hz = primary_disp.map(|d| d.current_hz.max(60)).unwrap_or(60);

    let res_pixels = (disp_w as f32) * (disp_h as f32);
    let res_factor = (res_pixels / (1920.0 * 1080.0)).clamp(0.75, 3.6);

    let effective_gpu_headroom = ((gpu_tier as f32) / (82.0 * res_factor.sqrt())).clamp(0.15, 1.0);
    let effective_cpu_headroom = ((cpu_tier as f32) / 85.0).clamp(0.20, 1.0);

    let (bottleneck_label, base_cpu_pressure, base_gpu_pressure, base_vram_pressure) =
        if let Some(tb) = telemetry_bottleneck {
            match tb.primary_bottleneck.as_str() {
                "CPU Single-Thread Bound" => ("CPU Darboğazı (Telemetri Doğrulamalı)", 1.6f32, 0.75f32, 0.9f32),
                "CPU-Bound (PresentMon GPU Busy)" => ("CPU Darboğazı (PresentMon Kanıtlı)", 1.75, 0.70, 0.9),
                "VRAM Spillover" => ("VRAM Taşması (Telemetri Doğrulamalı)", 0.9, 1.0, 2.2),
                "Thermal Throttling" => ("Termal Kısılma (Telemetri Doğrulamalı)", 1.25, 1.4, 1.1),
                "GPU-Bound" => ("GPU Darboğazı (Telemetri Doğrulamalı)", 0.8, 1.5, 1.0),
                _ => ("Dengeli Sistem (Telemetri Doğrulamalı)", 1.0, 1.0, 1.0),
            }
        } else if vram_mb <= 6500 && res_factor >= 1.4 {
            ("VRAM Bütçesi Kritik (Çözünürlüğe Göre)", 0.9, 1.35, 1.85)
        } else if effective_cpu_headroom + 0.12 < effective_gpu_headroom {
            ("Tahmini CPU Darboğazı", 1.45, 0.85, 0.95)
        } else if effective_gpu_headroom + 0.10 < effective_cpu_headroom {
            ("Tahmini GPU Darboğazı", 0.85, 1.35, 1.0)
        } else {
            ("Dengeli CPU / GPU", 1.0, 1.0, 1.0)
        };

    // v10.0 Self-Learning Closed-Loop ML Weights (learned from YOUR real sessions & Silicon Bench!)
    let ml = crate::ml_learner::load_ml_model();
    let cpu_pressure = (base_cpu_pressure * ml.cpu_drawcall_weight).clamp(0.55, 2.4);
    let gpu_pressure = (base_gpu_pressure
        * ml.gpu_shader_weight
        * (1.0 + (ml.thermal_sensitivity - 1.0) * 0.35))
        .clamp(0.55, 2.4);
    let vram_pressure = (base_vram_pressure * ml.vram_sensitivity).clamp(0.65, 2.6);

    let (target_fps, gpu_budget_mult, cpu_budget_mult, mode_label_tr) = match target_mode {
        "competitive" => {
            let cap = if disp_hz >= 120 { disp_hz - 3 } else { disp_hz.max(120) };
            (cap, 0.50f32, 0.55f32, "Rekabetçi (Min. Input Lag)")
        }
        "visual" => (60.min(disp_hz), 1.10, 1.05, "Maksimum Görsellik (60+ FPS)"),
        "silent" => {
            let cap = if disp_hz >= 120 { 90 } else { 60 };
            (cap, 0.72, 0.75, "Sessiz & Serin (Termal Dostu)")
        }
        _ => {
            let cap = if disp_hz >= 144 { 120 } else { disp_hz.max(60) };
            (cap, 0.82, 0.88, "Dengeli Tatlı Nokta (Pareto Sweet Spot)")
        }
    };

    let existing_settings: HashMap<String, String> = game
        .config_file
        .as_ref()
        .map(|c| c.parsed_settings.clone())
        .unwrap_or_default();

    let mut changes: Vec<SettingChange> = Vec::new();
    let mut total_fps_gain: f32 = 0.0;
    let mut total_vram_saved: i32 = 0;
    let mut total_visual_loss: f32 = 0.0;

    // If it's a generic/unknown game WITH a real detected config file that isn't Unreal Engine,
    // run the Universal Smart Config Heuristic Engine directly on the file's real keys!
    let is_custom_non_ue = game.profile_key == "generic"
        && !existing_settings.is_empty()
        && !existing_settings.keys().any(|k| k.starts_with("sg."));

    if is_custom_non_ue {
        build_universal_heuristic_changes(
            &existing_settings,
            target_mode,
            effective_gpu_headroom * gpu_budget_mult / gpu_pressure,
            vram_mb,
            &mut changes,
            &mut total_fps_gain,
            &mut total_vram_saved,
            &mut total_visual_loss,
        );
    }

    if changes.is_empty() {
        let specs: &[SettingSpec] = match game.profile_key.as_str() {
            "cs2" => CS2_SPECS,
            "cyberpunk2077" => CP2077_SPECS,
            "gtav" => GTAV_SPECS,
            "rdr2" => RDR2_SPECS,
            "apex" => APEX_SPECS,
            "witcher3" => WITCHER3_SPECS,
            "elden_ring" => ELDEN_RING_SPECS,
            "valorant" => VALORANT_SPECS,
            "lol" => LOL_SPECS,
            "dota2" => DOTA2_SPECS,
            "rust" => RUST_SPECS,
            "cod" => COD_SPECS,
            "rocketleague" => ROCKET_LEAGUE_SPECS,
            _ => UE_SPECS,
        };

        for spec in specs {
            let max_idx = spec.levels.len() - 1;
            let current_raw = existing_settings
                .get(spec.key)
                .cloned()
                .unwrap_or_else(|| spec.levels[max_idx].0.to_string());

            let current_idx = spec
                .levels
                .iter()
                .position(|(v, _)| v.eq_ignore_ascii_case(&current_raw))
                .unwrap_or(max_idx);

            let target_idx = compute_pareto_level(
                spec,
                max_idx,
                effective_gpu_headroom * gpu_budget_mult / gpu_pressure,
                effective_cpu_headroom * cpu_budget_mult / cpu_pressure,
                vram_mb,
                vram_pressure,
                target_mode,
                game.is_competitive,
            );

            let (rec_raw, rec_label) = spec.levels[target_idx];
            let (_, cur_label) = spec.levels[current_idx];

            let frac_diff = if max_idx > 0 {
                (current_idx as f32 - target_idx as f32) / (max_idx as f32)
            } else {
                0.0
            };

            let gpu_gain = (spec.max_gpu_cost_pct * frac_diff).max(0.0);
            let cpu_gain = (spec.max_cpu_cost_pct * frac_diff).max(0.0);
            let vram_delta = -((spec.max_vram_mb as f32 * frac_diff) as i32);
            let vis_loss = (spec.visual_weight * frac_diff.max(0.0) * 0.55).max(0.0);

            let perf_gain = gpu_gain * gpu_pressure + cpu_gain * cpu_pressure;
            let efficiency = if vis_loss > 0.1 {
                (perf_gain / vis_loss).min(15.0)
            } else if perf_gain > 0.1 {
                15.0
            } else {
                8.0
            };

            if frac_diff > 0.0 {
                total_fps_gain += gpu_gain * 0.65 + cpu_gain * 0.45;
                total_vram_saved += (-vram_delta).max(0);
                total_visual_loss += vis_loss;
            }

            changes.push(SettingChange {
                key: spec.key.to_string(),
                section: spec.section.map(|s| s.to_string()),
                display_name: spec.display_name.to_string(),
                current_value: current_raw,
                recommended_value: rec_raw.to_string(),
                current_label: cur_label.to_string(),
                recommended_label: rec_label.to_string(),
                available_levels: spec
                    .levels
                    .iter()
                    .map(|(v, l)| SettingLevelOption {
                        value: (*v).to_string(),
                        label: (*l).to_string(),
                    })
                    .collect(),
                gpu_gain_pct: (gpu_gain * 10.0).round() / 10.0,
                cpu_gain_pct: (cpu_gain * 10.0).round() / 10.0,
                vram_delta_mb: vram_delta,
                visual_loss_pct: (vis_loss * 10.0).round() / 10.0,
                efficiency_score: (efficiency * 10.0).round() / 10.0,
                reason: spec.reason_template.to_string(),
                category: spec.category.to_string(),
            });
        }

        if matches!(
            game.profile_key.as_str(),
            "unreal_aaa" | "unreal_comp" | "valorant" | "fortnite" | "generic"
        ) {
            let cur_vsync = existing_settings
                .get("bUseVSync")
                .cloned()
                .unwrap_or_else(|| "True".into());
            changes.push(SettingChange {
                key: "bUseVSync".into(),
                section: Some("[/Script/Engine.GameUserSettings]".into()),
                display_name: "Dikey Senkronizasyon (V-Sync)".into(),
                current_value: cur_vsync.clone(),
                recommended_value: "False".into(),
                current_label: if cur_vsync.eq_ignore_ascii_case("true") {
                    "Açık".into()
                } else {
                    "Kapalı".into()
                },
                recommended_label: "Kapalı (Düşük Gecikme)".into(),
                available_levels: vec![
                    SettingLevelOption {
                        value: "False".into(),
                        label: "Kapalı (Düşük Gecikme)".into(),
                    },
                    SettingLevelOption {
                        value: "True".into(),
                        label: "Açık".into(),
                    },
                ],
                gpu_gain_pct: 0.0,
                cpu_gain_pct: 0.0,
                vram_delta_mb: 0,
                visual_loss_pct: 0.0,
                efficiency_score: 12.0,
                reason: "Oyun içi V-Sync giriş gecikmesini artırır; VRR/G-Sync monitörlerde FPS kilidi kullanmak çok daha akıcıdır.".into(),
                category: "Sync".into(),
            });
        }
    }

    changes.sort_by(|a, b| {
        let a_changed = a.current_value != a.recommended_value;
        let b_changed = b.current_value != b.recommended_value;
        b_changed.cmp(&a_changed).then_with(|| {
            b.efficiency_score
                .partial_cmp(&a.efficiency_score)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
    });

    let supports_dlss = gpu.map(|g| g.supports_dlss).unwrap_or(false);
    let upscaler_recommendation = if target_mode == "competitive" && game.is_competitive {
        if supports_dlss {
            "Native + NVIDIA Reflex (Açık + Boost) — Maksimum hedef netliği ve en düşük gecikme".into()
        } else {
            "Native (100% Ölçek) + AMD Anti-Lag / Düşük Gecikme".into()
        }
    } else if supports_dlss {
        if res_factor >= 2.5 {
            "NVIDIA DLSS Performans / Dengeli + Reflex Açık (4K için ideal)".into()
        } else if effective_gpu_headroom < 0.65 {
            "NVIDIA DLSS Dengeli (Balanced) + Reflex Açık".into()
        } else {
            "NVIDIA DLSS Kalite (Quality) — Native'e yakın netlikte +%25–35 ücretsiz FPS".into()
        }
    } else if gpu.map(|g| g.vendor == "Intel").unwrap_or(false) {
        "Intel XeSS Kalite (Quality) — Donanım hızlandırmalı en keskin yükseltme".into()
    } else {
        "AMD FSR 3 Kalite (Quality) + Anti-Lag Açık".into()
    };

    let frame_cap_recommendation = if target_mode == "competitive" {
        if disp_hz >= 120 {
            format!(
                "{} FPS Kilit (Monitör {}Hz - 3: VRR/G-Sync için en düşük input lag)",
                disp_hz - 3,
                disp_hz
            )
        } else {
            format!("{} FPS (Tutarlı frame pacing)", target_fps)
        }
    } else if target_mode == "silent" || is_laptop {
        format!(
            "{} FPS Kilit (GPU sıcaklığını 75°C altında tutar ve fan sesini azaltır)",
            target_fps
        )
    } else {
        format!("{} FPS Kilit (Akıcı %1 Low ve kararlı frametime)", target_fps)
    };

    let capped_gain = total_fps_gain.min(68.0);
    let visual_retention = (100.0 - total_visual_loss).clamp(72.0, 99.5);
    let can_auto_apply = game
        .config_file
        .as_ref()
        .map(|c| c.exists && c.writable)
        .unwrap_or(false);

    let safety_note = if let Some(ref ac) = game.anti_cheat {
        format!(
            "Anti-Cheat Koruması ({}) algılandı: Yalnızca oyun kapalıyken resmi config dosyası güncellenir. Sıfır DLL enjeksiyonu, %100 ban-güvenli.",
            ac
        )
    } else {
        "Sıfır DLL enjeksiyonu: Değişiklik öncesi SHA-256 doğrulamalı tam yedek alınır; tek tıkla geri dönebilirsin.".into()
    };

    let summary_tr = format!(
        "{} için {} profili hesaplandı ({}x{} @ {}Hz). Sisteminde {} tespit edildi. Görsel kalitenin %{:.0}'ini koruyarak tahmini +%{:.0} FPS artışı ve {} MB VRAM tasarrufu hedefleniyor.",
        game.name,
        mode_label_tr,
        disp_w,
        disp_h,
        disp_hz,
        bottleneck_label,
        visual_retention,
        capped_gain,
        total_vram_saved
    );

    OptimizationPlan {
        game_id: game.id.clone(),
        game_name: game.name.clone(),
        target_mode: target_mode.to_string(),
        target_fps,
        estimated_fps_gain_pct: (capped_gain * 10.0).round() / 10.0,
        estimated_vram_saved_mb: total_vram_saved,
        estimated_visual_retention_pct: (visual_retention * 10.0).round() / 10.0,
        predicted_bottleneck: bottleneck_label.to_string(),
        upscaler_recommendation,
        frame_cap_recommendation,
        changes,
        can_auto_apply,
        config_path: game.config_file.as_ref().map(|c| c.path.clone()),
        safety_note,
        summary_tr,
    }
}

/// Universal Heuristic Engine for ANY unknown game config file (`.ini`, `.json`, `.xml`, `.cfg`).
/// Safely inspects real keys on disk and proposes sensible optimizations without breaking unknown values.
fn build_universal_heuristic_changes(
    settings: &HashMap<String, String>,
    target_mode: &str,
    gpu_headroom: f32,
    vram_mb: u64,
    changes: &mut Vec<SettingChange>,
    total_fps_gain: &mut f32,
    total_vram_saved: &mut i32,
    total_visual_loss: &mut f32,
) {
    for (key, val) in settings {
        let kl = key.to_lowercase();
        let vl = val.to_lowercase();

        // Only operate on recognizable boolean / 0-3 numeric / Low-Medium-High-Ultra values
        let is_bool = vl == "true" || vl == "false";
        let is_word_tier = matches!(vl.as_str(), "low" | "medium" | "high" | "ultra" | "epic" | "very high");
        let is_num_tier = matches!(vl.as_str(), "0" | "1" | "2" | "3" | "4");
        if !is_bool && !is_word_tier && !is_num_tier {
            continue;
        }

        let matched_rule: Option<(&str, &str, f32, f32, i32, f32, &str)> = if kl.contains("vsync") || kl.contains("v_sync") {
            Some(("Dikey Senkronizasyon (V-Sync)", "Sync", 0.0, 0.0, 0, 0.0, "Giriş gecikmesini azaltmak için kapatılır."))
        } else if kl.contains("motionblur") || kl.contains("motion_blur") || kl.contains("chromatic") || kl.contains("filmgrain") {
            Some(("Hareket Bulanıklığı / Post-FX", "Clarity", 3.0, 0.0, 40, 0.5, "Görüntüyü netleştirir ve GPU yükünü hafifletir."))
        } else if kl.contains("volumetric") || kl.contains("fog") || kl.contains("cloud") {
            Some(("Volumetrik Sis / Bulut", "GPU", 16.0, 1.0, 220, 3.0, "En yüksek FPS/görsel verimine sahip ayarlardan biridir."))
        } else if kl.contains("raytrac") || kl.contains("rtx") {
            Some(("Ray Tracing (Işın İzleme)", "GPU", 32.0, 12.0, 1400, 14.0, "Ağır GPU, CPU ve VRAM tüketir."))
        } else if kl.contains("shadow") {
            Some(("Gölge Kalitesi", "CPU", 14.0, 7.0, 350, 7.0, "Hem GPU hem CPU yükünü dengeler."))
        } else if kl.contains("reflection") || kl.contains("ssr") {
            Some(("Yansımalar", "GPU", 13.0, 2.0, 260, 5.5, "Orta/Yüksek seviyesinde akıcılığı belirgin artırır."))
        } else if kl.contains("occlusion") || kl.contains("ssao") || kl.contains("hbao") {
            Some(("Ortam Kapatma (AO)", "GPU", 10.0, 1.0, 150, 4.5, "Düşük/Orta seviyesinde görsel derinliği korur."))
        } else if kl.contains("foliage") || kl.contains("grass") || kl.contains("crowd") || kl.contains("distance") {
            Some(("Çevre / Bitki / Mesafe", "CPU", 9.0, 11.0, 200, 6.0, "Açık alanlarda CPU ve %1 Low FPS'i rahatlatır."))
        } else if kl.contains("texture") {
            Some(("Doku Kalitesi (Textures)", "VRAM", 1.5, 0.5, 1600, 25.0, "VRAM yeterli ise yüksek bırakılır."))
        } else {
            None
        };

        let Some((disp, cat, gpu_g, cpu_g, vram_m, vis_w, reason)) = matched_rule else {
            continue;
        };

        let (rec_val, levels) = if is_bool {
            let want_off = cat == "Sync"
                || cat == "Clarity"
                || (kl.contains("raytrac") && (target_mode != "visual" || vram_mb < 11500))
                || (target_mode == "competitive" && cat == "GPU");
            let rec = if want_off {
                if val.chars().next().map(|c| c.is_uppercase()).unwrap_or(false) { "False" } else { "false" }
            } else {
                val.as_str()
            };
            (
                rec.to_string(),
                vec![
                    SettingLevelOption { value: "false".into(), label: "Kapalı".into() },
                    SettingLevelOption { value: "true".into(), label: "Açık".into() },
                ],
            )
        } else if is_word_tier {
            let target = if cat == "VRAM" && vram_mb >= 7500 {
                "High"
            } else if target_mode == "competitive" {
                "Low"
            } else if gpu_headroom < 0.65 || cat == "GPU" {
                "Medium"
            } else {
                "High"
            };
            (
                target.to_string(),
                vec![
                    SettingLevelOption { value: "Low".into(), label: "Düşük".into() },
                    SettingLevelOption { value: "Medium".into(), label: "Orta".into() },
                    SettingLevelOption { value: "High".into(), label: "Yüksek".into() },
                    SettingLevelOption { value: "Ultra".into(), label: "Ultra".into() },
                ],
            )
        } else {
            let target = if cat == "Sync" || cat == "Clarity" {
                "0"
            } else if cat == "VRAM" && vram_mb >= 7500 {
                "2"
            } else if target_mode == "competitive" {
                "0"
            } else if gpu_headroom < 0.65 {
                "1"
            } else {
                "2"
            };
            (
                target.to_string(),
                vec![
                    SettingLevelOption { value: "0".into(), label: "0 (Düşük/Kapalı)".into() },
                    SettingLevelOption { value: "1".into(), label: "1 (Orta)".into() },
                    SettingLevelOption { value: "2".into(), label: "2 (Yüksek)".into() },
                    SettingLevelOption { value: "3".into(), label: "3 (Ultra)".into() },
                ],
            )
        };

        let changed = !rec_val.eq_ignore_ascii_case(val);
        if changed {
            *total_fps_gain += gpu_g * 0.55 + cpu_g * 0.4;
            *total_vram_saved += vram_m / 2;
            *total_visual_loss += vis_w * 0.35;
        }

        changes.push(SettingChange {
            key: key.clone(),
            section: None,
            display_name: format!("{} ({})", disp, key),
            current_value: val.clone(),
            recommended_value: rec_val.clone(),
            current_label: val.clone(),
            recommended_label: rec_val,
            available_levels: levels,
            gpu_gain_pct: if changed { gpu_g } else { 0.0 },
            cpu_gain_pct: if changed { cpu_g } else { 0.0 },
            vram_delta_mb: if changed { -(vram_m / 2) } else { 0 },
            visual_loss_pct: if changed { (vis_w * 0.35 * 10.0).round() / 10.0 } else { 0.0 },
            efficiency_score: if changed { ((gpu_g + cpu_g) / (vis_w * 0.35 + 1.0)).min(15.0) } else { 5.0 },
            reason: reason.into(),
            category: cat.into(),
        });
    }
}

fn compute_pareto_level(
    spec: &SettingSpec,
    max_idx: usize,
    gpu_headroom: f32,
    cpu_headroom: f32,
    vram_mb: u64,
    vram_pressure: f32,
    target_mode: &str,
    is_competitive: bool,
) -> usize {
    if spec.key == "setting.mat_vsync" || spec.key == "setting.mat_vsync_mode" {
        return 0;
    }
    if spec.key == "setting.r_low_latency" {
        return max_idx;
    }
    if spec.key == "setting.csm_max_shadow_dist_ratio" {
        return max_idx;
    }

    if spec.category == "VRAM" {
        let effective_vram = (vram_mb as f32) / vram_pressure;
        return if effective_vram >= 11000.0 {
            max_idx
        } else if effective_vram >= 7500.0 {
            max_idx.saturating_sub(if target_mode == "competitive" { 1 } else { 0 })
        } else if effective_vram >= 5500.0 {
            (max_idx * 2) / 3
        } else {
            (max_idx / 3).min(max_idx)
        };
    }

    if spec.key == "RayTracing" {
        if target_mode == "visual" && gpu_headroom >= 0.88 && vram_mb >= 11500 {
            return max_idx;
        }
        return 0;
    }

    if target_mode == "competitive"
        && (spec.category == "Clarity"
            || spec.key.contains("particle")
            || spec.key.contains("ao"))
    {
        return 0;
    }

    let perf_cost = (spec.max_gpu_cost_pct / gpu_headroom.max(0.2))
        + (spec.max_cpu_cost_pct / cpu_headroom.max(0.2));
    let value_ratio = (spec.visual_weight * 2.4) / (perf_cost + 5.0);

    let mut normalized =
        (value_ratio * 0.55 + gpu_headroom.min(cpu_headroom) * 0.55).clamp(0.0, 1.0);

    if target_mode == "competitive" || (is_competitive && target_mode == "balanced") {
        if spec.key.contains("ViewDistance") {
            normalized = (normalized + 0.30).min(1.0);
        } else {
            normalized *= 0.65;
        }
    } else if target_mode == "visual" {
        normalized = (normalized + 0.22).min(1.0);
    } else if target_mode == "silent" {
        normalized *= 0.78;
    }

    ((normalized * (max_idx as f32)).round() as usize).clamp(0, max_idx)
}

/// Recalculates exact FPS Gain, Visual Retention, and VRAM Saved when a user manually overrides settings in the UI.
pub fn recalculate_plan_from_edits(mut plan: OptimizationPlan, edited_changes: Vec<SettingChange>) -> OptimizationPlan {
    let mut total_fps_gain: f32 = 0.0;
    let mut total_vram_saved: i32 = 0;
    let mut total_visual_loss: f32 = 0.0;

    let all_specs: &[&[SettingSpec]] = &[
        UE_SPECS,
        CS2_SPECS,
        CP2077_SPECS,
        GTAV_SPECS,
        RDR2_SPECS,
        APEX_SPECS,
        WITCHER3_SPECS,
        ELDEN_RING_SPECS,
        VALORANT_SPECS,
        LOL_SPECS,
        DOTA2_SPECS,
        RUST_SPECS,
        COD_SPECS,
        ROCKET_LEAGUE_SPECS,
    ];
    let mut updated_changes = Vec::with_capacity(edited_changes.len());

    for mut ch in edited_changes {
        let found_spec = all_specs
            .iter()
            .flat_map(|s| s.iter())
            .find(|sp| sp.key.eq_ignore_ascii_case(&ch.key));

        if let Some(spec) = found_spec {
            let max_idx = spec.levels.len().saturating_sub(1);
            let cur_idx = spec
                .levels
                .iter()
                .position(|(v, _)| v.eq_ignore_ascii_case(&ch.current_value))
                .unwrap_or(max_idx);
            let rec_idx = spec
                .levels
                .iter()
                .position(|(v, _)| v.eq_ignore_ascii_case(&ch.recommended_value))
                .unwrap_or(cur_idx);

            let frac_diff = if max_idx > 0 {
                (cur_idx as f32 - rec_idx as f32) / (max_idx as f32)
            } else {
                0.0
            };

            let gpu_gain = (spec.max_gpu_cost_pct * frac_diff).max(0.0);
            let cpu_gain = (spec.max_cpu_cost_pct * frac_diff).max(0.0);
            let vram_delta = -((spec.max_vram_mb as f32 * frac_diff) as i32);
            let vis_loss = (spec.visual_weight * frac_diff.max(0.0) * 0.55).max(0.0);

            ch.gpu_gain_pct = (gpu_gain * 10.0).round() / 10.0;
            ch.cpu_gain_pct = (cpu_gain * 10.0).round() / 10.0;
            ch.vram_delta_mb = vram_delta;
            ch.visual_loss_pct = (vis_loss * 10.0).round() / 10.0;

            if frac_diff > 0.0 {
                total_fps_gain += gpu_gain * 0.65 + cpu_gain * 0.45;
                total_vram_saved += (-vram_delta).max(0);
                total_visual_loss += vis_loss;
            }
        } else if !ch.current_value.eq_ignore_ascii_case(&ch.recommended_value) {
            total_fps_gain += ch.gpu_gain_pct * 0.6 + ch.cpu_gain_pct * 0.4;
            total_vram_saved += (-ch.vram_delta_mb).max(0);
            total_visual_loss += ch.visual_loss_pct;
        }

        updated_changes.push(ch);
    }

    plan.changes = updated_changes;
    plan.estimated_fps_gain_pct = (total_fps_gain.min(68.0) * 10.0).round() / 10.0;
    plan.estimated_vram_saved_mb = total_vram_saved;
    plan.estimated_visual_retention_pct = ((100.0 - total_visual_loss).clamp(70.0, 99.8) * 10.0).round() / 10.0;
    plan
}
