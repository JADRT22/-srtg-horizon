//! SRTG port to Horizon: generates Sprez's Realistic Terrain Generator terrain.
use mod_api::{
    self, Hooks, BlockKey, ChunkAccess, ChunkGenerator, DimensionSettings,
    Registrar, RegistrationContext,
};
use mc_export::blocks::state_count;
use terrain_native::{Gen, WorldDef, builtin_world_json, state_string};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

static GEN_CACHE: OnceLock<Mutex<HashMap<i64, Arc<Gen>>>> = OnceLock::new();

fn gen_cache() -> &'static Mutex<HashMap<i64, Arc<Gen>>> {
    GEN_CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn get_gen(seed: i64, min_y: i32, height: i32) -> Arc<Gen> {
    let mut cache = gen_cache().lock().unwrap();
    if let Some(g) = cache.get(&seed) {
        return g.clone();
    }
    let def_json = builtin_world_json();
    let def = WorldDef::read(&def_json).expect("builtin world def");
    let g = Arc::new(Gen::new(def, seed, min_y, height));
    cache.insert(seed, g.clone());
    g
}

fn parse_state(s: &str) -> (&str, Vec<(String, String)>) {
    if let Some(bracket) = s.find('[') {
        let name = &s[..bracket];
        let props_str = &s[bracket + 1..s.len().saturating_sub(1)];
        let mut props = Vec::new();
        for part in props_str.split(',') {
            if let Some(eq) = part.find('=') {
                props.push((part[..eq].to_string(), part[eq + 1..].to_string()));
            }
        }
        (name, props)
    } else {
        (s, Vec::new())
    }
}

/// Map SRTG's custom blocks to the closest vanilla block, so terrain
/// keeps its shape even without the custom content mod.
fn fallback_block(name: &str) -> Option<&'static str> {
    if name.ends_with("_layer") {
        let base = name.trim_start_matches("terraintool:").trim_end_matches("_layer");
        return match base {
            "grass" => Some("minecraft:grass_block"),
            "dirt" => Some("minecraft:dirt"),
            "coarse_dirt" => Some("minecraft:coarse_dirt"),
            "podzol" => Some("minecraft:podzol"),
            "mud" => Some("minecraft:mud"),
            "moss" => Some("minecraft:moss_block"),
            "sand" => Some("minecraft:sand"),
            "red_sand" => Some("minecraft:red_sand"),
            "gravel" => Some("minecraft:gravel"),
            "stone" => Some("minecraft:stone"),
            "andesite" => Some("minecraft:andesite"),
            "smooth_basalt" => Some("minecraft:smooth_basalt"),
            "tuff" => Some("minecraft:tuff"),
            _ => Some("minecraft:dirt"),
        };
    }
    None
}

struct SrtgGenerator {
    min_y: i32,
    height: i32,
    block_keys: Vec<BlockKey>,
    state_props: Vec<Vec<(String, String)>>,
    is_vanilla: Vec<bool>,
}

impl ChunkGenerator for SrtgGenerator {
    fn build_terrain(&self, chunk: &mut dyn ChunkAccess) {
        let seed = chunk.seed();
        let pos = chunk.pos();
        let g = get_gen(seed, self.min_y, self.height);
        let cx = pos.x;
        let cz = pos.z;

        let mut states = vec![0u32; (self.height as usize) * 256];
        let mut biomes16 = [0u8; 16];
        let _top = g.chunk(cx, cz, &mut states, &mut biomes16);

        let min_y = chunk.min_y();
        for ly in 0..self.height {
            for dz in 0..16u32 {
                for dx in 0..16u32 {
                    let idx = (ly as usize) * 256 + (dz as usize) * 16 + (dx as usize);
                    let si = states[idx];
                    if si == 0 {
                        continue;
                    }
                    let si = si as usize;
                    if si >= self.block_keys.len() {
                        continue;
                    }
                    if !self.is_vanilla[si] {
                        continue;
                    }
                    let bk = self.block_keys[si];
                    let props = &self.state_props[si];
                    let bs = if props.is_empty() {
                        chunk.state(bk)
                    } else {
                        let prop_refs: Vec<(&str, &str)> =
                            props.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
                        chunk.state_with(bk, &prop_refs)
                    };
                    let x = cx * 16 + dx as i32;
                    let y = min_y + ly as i32;
                    let z = cz * 16 + dz as i32;
                    chunk.set_block([x, y, z], bs);
                }
            }
        }
    }

}

#[derive(Default)]
struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let n = state_count();
        let mut block_keys = Vec::with_capacity(n);
        let mut state_props = Vec::with_capacity(n);
        let mut is_vanilla = Vec::with_capacity(n);
        for i in 0..n {
            let s = state_string(i);
            let (name, props) = parse_state(&s);
            let vanilla = name.starts_with("minecraft:");
            let resolved = if vanilla {
                name
            } else if let Some(fb) = fallback_block(name) {
                fb
            } else {
                // Skip unknown blocks (plants, trees, etc.) for now.
                ""
            };
            let bk = if resolved.is_empty() {
                // Use air's key; will be skipped in build_terrain.
                if !block_keys.is_empty() {
                    block_keys[0]
                } else {
                    registrar.block_key("minecraft:air")
                }
            } else if resolved == name {
                registrar.block_key(name)
            } else {
                registrar.block_key(resolved)
            };
            // Mark as vanilla if we resolved to a vanilla block.
            let is_van = vanilla || fallback_block(name).is_some();
            // Clear properties for fallback blocks (they don't apply to vanilla).
            let props = if is_van && !vanilla { Vec::new() } else { props };
            block_keys.push(bk);
            state_props.push(props);
            is_vanilla.push(is_van);
        }
        let generator = SrtgGenerator {
            min_y: -64,
            height: 384,
            block_keys,
            state_props,
            is_vanilla,
        };
        registrar.register_chunk_generator("srtg", generator);
        registrar.register_dimension(
            "srtg",
            DimensionSettings {
                generator: "srtg_horizon:srtg".into(),
                min_y: -64,
                height: 384,
                sea_level: Some(63),
                ..Default::default()
            },
        );
    }
}
