use std::collections::HashMap;
use std::collections::HashSet;
use std::fmt;

mod stats;
use stats::*;

// Enable or disable debug logging
const DEBUG_LOGGING: bool = false;

// Helper function for debug logging
fn debug_log(message: &str) {
    if DEBUG_LOGGING {
        println!("DEBUG: {message}");
    }
}

// Types of modifiers
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ModifierType {
    Flat,       // Adds/subtracts a value
    Percentage, // Multiplies value (expressed as percentage)
}

// A single stat modifier
#[derive(Debug, Clone)]
struct Modifier {
    mod_type: ModifierType,
    value: StatBaseValue,
}

// Different ways to interpret the same base value
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum StatType {
    Integer, // Regular integer (e.g., Strength: 10)
    Float,   // Fixed-point with 2 decimal places (e.g., AttackSpeed: 1.25)
    Percent, // Percentage value (e.g., CriticalChance: 5%)
}

// Trait for interpreting stat values
trait StatInterpreter {
    // Convert base value to display value
    fn interpret(value: StatBaseValue) -> String;

    // Get precision for calculations
    fn precision() -> StatBaseValue;

    // Apply a flat modifier
    fn apply_flat(base: StatBaseValue, modifier: StatBaseValue) -> StatBaseValue;

    // Apply a percentage modifier
    fn apply_percentage(base: StatBaseValue, percentage: StatBaseValue) -> StatBaseValue;
}

// Integer interpreter (e.g., Strength: 10)
struct IntegerInterpreter;
impl StatInterpreter for IntegerInterpreter {
    fn interpret(value: StatBaseValue) -> String {
        value.to_string()
    }

    fn precision() -> StatBaseValue {
        100 // For 1.00 = 100%
    }

    fn apply_flat(base: StatBaseValue, modifier: StatBaseValue) -> StatBaseValue {
        base + modifier
    }

    fn apply_percentage(base: StatBaseValue, percentage: StatBaseValue) -> StatBaseValue {
        let precision = Self::precision();
        base * (precision + percentage) / precision
    }
}

// Float interpreter with 2 decimal places (e.g., Attack Speed: 1.25)
struct FloatInterpreter;
impl StatInterpreter for FloatInterpreter {
    fn interpret(value: StatBaseValue) -> String {
        format!("{:.2}", value as f32 / 100.0)
    }

    fn precision() -> StatBaseValue {
        100 // For 1.00 = 100%
    }

    fn apply_flat(base: StatBaseValue, modifier: StatBaseValue) -> StatBaseValue {
        base + modifier
    }

    fn apply_percentage(base: StatBaseValue, percentage: StatBaseValue) -> StatBaseValue {
        let precision = Self::precision();
        base * (precision + percentage) / precision
    }
}

// Percentage interpreter (e.g., Critical Chance: 5%)
struct PercentInterpreter;
impl StatInterpreter for PercentInterpreter {
    fn interpret(value: StatBaseValue) -> String {
        format!("{value}%")
    }

    fn precision() -> StatBaseValue {
        100 // For 1.00 = 100%
    }

    fn apply_flat(base: StatBaseValue, modifier: StatBaseValue) -> StatBaseValue {
        base + modifier
    }

    fn apply_percentage(base: StatBaseValue, percentage: StatBaseValue) -> StatBaseValue {
        let precision = Self::precision();
        base * (precision + percentage) / precision
    }
}

// Stat definition with metadata
#[derive(Debug, Clone)]
#[allow(dead_code)]
struct StatDefinition {
    id: StatId,
    name: String,
    stat_type: StatType,
}

// Stat instance with current value and modifiers
#[derive(Debug)]
struct Stat {
    id: StatId,
    definition: StatDefinition,
    base_value: StatBaseValue,
    modifiers: Vec<Modifier>,
    is_dirty: bool,
    cached_value: StatBaseValue,
}

impl Stat {
    fn new(definition: StatDefinition, base_value: StatBaseValue) -> Self {
        Stat {
            id: definition.id,
            definition,
            base_value,
            modifiers: Vec::new(),
            is_dirty: true,
            cached_value: base_value,
        }
    }

    fn add_modifier(&mut self, modifier: Modifier) {
        debug_log(&format!(
            "Adding modifier to {:?}: {:?} {:?}",
            self.id, modifier.mod_type, modifier.value
        ));
        self.modifiers.push(modifier);
        self.is_dirty = true;
    }

    fn get_raw_value(&mut self) -> StatBaseValue {
        if self.is_dirty {
            self.cached_value = self.calculate_value();
            self.is_dirty = false;
        }
        self.cached_value
    }

    fn get_formatted_value(&mut self) -> String {
        let raw_value = self.get_raw_value();
        match self.definition.stat_type {
            StatType::Integer => IntegerInterpreter::interpret(raw_value),
            StatType::Float => FloatInterpreter::interpret(raw_value),
            StatType::Percent => PercentInterpreter::interpret(raw_value),
        }
    }

    fn calculate_value(&self) -> StatBaseValue {
        let mut flat_sum = 0;
        let mut percentage_multiplier = match self.definition.stat_type {
            StatType::Integer => IntegerInterpreter::precision(),
            StatType::Float => FloatInterpreter::precision(),
            StatType::Percent => PercentInterpreter::precision(),
        };

        debug_log(&format!(
            "Calculating value for {:?} with {} modifiers",
            self.id,
            self.modifiers.len()
        ));

        // Apply all modifiers
        for modifier in &self.modifiers {
            match modifier.mod_type {
                ModifierType::Flat => {
                    flat_sum += modifier.value;
                    debug_log(&format!(
                        "  Applied flat modifier: {:?}, flat_sum now: {:?}",
                        modifier.value, flat_sum
                    ));
                }
                ModifierType::Percentage => {
                    let old_multiplier = percentage_multiplier;

                    // Apply percentage based on stat type
                    percentage_multiplier = match self.definition.stat_type {
                        StatType::Integer => IntegerInterpreter::apply_percentage(
                            percentage_multiplier,
                            modifier.value,
                        ),
                        StatType::Float => FloatInterpreter::apply_percentage(
                            percentage_multiplier,
                            modifier.value,
                        ),
                        StatType::Percent => PercentInterpreter::apply_percentage(
                            percentage_multiplier,
                            modifier.value,
                        ),
                    };

                    debug_log(&format!(
                        "  Applied percentage modifier: {:?}%, multiplier changed from {:?} to {:?}",
                        modifier.value, old_multiplier, percentage_multiplier
                    ));
                }
            }
        }

        // Apply flat modifiers first
        let with_flat = match self.definition.stat_type {
            StatType::Integer => IntegerInterpreter::apply_flat(self.base_value, flat_sum),
            StatType::Float => FloatInterpreter::apply_flat(self.base_value, flat_sum),
            StatType::Percent => PercentInterpreter::apply_flat(self.base_value, flat_sum),
        };

        debug_log(&format!(
            "After flat modifiers: {:?} + {:?} = {:?}",
            self.base_value, flat_sum, with_flat
        ));

        // Then apply percentage modifiers
        let precision = match self.definition.stat_type {
            StatType::Integer => IntegerInterpreter::precision(),
            StatType::Float => FloatInterpreter::precision(),
            StatType::Percent => PercentInterpreter::precision(),
        };

        let final_value = with_flat * percentage_multiplier / precision;

        debug_log(&format!(
            "After percentage modifiers: {with_flat:?} * ({percentage_multiplier:?}/{precision:?}) = {final_value:?}"
        ));

        final_value
    }
}

// Dependency graph for derived stats
#[derive(Debug)]
struct DependencyGraph {
    dependencies: HashMap<StatId, Vec<StatId>>,
    dependents: HashMap<StatId, Vec<StatId>>,
    calculation_order: Vec<StatId>,
}

impl DependencyGraph {
    fn new() -> Self {
        DependencyGraph {
            dependencies: HashMap::new(),
            dependents: HashMap::new(),
            calculation_order: Vec::new(),
        }
    }

    fn add_dependency(&mut self, stat: StatId, depends_on: StatId) {
        debug_log(&format!(
            "Adding dependency: {stat:?} depends on {depends_on:?}"
        ));

        // Add to dependencies
        self.dependencies
            .entry(stat)
            .or_default()
            .push(depends_on);

        // Add to dependents
        self.dependents
            .entry(depends_on)
            .or_default()
            .push(stat);

        // Update calculation order
        self.update_calculation_order();
    }

    fn get_dependencies(&self, stat_id: StatId) -> &[StatId] {
        if let Some(deps) = self.dependencies.get(&stat_id) {
            deps
        } else {
            &[]
        }
    }

    fn get_dependents(&self, stat_id: StatId) -> &[StatId] {
        if let Some(deps) = self.dependents.get(&stat_id) {
            deps
        } else {
            &[]
        }
    }

    fn update_calculation_order(&mut self) {
        debug_log("Updating calculation order");

        // Get all unique stat IDs
        let mut all_stats = HashSet::new();
        for stat in self.dependencies.keys() {
            all_stats.insert(*stat);
        }
        for stat in self.dependents.keys() {
            all_stats.insert(*stat);
        }

        debug_log(&format!("All stats for topological sort: {all_stats:?}"));

        // Perform topological sort
        let mut visited = HashSet::new();
        let mut temp_visited = HashSet::new();
        let mut order = Vec::new();

        for &stat_id in &all_stats.iter().cloned().collect::<Vec<_>>() {
            if !visited.contains(&stat_id) {
                self.visit(stat_id, &mut visited, &mut temp_visited, &mut order);
            }
        }

        order.reverse();
        debug_log(&format!("New calculation order: {order:?}"));
        self.calculation_order = order;
    }

    fn visit(
        &self,
        stat_id: StatId,
        visited: &mut HashSet<StatId>,
        temp_visited: &mut HashSet<StatId>,
        order: &mut Vec<StatId>,
    ) {
        if temp_visited.contains(&stat_id) {
            panic!("Cycle detected in stat dependencies!");
        }

        if !visited.contains(&stat_id) {
            debug_log(&format!("Visiting {stat_id:?} for topological sort"));
            temp_visited.insert(stat_id);

            if let Some(deps) = self.dependencies.get(&stat_id) {
                for &dep_id in deps {
                    self.visit(dep_id, visited, temp_visited, order);
                }
            }

            visited.insert(stat_id);
            temp_visited.remove(&stat_id);
            order.push(stat_id);
            debug_log(&format!("Added {stat_id:?} to calculation order"));
        }
    }
}

// Formula storage for derived stats
struct FormulaStorage {
    formulas: Vec<Box<dyn Fn(&mut StatsSystem) -> StatBaseValue>>,
    stat_to_formula: HashMap<StatId, usize>,
}

impl FormulaStorage {
    fn new() -> Self {
        FormulaStorage {
            formulas: Vec::new(),
            stat_to_formula: HashMap::new(),
        }
    }

    fn add_formula<F>(&mut self, stat_id: StatId, formula: F)
    where
        F: Fn(&mut StatsSystem) -> StatBaseValue + 'static,
    {
        let index = self.formulas.len();
        debug_log(&format!(
            "Adding formula for {stat_id:?} at index {index}"
        ));
        self.formulas.push(Box::new(formula));
        self.stat_to_formula.insert(stat_id, index);
    }

    fn has_formula(&self, stat_id: StatId) -> bool {
        self.stat_to_formula.contains_key(&stat_id)
    }

    fn get_formula_index(&self, stat_id: StatId) -> Option<usize> {
        self.stat_to_formula.get(&stat_id).copied()
    }
}

impl fmt::Debug for FormulaStorage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("FormulaStorage")
            .field("formulas", &format!("<{} closures>", self.formulas.len()))
            .field("stat_to_formula", &self.stat_to_formula)
            .finish()
    }
}

// Main stats system
#[derive(Debug)]
struct StatsSystem {
    stats: HashMap<StatId, Stat>,
    dependencies: DependencyGraph,
    formulas: FormulaStorage,
    in_update_mode: bool,
}

impl StatsSystem {
    fn new() -> Self {
        debug_log("Creating new StatsSystem");
        StatsSystem {
            stats: HashMap::new(),
            dependencies: DependencyGraph::new(),
            formulas: FormulaStorage::new(),
            in_update_mode: false,
        }
    }

    fn define_stat(
        &mut self,
        stat_id: StatId,
        name: &str,
        stat_type: StatType,
        base_value: StatBaseValue,
    ) {
        debug_log(&format!(
            "Defining stat {stat_id:?} ({name}) of type {stat_type:?} with base value {base_value:?}"
        ));

        let definition = StatDefinition {
            id: stat_id,
            name: name.to_string(),
            stat_type,
        };

        self.stats
            .insert(stat_id, Stat::new(definition, base_value));
    }

    fn define_formula_stat<F>(
        &mut self,
        stat_id: StatId,
        name: &str,
        stat_type: StatType,
        formula: F,
        dependencies: &[StatId],
    ) where
        F: Fn(&mut StatsSystem) -> StatBaseValue + 'static,
    {
        debug_log(&format!(
            "Defining formula stat {stat_id:?} ({name}) of type {stat_type:?} with dependencies {dependencies:?}"
        ));

        // Create the stat with zero base value
        let definition = StatDefinition {
            id: stat_id,
            name: name.to_string(),
            stat_type,
        };

        self.stats.insert(stat_id, Stat::new(definition, 0));

        // Add the formula
        self.formulas.add_formula(stat_id, formula);

        // Add dependencies
        for &dep_id in dependencies {
            self.dependencies.add_dependency(stat_id, dep_id);
        }
    }

    fn begin_update(&mut self) {
        debug_log("Begin batch update mode");
        self.in_update_mode = true;
    }

    fn end_update(&mut self) {
        debug_log("End batch update mode, recalculating stats");
        self.in_update_mode = false;
        self.recalculate_all_dirty();
    }

    fn add_modifier(&mut self, stat_id: StatId, modifier: Modifier) {
        if let Some(stat) = self.stats.get_mut(&stat_id) {
            stat.add_modifier(modifier);

            // Mark dependents as dirty
            self.mark_dependents_dirty(stat_id);

            if !self.in_update_mode {
                debug_log("Not in batch update mode, recalculating stats immediately");
                self.recalculate_all_dirty();
            }
        }
    }

    // For mark_dependents_dirty method - collect dependents first
    fn mark_dependents_dirty(&mut self, stat_id: StatId) {
        // Collect dependents into a vector first to avoid borrowing conflicts
        let dependents: Vec<StatId> = self.dependencies.get_dependents(stat_id).to_vec();

        for dependent in dependents {
            if let Some(stat) = self.stats.get_mut(&dependent) {
                debug_log(&format!("Marking dependent {dependent:?} as dirty"));
                stat.is_dirty = true;

                // Recursively mark dependents of dependents
                self.mark_dependents_dirty(dependent);
            }
        }
    }

    // For get_raw_value method - collect dependencies first
    fn get_raw_value(&mut self, stat_id: StatId) -> StatBaseValue {
        debug_log(&format!("Getting raw value for {stat_id:?}"));

        // Check if this is a formula stat
        if self.formulas.has_formula(stat_id) {
            // Collect dependencies first to avoid borrowing conflicts
            let dependencies: Vec<StatId> = self.dependencies.get_dependencies(stat_id).to_vec();

            // Ensure dependencies are up to date
            for dep_id in dependencies {
                self.get_raw_value(dep_id);
            }

            // Apply formula
            if let Some(formula_idx) = self.formulas.get_formula_index(stat_id) {
                let result = self.apply_formula(formula_idx);

                // Update the stat
                if let Some(stat) = self.stats.get_mut(&stat_id) {
                    stat.cached_value = result;
                    stat.is_dirty = false;
                }

                return result;
            }
        }

        // Regular stat
        if let Some(stat) = self.stats.get_mut(&stat_id) {
            stat.get_raw_value()
        } else {
            0
        }
    }

    fn get_formatted_value(&mut self, stat_id: StatId) -> String {
        if let Some(stat) = self.stats.get_mut(&stat_id) {
            stat.get_formatted_value()
        } else {
            "N/A".to_string()
        }
    }

    fn apply_formula(&mut self, formula_idx: usize) -> StatBaseValue {
        debug_log(&format!("Applying formula with index {formula_idx}"));

        // Take ownership of the formula temporarily
        let formula = std::mem::replace(&mut self.formulas.formulas[formula_idx], Box::new(|_| 0));
        let result = formula(self);

        debug_log(&format!("Formula result: {result:?}"));

        // Put the formula back
        self.formulas.formulas[formula_idx] = formula;
        result
    }

    // For recalculate_all_dirty method - collect stat IDs first
    fn recalculate_all_dirty(&mut self) {
        debug_log("Recalculating all dirty stats");

        // Use the calculation order from dependencies
        let calculation_order = self.dependencies.calculation_order.clone();
        for stat_id in calculation_order {
            if let Some(stat) = self.stats.get(&stat_id)
                && stat.is_dirty {
                    debug_log(&format!("Stat {stat_id:?} is dirty, recalculating"));
                    self.get_raw_value(stat_id);
                }
        }

        // Also check any stats not in the dependency graph
        // Collect stat IDs that are dirty but not in the calculation order
        let mut remaining_dirty_stats = Vec::new();
        for (&stat_id, stat) in &self.stats {
            if stat.is_dirty && !self.dependencies.calculation_order.contains(&stat_id) {
                remaining_dirty_stats.push(stat_id);
            }
        }

        // Recalculate the remaining dirty stats
        for stat_id in remaining_dirty_stats {
            debug_log(&format!(
                "Stat {stat_id:?} is dirty but not in dependency graph, recalculating"
            ));
            self.get_raw_value(stat_id);
        }
    }

    // Debugging helper
    fn dump_stat_modifiers(&self, stat_id: StatId) {
        if let Some(stat) = self.stats.get(&stat_id) {
            debug_log(&format!("Modifiers for {stat_id:?}:"));
            for (i, modifier) in stat.modifiers.iter().enumerate() {
                debug_log(&format!(
                    "  [{}] {:?} {:?}",
                    i, modifier.mod_type, modifier.value
                ));
            }
        } else {
            debug_log(&format!("No stat found with ID {stat_id:?}"));
        }
    }
}

fn main() {
    // Create a character with stats
    let mut stats = StatsSystem::new();

    // Define base stats - all as regular integers
    stats.define_stat(STRENGTH, "Strength", StatType::Integer, 10);
    stats.define_stat(DEXTERITY, "Dexterity", StatType::Integer, 8);
    stats.define_stat(CONSTITUTION, "Constitution", StatType::Integer, 12);
    stats.define_stat(INTELLIGENCE, "Intelligence", StatType::Integer, 7);

    // Define derived stats with formulas - with different stat types

    // Physical damage = strength * 3 + 5 (Integer)
    stats.define_formula_stat(
        PHYSICAL_DAMAGE,
        "Physical Damage",
        StatType::Integer,
        move |stats| {
            let str_val = stats.get_raw_value(STRENGTH);
            str_val * 3 + 5
        },
        &[STRENGTH],
    );

    // Health = constitution * 10 + strength * 2 (Integer)
    stats.define_formula_stat(
        HEALTH,
        "Health",
        StatType::Integer,
        move |stats| {
            let con_val = stats.get_raw_value(CONSTITUTION);
            let str_val = stats.get_raw_value(STRENGTH);
            con_val * 10 + str_val * 2
        },
        &[CONSTITUTION, STRENGTH],
    );

    // Mana = intelligence * 15 (Integer)
    stats.define_formula_stat(
        MANA,
        "Mana",
        StatType::Integer,
        move |stats| {
            let int_val = stats.get_raw_value(INTELLIGENCE);
            int_val * 15
        },
        &[INTELLIGENCE],
    );

    // Attack speed = dexterity * 0.05 + 1.0 (Float)
    // For fixed-point, we'll store it as an integer multiplied by 100
    stats.define_formula_stat(
        ATTACK_SPEED,
        "Attack Speed",
        StatType::Float,
        move |stats| {
            let dex_val = stats.get_raw_value(DEXTERITY);
            100 + dex_val * 5 // 1.00 + dex * 0.05
        },
        &[DEXTERITY],
    );

    // Critical chance = (dexterity * 0.5 + intelligence * 0.3) (Percent)
    stats.define_formula_stat(
        CRITICAL_CHANCE,
        "Critical Chance",
        StatType::Percent,
        move |stats| {
            let dex_val = stats.get_raw_value(DEXTERITY);
            let int_val = stats.get_raw_value(INTELLIGENCE);

            // Calculate crit chance percentage directly
            (dex_val * 5 + int_val * 3) / 10
        },
        &[DEXTERITY, INTELLIGENCE],
    );

    // Print initial stats
    println!("Simple Stats (BASE):");
    println!("\tStrength: {}", stats.get_formatted_value(STRENGTH));
    println!("\tDexterity: {}", stats.get_formatted_value(DEXTERITY));
    println!(
        "\tConstitution: {}",
        stats.get_formatted_value(CONSTITUTION)
    );
    println!(
        "\tIntelligence: {}",
        stats.get_formatted_value(INTELLIGENCE)
    );
    println!();
    println!("Derived Stats: (BASE)");
    println!(
        "\tPhysical Damage: {}",
        stats.get_formatted_value(PHYSICAL_DAMAGE)
    );
    println!("\tHealth: {}", stats.get_formatted_value(HEALTH));
    println!("\tMana: {}", stats.get_formatted_value(MANA));
    println!(
        "\tAttack Speed: {}",
        stats.get_formatted_value(ATTACK_SPEED)
    );
    println!(
        "\tCritical Chance: {}",
        stats.get_formatted_value(CRITICAL_CHANCE)
    );

    // Start batch update (avoids recalculating after each modifier)
    println!("\n\nAdding +5 Strength and 20% Increase Constitution...\n");
    stats.begin_update();
    {
        stats.add_modifier(
            STRENGTH,
            Modifier {
                mod_type: ModifierType::Flat,
                value: 5,
            },
        );

        stats.add_modifier(
            CONSTITUTION,
            Modifier {
                mod_type: ModifierType::Percentage,
                value: 20, // +20% (1.2 multiplier)
            },
        );
    }
    stats.end_update();

    // Print updated stats
    println!("\tSimple Stats:");
    println!("\tStrength: {}", stats.get_formatted_value(STRENGTH));
    println!(
        "\tConstitution: {}",
        stats.get_formatted_value(CONSTITUTION)
    );
    println!();
    println!("\tUpdated Derived Stats:");
    println!(
        "\tPhysical Damage: {}",
        stats.get_formatted_value(PHYSICAL_DAMAGE)
    );
    println!("\tHealth: {}", stats.get_formatted_value(HEALTH));
    println!(
        "\tAttack Speed: {}",
        stats.get_formatted_value(ATTACK_SPEED)
    );
    println!(
        "\tCritical Chance: {}",
        stats.get_formatted_value(CRITICAL_CHANCE)
    );

    // Add temporary buff
    println!("\n\nAdding +10 Intelligence");
    stats.add_modifier(
        INTELLIGENCE,
        Modifier {
            mod_type: ModifierType::Flat,
            value: 10,
        },
    );

    // Print updated intelligence-based stats
    println!(
        "\tIntelligence: {}",
        stats.get_formatted_value(INTELLIGENCE)
    );
    println!("\tMana: {}", stats.get_formatted_value(MANA));
    println!(
        "\tCritical Chance: {}",
        stats.get_formatted_value(CRITICAL_CHANCE)
    );

    // Debug info before batch updates
    println!("\n--- DEBUG: State before batch updates ---");
    println!("\tStrength: {}", stats.get_formatted_value(STRENGTH));
    println!(
        "\tConstitution: {}",
        stats.get_formatted_value(CONSTITUTION)
    );
    stats.dump_stat_modifiers(STRENGTH);
    stats.dump_stat_modifiers(CONSTITUTION);

    // Demonstrate batch updates with multiple modifiers
    println!("\nAdding +2 to all stats and +10% to derived stats in a batch update...\n");
    stats.begin_update();
    {
        // Add flat bonus to all stats from a "blessing" effect
        for &stat_id in &[STRENGTH, DEXTERITY, CONSTITUTION, INTELLIGENCE] {
            stats.add_modifier(
                stat_id,
                Modifier {
                    mod_type: ModifierType::Flat,
                    value: 2,
                },
            );
        }

        // Add percentage bonus to derived stats
        for &stat_id in &[PHYSICAL_DAMAGE, HEALTH, MANA, ATTACK_SPEED] {
            stats.add_modifier(
                stat_id,
                Modifier {
                    mod_type: ModifierType::Percentage,
                    value: 10, // +10%
                },
            );
        }
    }
    stats.end_update();

    // Print final stats with clear display of different stat types
    println!("\nFinal Stats After All Buffs:");
    println!("\tSimple Stats:");
    println!("\tStrength: {}", stats.get_formatted_value(STRENGTH));
    println!("\tDexterity: {}", stats.get_formatted_value(DEXTERITY));
    println!(
        "\tConstitution: {}",
        stats.get_formatted_value(CONSTITUTION)
    );
    println!(
        "\tIntelligence: {}",
        stats.get_formatted_value(INTELLIGENCE)
    );
    println!();
    println!("\tDerived Stats:");
    println!(
        "\tPhysical Damage: {}",
        stats.get_formatted_value(PHYSICAL_DAMAGE)
    );
    println!("\tHealth: {}", stats.get_formatted_value(HEALTH));
    println!("\tMana: {}", stats.get_formatted_value(MANA));
    println!(
        "\tAttack Speed: {}",
        stats.get_formatted_value(ATTACK_SPEED)
    );
    println!(
        "\tCritical Chance: {}",
        stats.get_formatted_value(CRITICAL_CHANCE)
    );

    // Example of how different stat types are displayed
    println!("\nExample of different stat type displays:");
    println!(
        "Integer (Strength): {}",
        stats.get_formatted_value(STRENGTH)
    );
    println!(
        "Float (Attack Speed): {}",
        stats.get_formatted_value(ATTACK_SPEED)
    );
    println!(
        "Percent (Critical Chance): {}",
        stats.get_formatted_value(CRITICAL_CHANCE)
    );
}
