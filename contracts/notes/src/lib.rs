#![no_std]

use soroban_sdk::{
    contract,
    contractimpl,
    contracttype,
    symbol_short,
    Env,
    String,
    Symbol,
    Vec
};

#[contracttype]
#[derive(Clone, Debug)]
pub struct TrainTicket {
    // Nomor KA
    id: u64,

    // Nama kereta
    train_name: String,

    // Stasiun awal dan akhir
    departure_station: String,
    arrival_station: String,

    // Waktu
    departure_time: u64,
    arrival_time: u64,

    // Daftar stasiun
    stations: Vec<String>,

    // Harga
    price: u64,

    // Kapasitas kursi
    total_seats: u32,
    available_seats: u32,
}

const TRAIN_DATA: Symbol =
    symbol_short!("TRAINS");

#[contract]
pub struct TrainTicketContract;

#[contractimpl]
impl TrainTicketContract {

    // READ semua kereta
    pub fn get_trainticket(
        env: Env
    ) -> Vec<TrainTicket> {

        env.storage()
            .instance()
            .get(&TRAIN_DATA)
            .unwrap_or(Vec::new(&env))
    }

    // CREATE
    pub fn create_trainticket(
        env: Env,
        id: u64,
        train_name: String,
        departure_station: String,
        arrival_station: String,
        departure_time: u64,
        arrival_time: u64,
        stations: Vec<String>,
        price: u64,
        total_seats: u32
    ) -> String {

        let mut trains: Vec<TrainTicket> =
            env.storage()
            .instance()
            .get(&TRAIN_DATA)
            .unwrap_or(Vec::new(&env));

        let train = TrainTicket {
            id,
            train_name,
            departure_station,
            arrival_station,
            departure_time,
            arrival_time,
            stations,
            price,
            total_seats,
            available_seats: total_seats,
        };

        trains.push_back(train);

        env.storage()
            .instance()
            .set(&TRAIN_DATA, &trains);

        String::from_str(
            &env,
            "Kereta berhasil ditambahkan"
        )
    }

    // READ berdasarkan rute
    pub fn get_train_by_route(
        env: Env,
        departure_station: String,
        arrival_station: String
    ) -> Vec<TrainTicket> {

        let trains: Vec<TrainTicket> =
            env.storage()
            .instance()
            .get(&TRAIN_DATA)
            .unwrap_or(Vec::new(&env));

        let mut results =
            Vec::new(&env);

        for i in 0..trains.len() {

            let train =
                trains.get(i).unwrap();

            if train.departure_station
                == departure_station
                &&
                train.arrival_station
                == arrival_station {

                results.push_back(train);
            }
        }

        results
    }

    // DELETE
    pub fn delete_train(
        env: Env,
        id: u64
    ) -> String {

        let mut trains: Vec<TrainTicket> =
            env.storage()
            .instance()
            .get(&TRAIN_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..trains.len() {

            let train =
                trains.get(i).unwrap();

            if train.id == id {

                trains.remove(i);

                env.storage()
                    .instance()
                    .set(
                        &TRAIN_DATA,
                        &trains
                    );

                return String::from_str(
                    &env,
                    "Jadwal berhasil dihapus"
                );
            }
        }

        String::from_str(
            &env,
            "Kereta tidak ditemukan"
        )
    }

    // UPDATE seat tersedia
    pub fn update_available_seats(
        env: Env,
        id: u64,
        new_available_seats: u32
    ) -> String {

        let mut trains: Vec<TrainTicket> =
            env.storage()
            .instance()
            .get(&TRAIN_DATA)
            .unwrap_or(Vec::new(&env));

        for i in 0..trains.len() {

            // clone penting di Soroban
            let mut train =
                trains.get(i)
                .unwrap()
                .clone();

            if train.id == id {

                if new_available_seats
                    > train.total_seats {

                    return String::from_str(
                        &env,
                        "Seat melebihi kapasitas"
                    );
                }

                train.available_seats =
                    new_available_seats;

                trains.set(i, train);

                env.storage()
                    .instance()
                    .set(
                        &TRAIN_DATA,
                        &trains
                    );

                return String::from_str(
                    &env,
                    "Seat berhasil diperbarui"
                );
            }
        }

        String::from_str(
            &env,
            "Kereta tidak ditemukan"
        )
    }
}

mod test;