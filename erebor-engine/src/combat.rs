use crate::Entity;
use rand::Rng;

#[derive(Debug, Clone)]
pub struct CombatResult {
    pub attacker_name: String,
    pub defender_name: String,
    pub damage: i32,
    pub defender_killed: bool,
}

pub fn resolve_combat(attacker: &mut Entity, defender: &mut Entity) -> Option<CombatResult> {
    if let (Some(atk_stats), Some(def_stats)) = (&attacker.stats, &mut defender.stats) {
        let mut rng = rand::thread_rng();
        
        // Einfache Kampfmechanik: Angriff - Verteidigung + Zufallskomponente
        let base_damage = atk_stats.attack - def_stats.defense;
        let variance = rng.gen_range(-2..=2);
        let damage = (base_damage + variance).max(1);

        def_stats.hp -= damage;
        let defender_killed = def_stats.hp <= 0;

        Some(CombatResult {
            attacker_name: attacker.name.clone(),
            defender_name: defender.name.clone(),
            damage,
            defender_killed,
        })
    } else {
        None
    }
}
