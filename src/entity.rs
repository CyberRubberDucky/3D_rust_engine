use std::collections::HashMap;
use glam::Vec3;
use crate::transform::Transform;
use crate::model::Model;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EntityId(pub u32);

pub struct ModelComponent {
    pub model: Model,
}

pub trait Script: Send + Sync {
    fn update(&mut self, ctx: &mut ScriptContext);
}

pub struct ScriptContext<'a> {
    pub entity_id: EntityId,
    pub delta_time: f32,
    pub world: &'a mut World,
}

impl<'a> ScriptContext<'a> {
    pub fn get_transform_mut(&mut self) -> Option<&mut Transform> {
        self.world.transforms.get_mut(&self.entity_id)
    }
}

pub struct MoveForward {
    pub speed: f32,
}

impl Script for MoveForward {
    fn update(&mut self, ctx: &mut ScriptContext) {
        let delta_time = ctx.delta_time;
        if let Some(transform) = ctx.get_transform_mut() {
            transform.translate(Vec3::Z * delta_time * self.speed);
        }
    }
}

pub struct World {
    next_entity_id: u32,
    pub transforms: HashMap<EntityId, Transform>,
    pub models: HashMap<EntityId, ModelComponent>,
    scripts: HashMap<EntityId, Box<dyn Script>>,
    parents: HashMap<EntityId, EntityId>,
}

impl World {
    pub fn new() -> Self {
        Self {
            next_entity_id: 0,
            transforms: HashMap::new(),
            models: HashMap::new(),
            scripts: HashMap::new(),
            parents: HashMap::new(),
        }
    }

    pub fn spawn(&mut self, transform: Transform) -> EntityBuilder {
        let id = EntityId(self.next_entity_id);
        self.next_entity_id += 1;
        self.transforms.insert(id, transform);
        EntityBuilder::new(self, id)
    }

    pub fn get_transform(&mut self, entity: EntityId) -> Option<&mut Transform> {
        self.transforms.get_mut(&entity)
    }

    pub fn update_scripts(&mut self, delta_time: f32) {
        let entity_ids: Vec<EntityId> = self.scripts.keys().copied().collect();
        
        for entity_id in entity_ids {
            if let Some(mut script) = self.scripts.remove(&entity_id) {
                let mut ctx = ScriptContext {
                    entity_id,
                    delta_time,
                    world: self,
                };
                script.update(&mut ctx);
                self.scripts.insert(entity_id, script);
            }
        }
    }

    pub fn get_renderable_entities(&self) -> Vec<(EntityId, &Transform, &ModelComponent)> {
        self.transforms
            .iter()
            .filter_map(|(entity_id, transform)| {
                self.models.get(entity_id).map(|model| (*entity_id, transform, model))
            })
            .collect()
    }
}

pub struct EntityBuilder<'a> {
    world: &'a mut World,
    entity_id: EntityId,
}

impl<'a> EntityBuilder<'a> {
    fn new(world: &'a mut World, entity_id: EntityId) -> Self {
        Self { world, entity_id }
    }

    pub fn with_model(self, path: &str) -> Self {
        let model = Model::load_gltf(path).unwrap_or_else(|_| Model::triangle());
        self.world.models.insert(self.entity_id, ModelComponent { model });
        self
    }

    pub fn with_script<S: Script + 'static>(self, script: S) -> Self {
        self.world.scripts.insert(self.entity_id, Box::new(script));
        self
    }

    pub fn build(self) -> EntityId {
        self.entity_id
    }
}