//! The HUD sample's encounter: heroes hit foes and the boss, foes fall and come back, the boss strikes back,
//! Kaela casts her abilities, and the objectives fill. What it changes the HUD shows in `HudDemo::draw`.

use super::*;

impl HudDemo {
    /// The game: heroes hit foes and the boss, foes die and come back, the boss strikes back, abilities cool
    /// down, and objectives fill.
    pub(super) fn simulate(&mut self, doc: &mut Document, dt: f32) {
        if dt == 0.0 {
            return;
        }
        let t = self.clock;
        self.heading = 0.55 * (t * 0.13).sin() + 0.25 * (t * 0.047).sin();
        // Foes drift, and come back a while after they fall.
        for f in &mut self.foes {
            f.x += f.vx * dt;
            if !(0.05..=0.8).contains(&f.x) {
                f.vx = -f.vx;
                f.x = f.x.clamp(0.05, 0.8);
            }
            f.phase += dt;
            if let Some(d) = &mut f.dead_for {
                *d += dt;
                if *d > 2.6 {
                    f.dead_for = None;
                    f.hp = f.max;
                    f.bar.set(1.0);
                    f.bar.shown = 1.0;
                    f.bar.trailing = 1.0;
                    f.x = self.rng.range(0.3, 0.7);
                    doc.set_class_id(f.node, self.c.dead, false).expect("a foe");
                }
            }
        }
        if self.foes.get(self.target).is_none_or(|f| f.dead_for.is_some()) {
            let alive: Vec<usize> = (0..self.foes.len())
                .filter(|&i| self.foes[i].dead_for.is_none())
                .collect();
            if !alive.is_empty() {
                let old = self.target;
                self.target = alive[self.rng.below(alive.len())];
                if let Some(f) = self.foes.get(old) {
                    doc.set_class_id(f.node, self.c.target, false).expect("a foe");
                }
                doc.set_class_id(self.foes[self.target].node, self.c.target, true)
                    .expect("a foe");
            }
        }
        // The party's hits, as many a second as the level asks.
        self.hit_budget += dt * LEVELS[self.level].hits;
        while self.hit_budget >= 1.0 {
            self.hit_budget -= 1.0;
            let hero = 1 + self.rng.below(3);
            let crit = self.rng.f() < 0.14;
            let amount = self.rng.range(320.0, 1_450.0) * if crit { 2.2 } else { 1.0 };
            if self.rng.f() < 0.25 {
                self.hit_boss(doc, hero, amount, crit);
            } else {
                let alive: Vec<usize> = (0..self.foes.len())
                    .filter(|&i| self.foes[i].dead_for.is_none())
                    .collect();
                if let Some(&i) = alive.get(self.rng.below(alive.len())) {
                    self.hit_foe(doc, hero, i, amount, crit);
                }
            }
        }
        // Kaela fires at her target, and the crosshair kicks.
        self.fire -= dt;
        if self.fire <= 0.0 {
            self.fire = self.rng.range(0.28, 0.5);
            if self.foes.get(self.target).is_some_and(|f| f.dead_for.is_none()) {
                let crit = self.rng.f() < 0.2;
                let amount = self.rng.range(420.0, 900.0) * if crit { 2.0 } else { 1.0 };
                self.hit_foe(doc, 0, self.target, amount, crit);
                self.hit_marker(doc, crit);
            }
        }
        self.think_abilities(doc, dt);
        // The boss strikes the party now and then; Isolde heals.
        self.boss_attack -= dt;
        if self.boss_attack <= 0.0 && self.victory.is_none() {
            self.boss_attack = self.rng.range(3.5, 6.5);
            let raw = self.rng.range(700.0, 1_900.0);
            let soaked = raw.min(self.shield_v * 2_000.0);
            self.shield_v = (self.shield_v - soaked / 2_000.0).max(0.0);
            self.health = (self.health - (raw - soaked) / 10_000.0).max(0.18);
            let m = self.rng.below(3);
            self.party[m].health = (self.party[m].health - self.rng.range(0.15, 0.4)).max(0.08);
            self.hurt_flip = !self.hurt_flip;
            doc.set_class_id(self.hurt, self.c.a, self.hurt_flip)
                .expect("the hurt layer");
            doc.set_class_id(self.hurt, self.c.b, !self.hurt_flip)
                .expect("the hurt layer");
            let mut amount = String::new();
            thousands(&mut amount, raw as u32);
            self.log_line("Hollow Star", "Void Lash hits Kaela for".into(), amount, "hurt");
        }
        for (i, m) in self.party.iter_mut().enumerate() {
            m.health = (m.health + dt * if i == 1 { 0.05 } else { 0.035 }).min(1.0);
            m.mana = (m.mana + dt * 0.02 * (1.0 + (t * 0.7 + i as f32).sin())).clamp(0.05, 1.0);
        }
        self.health = (self.health + dt * 0.018).min(1.0);
        self.mana_v = (self.mana_v + dt * 4.0).min(100.0);
        self.shield_v = (self.shield_v + dt * 0.01).min(1.0);
        // Shards turn up; the enrage timer runs down.
        self.shard_timer -= dt;
        if self.shard_timer <= 0.0 && self.shards < 20 {
            self.shard_timer = self.rng.range(1.5, 3.5);
            self.shards += 1;
            if self.shards == 20 {
                self.say("Objective complete", "Collect ember shards");
            }
        }
        if self.victory.is_none() {
            self.enrage_left = (self.enrage_left - dt).max(0.0);
        }
        if let Some(v) = &mut self.victory {
            *v += dt;
            if *v > 6.0 {
                self.restart(doc);
                self.say("Encounter", "The rift stirs again");
            }
        }
        for b in &mut self.buffs {
            b.1 -= dt;
            if b.1 <= 0.0 {
                b.1 += b.2;
            }
        }
        self.toast_age += dt;
        self.rift_hit -= dt;
    }

    pub(super) fn hit_foe(&mut self, doc: &mut Document, hero: usize, i: usize, amount: f32, crit: bool) {
        let (sx, sy) = self.foe_screen(i);
        let scale = [0.62, 0.8, 1.0][self.foes[i].depth];
        let jitter = self.rng.range(-18.0, 18.0);
        self.number(doc, sx + jitter, sy - 30.0 * scale, amount, crit, 0);
        let f = &mut self.foes[i];
        f.hp -= amount;
        f.bar.set(f.hp / f.max);
        let name = FOE_NAMES[f.name];
        let mut text = String::new();
        thousands(&mut text, amount as u32);
        if crit {
            text.push('!');
        }
        let kind = match (hero, crit) {
            (0, _) => "mine",
            (_, true) => "crit",
            _ => "",
        };
        self.log_line(HEROES[hero], format!("hits {name} for"), text, kind);
        if self.foes[i].hp <= 0.0 {
            self.foes[i].hp = 0.0;
            self.foes[i].dead_for = Some(0.0);
            doc.set_class_id(self.foes[i].node, self.c.dead, true).expect("a foe");
            self.kill(doc, hero, name);
        }
    }

    pub(super) fn hit_boss(&mut self, doc: &mut Document, hero: usize, amount: f32, crit: bool) {
        if self.victory.is_some() {
            return;
        }
        let (rx, ry) = doc.element_rect(self.rift).map_or((0.0, 0.0), |r| (r.x, r.y));
        let (dx, dy) = (self.rng.range(-70.0, 70.0), self.rng.range(-60.0, 40.0));
        self.number(doc, rx + dx, ry + dy, amount, crit, 0);
        let before = self.boss_hp;
        self.boss_hp = (self.boss_hp - amount / 2_400_000.0).max(0.0);
        if self.rift_hit <= 0.0 {
            self.rift_hit = 0.3;
        }
        for (mark, phase) in [(0.66, "II"), (0.33, "III")] {
            if before > mark && self.boss_hp <= mark {
                doc.set_text(self.phase, phase);
                self.say(
                    "Phase",
                    if phase == "II" {
                        "The Hollow Star splits the sky"
                    } else {
                        "The Hollow Star is enraged"
                    },
                );
            }
        }
        let mut text = String::new();
        thousands(&mut text, amount as u32);
        self.log_line(
            HEROES[hero],
            "hits The Hollow Star for".into(),
            text,
            if crit { "crit" } else { "" },
        );
        if self.boss_hp == 0.0 {
            self.victory = Some(0.0);
            self.say("Victory", "The Hollow Star falls");
            self.log_line("System", "The rift is".into(), "sealed".into(), "sys");
            doc.set_text(self.phase, "I");
        }
    }

    pub(super) fn kill(&mut self, doc: &mut Document, hero: usize, name: &'static str) {
        self.defeated += 1;
        let first = doc.tree().children(self.feed).next();
        let node = doc
            .insert_template(self.feed, first, &self.kill_template)
            .expect("the feed takes kills");
        let k = find(doc, node, "k");
        doc.set_text(k, HEROES[hero]);
        let v = find(doc, node, "v");
        doc.set_text(v, name);
        doc.set_class_id(node, self.c.mine, hero == 0).expect("a kill");
        self.kills.push_back((node, self.clock));
        while self.kills.len() > 5 {
            let (old, _) = self.kills.pop_front().expect("not empty");
            let _ = doc.remove(old);
        }
        self.log_line(HEROES[hero], "defeats".into(), name.into(), "sys");
        self.xp_v += 2_400.0;
        if self.xp_v >= 100_000.0 {
            self.xp_v -= 100_000.0;
            self.player_level += 1;
            doc.set_text(self.level_badge, &self.player_level.to_string());
            let text = format!("Level {}", self.player_level);
            self.say("Level up", &text);
        }
        if self.defeated.is_multiple_of(6) && self.anchors < 4 {
            self.anchors += 1;
            if self.anchors == 4 {
                self.say("Objective complete", "Destroy rift anchors");
            }
        }
    }

    /// Shows a damage number at a point of the page: the next of the pool, its animation started again.
    pub(super) fn number(&mut self, doc: &mut Document, x: f32, y: f32, amount: f32, crit: bool, kind: u8) {
        if self.numbers.is_empty() {
            return;
        }
        let at = self.next_number;
        self.next_number = (at + 1) % self.numbers.len();
        let n = &mut self.numbers[at];
        n.flip = !n.flip;
        n.born = self.clock;
        let node = n.node;
        let flip = n.flip;
        self.text.clear();
        if kind == 1 {
            self.text.push('+');
        }
        thousands(&mut self.text, amount as u32);
        if crit {
            self.text.push('!');
        }
        let c = &self.c;
        self.w.text(doc, node, &self.text);
        self.w.translate(doc, node, x, y);
        self.w.class(doc, node, c.crit, crit);
        self.w.class(doc, node, c.heal, kind == 1);
        self.w.class(doc, node, c.taken, kind == 2);
        self.w.class(doc, node, c.a, flip);
        self.w.class(doc, node, c.b, !flip);
    }

    pub(super) fn hit_marker(&mut self, doc: &mut Document, crit: bool) {
        self.hit_flip = !self.hit_flip;
        let c = &self.c;
        self.w.class(doc, self.hitmark, c.a, self.hit_flip);
        self.w.class(doc, self.hitmark, c.b, !self.hit_flip);
        self.w.class(doc, self.hitmark, c.crit, crit);
        self.wide_for = 0.09;
    }

    /// A click on the scene: a shot where it lands, at the nearest foe or the rift.
    pub(super) fn shoot(&mut self, doc: &mut Document, x: f32, y: f32) {
        let near = (0..self.foes.len())
            .filter(|&i| self.foes[i].dead_for.is_none())
            .map(|i| {
                let (fx, fy) = self.foe_screen(i);
                (i, (fx - x).hypot(fy - 10.0 - y))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let crit = self.rng.f() < 0.3;
        let amount = self.rng.range(600.0, 1_200.0) * if crit { 2.0 } else { 1.0 };
        if let Some((i, d)) = near
            && d < 60.0
        {
            self.hit_foe(doc, 0, i, amount, crit);
            self.hit_marker(doc, crit);
        } else if let Some(r) = doc.element_rect(self.rift)
            && (r.x - x).hypot(r.y - y) < 120.0
        {
            self.hit_boss(doc, 0, amount, crit);
            self.hit_marker(doc, crit);
        } else {
            self.wide_for = 0.09;
        }
    }

    /// Kaela uses an ability now and then, when one is ready and there's mana for it.
    pub(super) fn think_abilities(&mut self, doc: &mut Document, dt: f32) {
        for s in &mut self.slots {
            s.left = (s.left - dt).max(0.0);
            s.used_for -= dt;
        }
        if let Some((i, left)) = &mut self.casting {
            *left -= dt;
            if *left <= 0.0 {
                let i = *i;
                self.casting = None;
                self.land(doc, i);
            }
            return;
        }
        self.think -= dt;
        if self.think > 0.0 {
            return;
        }
        self.think = self.rng.range(0.7, 1.6);
        let ready: Vec<usize> = (0..self.slots.len())
            .filter(|&i| self.slots[i].left == 0.0 && self.mana_v >= ABILITIES[i].3)
            .collect();
        if let Some(&i) = ready.get(self.rng.below(ready.len())) {
            self.use_ability(doc, i);
        }
    }

    /// Starts ability `i`: cast it, or use it at once.
    pub(super) fn use_ability(&mut self, doc: &mut Document, i: usize) {
        let (name, cooldown, cast, cost, _) = ABILITIES[i];
        if self.slots[i].left > 0.0 || self.casting.is_some() || self.mana_v < cost || self.menu.open {
            return;
        }
        self.mana_v -= cost;
        self.slots[i].left = cooldown;
        self.slots[i].used_for = 0.25;
        if cast > 0.0 {
            self.casting = Some((i, cast));
            doc.set_text(self.cast_name, name);
            self.cast_bar.set(0.0);
            self.cast_bar.shown = 0.0;
        } else {
            self.land(doc, i);
        }
    }

    /// What ability `i` does as its cast ends.
    pub(super) fn land(&mut self, doc: &mut Document, i: usize) {
        let (name, ..) = ABILITIES[i];
        match ABILITIES[i].4 {
            Effect::Hit(power) => {
                if self.foes.get(self.target).is_some_and(|f| f.dead_for.is_none()) {
                    let amount = self.rng.range(1_400.0, 2_200.0) * power;
                    self.hit_foe(doc, 0, self.target, amount, true);
                    self.hit_marker(doc, true);
                }
            }
            Effect::Nova => {
                for k in 0..self.foes.len() {
                    if self.foes[k].dead_for.is_none() {
                        let amount = self.rng.range(2_000.0, 3_400.0);
                        let crit = self.rng.f() < 0.4;
                        self.hit_foe(doc, 0, k, amount, crit);
                    }
                }
                self.hit_boss(doc, 0, 16_000.0, true);
            }
            Effect::Shield => self.shield_v = 1.0,
            Effect::Heal => {
                let amount = self.rng.range(1_800.0, 2_600.0);
                self.health = (self.health + amount / 10_000.0).min(1.0);
                let (w, h) = self.scene_size;
                self.number(doc, w * 0.5, h - 170.0, amount, false, 1);
            }
            Effect::Dash => self.wide_for = 0.2,
        }
        self.log_line("Kaela", "uses".into(), name.into(), "mine");
    }

    /// Where foe `i` is drawn, in page pixels.
    pub(super) fn foe_screen(&self, i: usize) -> (f32, f32) {
        foe_at(&self.foes[i], self.scene_size)
    }
}
