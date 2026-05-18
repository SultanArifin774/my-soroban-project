# Stellar Train Ticket DApp

**Stellar Train Ticket DApp** - Blockchain-Based Railway Ticket Schedule Management System
CONTRACT_ID : CDKMCC4XOKIWLRERT7Z6CW4TNUF5YQBOODSQTFXRLC7PJMK7BWXFF6QK

## Project Description

Stellar Train Ticket DApp is a decentralized smart contract application built on the Stellar blockchain using the Soroban SDK. The project provides a blockchain-based railway ticket and schedule management system that stores train data securely and transparently on-chain.

The smart contract enables users to create train schedules, search available routes, update seat availability, and remove schedules directly through blockchain interactions without relying on centralized databases.

Each train record is uniquely identified by its train number (Nomor KA) and stored inside Soroban instance storage for persistent and reliable access.

---

## Project Vision

Our vision is to modernize railway information systems through decentralization by:

- **Decentralizing Schedule Data**
  - Removing dependence on centralized systems

- **Ensuring Transparency**
  - Providing transparent and verifiable train schedule information

- **Improving Reliability**
  - Preventing accidental manipulation or unauthorized changes

- **Creating Trustless Operations**
  - Managing ticket information through smart contract logic

- **Building Future Mobility Infrastructure**
  - Establishing a foundation for blockchain-powered transportation systems

---

## Key Features

### 1. Train Schedule Creation

- Create railway schedules directly on-chain
- Store train details including:
  - Train Number
  - Train Name
  - Departure Station
  - Arrival Station
  - Departure Time
  - Arrival Time
  - Route Stations
  - Ticket Price
  - Seat Capacity

---

### 2. Route-Based Search

- Search train schedules by:

```text
Departure Station
↓
Arrival Station
```

- Retrieve multiple matching schedules
- Simplified route discovery process

---

### 3. Seat Availability Management

- Update available seats dynamically
- Validation prevents:

```text
Available Seats > Total Seats
```

- Track remaining train capacity

---

### 4. Schedule Removal

- Delete train schedules by train number (ID)
- Automatically updates blockchain storage

---

### 5. Blockchain Security & Transparency

- All train information is stored on-chain
- Transparent state changes
- Immutable transaction history
- Secure storage using Soroban smart contracts

---

## Smart Contract Functions

### Create

```rust
create_trainticket()
```

Creates a new train schedule.

Parameters:

- id
- train_name
- departure_station
- arrival_station
- departure_time
- arrival_time
- stations
- price
- total_seats

---

### Read All

```rust
get_trainticket()
```

Retrieves all train schedules.

---

### Read by Route

```rust
get_train_by_route()
```

Retrieves train schedules based on:

- departure_station
- arrival_station

---

### Update

```rust
update_available_seats()
```

Updates available seats for a specific train.

Parameters:

- id
- new_available_seats

---

### Delete

```rust
delete_train()
```

Deletes train schedules by train ID.

---

## Data Structure

```rust
pub struct TrainTicket {

    id: u64,

    train_name: String,

    departure_station: String,
    arrival_station: String,

    departure_time: u64,
    arrival_time: u64,

    stations: Vec<String>,

    price: u64,

    total_seats: u32,
    available_seats: u32,
}
```

---

## Future Scope

### Short-Term Improvements

1. Ticket purchasing system

```rust
buy_ticket()
```

Automatically decreases available seats after purchase.

2. Ticket cancellation

```rust
cancel_ticket()
```

Returns seat allocation after cancellation.

3. User ownership

- Associate ticket ownership with wallet addresses

---

### Medium-Term Development

4. Passenger information management

- Passenger name
- Passenger ID
- Booking information

5. Payment integration

- Stellar token payments
- Native asset support

6. Seat selection

- Choose specific seat numbers

---

### Long-Term Vision

7. NFT-based train tickets

- Tickets become transferable blockchain assets

8. Cross-platform transportation integration

- Train
- Bus
- Flight
- Ferry

9. Decentralized ticket marketplace

10. AI-powered travel recommendations

---

## Technical Requirements

- Soroban SDK
- Rust
- Stellar Blockchain
- Soroban Studio

---

## Getting Started

Deploy the smart contract to Soroban and interact using:

```rust
create_trainticket()
get_trainticket()
get_train_by_route()
update_available_seats()
delete_train()
```

---

**Stellar Train Ticket DApp**
Building Transparent Railway Infrastructure on Blockchain