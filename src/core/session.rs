use crate::render;

#[derive(Debug)]
pub enum Entity {
    PNI,
    Masyumi,
    PKI,
    NU,
    Military,
}

#[derive(Debug)]
pub enum ProvinceEnum {
    Jakarta,
    JawaBarat,
    JawaTengah,
    JawaTimur,
    Sumatra,
    Kalimantan,
    Sulawesi,
}

#[derive(Debug)]
pub struct Session {
    pub time: u64,
    pub political_entities: Vec<PoliticalEntity>,
    pub player: Entity,
    pub provinces: Vec<Province>,
}

#[derive(Debug)]
pub struct Government {
    pub rulling_entity: Entity,
    pub stability: u8,
    pub corruption: u8,
}

#[derive(Debug)]
pub struct PoliticalEntity {
    pub name: Entity,
    pub national_funds: u64,
}

#[derive(Debug)]
pub struct Province {
    pub name: ProvinceEnum,
    pub population: u64,
    pub society: Society,
    pub entites_state: Vec<ProvinceEntityState>,
}

#[derive(Debug)]
pub struct Society {
    pub upper_class: u8,
    pub workers: u8,
    pub unemployee: u8,
}

#[derive(Debug)]
pub struct ProvinceEntityState {
    pub entity: Entity,
    pub cadres: u64,
    pub supporters: u8,
}

impl Session {
    pub fn start() {
        let mut session = Self::init(Entity::PKI);
        render::play::run(&mut session);
    }

    pub fn init(entity: Entity) -> Self {
        Session {
            time: 0,
            political_entities: PoliticalEntity::init(),
            player: entity,
            provinces: Province::init(),
        }
    }

    pub fn get_all(&self) -> &Self {
        self
    }

    pub fn get_info_jabar(&self) -> u64 {
        self.provinces
            .get(1)
            .unwrap()
            .entites_state
            .get(2)
            .unwrap()
            .cadres
    }

    pub fn recrut(
        &mut self,
        count: u64,
        entity: Entity,
        province: ProvinceEnum,
    ) -> Result<(), String> {
        let index = ProvinceEntityState::get_entity_state_index(province, entity);
        match index {
            Some(index) => {
                let province = self.provinces.get_mut(index.0).unwrap();
                let entity_state = province.entites_state.get_mut(index.1).unwrap();
                entity_state.cadres = entity_state.cadres + count as u64;
                Ok(())
            }
            None => Err("State not found.".to_string()),
        }
    }
}

impl PoliticalEntity {
    pub fn init() -> Vec<PoliticalEntity> {
        vec![
            PoliticalEntity {
                name: Entity::PNI,
                national_funds: 200000,
            },
            PoliticalEntity {
                name: Entity::Masyumi,
                national_funds: 180000,
            },
            PoliticalEntity {
                name: Entity::PKI,
                national_funds: 70000,
            },
        ]
    }
}

impl Province {
    pub fn init() -> Vec<Province> {
        vec![
            Province {
                name: ProvinceEnum::Jakarta,
                population: 1300000,
                society: Society {
                    upper_class: 2,
                    workers: 80,
                    unemployee: 18,
                },
                entites_state: vec![
                    ProvinceEntityState {
                        entity: Entity::PNI,
                        cadres: 12000,
                        supporters: 12,
                    },
                    ProvinceEntityState {
                        entity: Entity::Masyumi,
                        cadres: 13800,
                        supporters: 10,
                    },
                    ProvinceEntityState {
                        entity: Entity::PKI,
                        cadres: 9400,
                        supporters: 10,
                    },
                ],
            },
            Province {
                name: ProvinceEnum::JawaBarat,
                population: 1300000,
                society: Society {
                    upper_class: 2,
                    workers: 80,
                    unemployee: 18,
                },
                entites_state: vec![
                    ProvinceEntityState {
                        entity: Entity::PNI,
                        cadres: 12000,
                        supporters: 12,
                    },
                    ProvinceEntityState {
                        entity: Entity::Masyumi,
                        cadres: 13800,
                        supporters: 10,
                    },
                    ProvinceEntityState {
                        entity: Entity::PKI,
                        cadres: 2300,
                        supporters: 10,
                    },
                ],
            },
            Province {
                name: ProvinceEnum::JawaTengah,
                population: 1300000,
                society: Society {
                    upper_class: 2,
                    workers: 80,
                    unemployee: 18,
                },
                entites_state: vec![
                    ProvinceEntityState {
                        entity: Entity::PNI,
                        cadres: 12000,
                        supporters: 12,
                    },
                    ProvinceEntityState {
                        entity: Entity::Masyumi,
                        cadres: 13800,
                        supporters: 10,
                    },
                    ProvinceEntityState {
                        entity: Entity::PKI,
                        cadres: 2600,
                        supporters: 10,
                    },
                ],
            },
            Province {
                name: ProvinceEnum::JawaTimur,
                population: 1300000,
                society: Society {
                    upper_class: 2,
                    workers: 80,
                    unemployee: 18,
                },
                entites_state: vec![
                    ProvinceEntityState {
                        entity: Entity::PNI,
                        cadres: 12000,
                        supporters: 12,
                    },
                    ProvinceEntityState {
                        entity: Entity::Masyumi,
                        cadres: 13800,
                        supporters: 10,
                    },
                    ProvinceEntityState {
                        entity: Entity::PKI,
                        cadres: 5900,
                        supporters: 10,
                    },
                ],
            },
        ]
    }
}

impl ProvinceEntityState {
    pub fn get_entity_state_index(
        province: ProvinceEnum,
        entity: Entity,
    ) -> Option<(usize, usize)> {
        let province_index: usize;
        let entity_index: usize;

        match province {
            ProvinceEnum::Jakarta => {
                province_index = 0;
            }
            ProvinceEnum::JawaBarat => {
                province_index = 1;
            }
            ProvinceEnum::JawaTengah => {
                province_index = 2;
            }
            ProvinceEnum::JawaTimur => {
                province_index = 3;
            }
            _ => {
                return None;
            }
        }

        match entity {
            Entity::PNI => {
                entity_index = 0;
            }
            Entity::Masyumi => {
                entity_index = 1;
            }
            Entity::PKI => {
                entity_index = 2;
            }
            _ => {
                return None;
            }
        }

        Some((province_index, entity_index))
    }
}
