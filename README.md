# Tokenised Peer-to-Peer Medical Equipment Rental Payments

## Project Title
**Tokenised Peer-to-Peer Medical Equipment Rental Payments on Stellar**

## Project Description
This project implements a blockchain-based smart contract solution for hospitals and medical facilities to rent medical equipment using tokenized payments on the Stellar network. The smart contract facilitates secure, transparent, and efficient peer-to-peer rental transactions between equipment owners and hospitals, eliminating intermediaries and reducing transaction costs.

The system uses Soroban smart contracts (Stellar's smart contract platform) to manage rental agreements, track equipment usage, and automate payment settlements using native Stellar tokens.

## Project Vision
Our vision is to revolutionize the medical equipment rental industry by:

- **Democratizing Access**: Making expensive medical equipment accessible to smaller hospitals and clinics through affordable, short-term rentals
- **Reducing Costs**: Eliminating intermediaries and reducing transaction fees through blockchain technology
- **Increasing Transparency**: Providing immutable, auditable records of all rental transactions
- **Enabling Trust**: Creating a decentralized marketplace where equipment owners and renters can transact directly with confidence
- **Improving Healthcare**: Ultimately improving patient care by ensuring medical facilities have access to the equipment they need when they need it

By leveraging Stellar's fast, low-cost blockchain infrastructure, we aim to create a global marketplace for medical equipment rentals that benefits both equipment owners and healthcare providers worldwide.

## Key Features

### 1. **Create Rental Agreements**
- Hospitals can create rental agreements specifying equipment details, rental duration, and token payment amount
- Automated agreement generation with unique rental IDs
- Timestamp tracking for rental start times
- Authentication required from the renting hospital

### 2. **Complete Rental Transactions**
- Equipment owners can mark rentals as completed once the rental period ends
- Automatic status updates from active to completed
- Authentication required from the equipment owner
- Immutable transaction records on the blockchain

### 3. **View Rental Details**
- Transparent access to rental agreement information
- Track rental status (active, completed, expired)
- View payment amounts, duration, and involved parties
- Query rental history by rental ID

### 4. **Rental Expiration Checking**
- Automated expiration checking based on rental duration
- Time-based validation using blockchain timestamps
- Helps prevent disputes by clearly defining rental periods

### 5. **Decentralized & Trustless**
- No intermediaries required
- Smart contract enforces agreement terms automatically
- Transparent and auditable transaction history
- Reduced risk of fraud or non-payment

## Future Scope

### Short-term Enhancements
1. **Token Integration**: Direct integration with Stellar Asset tokens for automatic payment processing
2. **Deposit System**: Implement security deposits to protect equipment owners
3. **Rating System**: Add reputation scores for both renters and equipment owners
4. **Multi-equipment Rentals**: Support bundling multiple equipment items in a single rental agreement

### Medium-term Development
1. **Insurance Integration**: Partner with insurance providers for equipment damage coverage
2. **Maintenance Tracking**: Add equipment maintenance history and certification verification
3. **Dynamic Pricing**: Implement smart pricing based on demand, equipment age, and rental duration
4. **Mobile Application**: Develop user-friendly mobile apps for iOS and Android
5. **Payment Schedules**: Support installment payments for long-term rentals

### Long-term Goals
1. **Cross-chain Compatibility**: Enable rentals across multiple blockchain networks
2. **AI-powered Matching**: Use machine learning to match equipment availability with hospital needs
3. **Supply Chain Integration**: Track equipment from manufacturer to rental to maintenance
4. **Global Marketplace**: Expand to create a worldwide medical equipment sharing economy
5. **Regulatory Compliance**: Build automated compliance checking for different jurisdictions
6. **DAO Governance**: Transition to community governance for platform decisions

### Advanced Features
- **Emergency Equipment Access**: Priority system for critical medical emergencies
- **Equipment Tokenization**: NFT representation of physical equipment for ownership tracking
- **Predictive Analytics**: Forecast equipment demand and optimize inventory
- **Carbon Credit Integration**: Track and reward sustainable equipment usage practices
- **Telemedicine Integration**: Connect equipment rentals with remote diagnostic services

---

## Technical Specifications

**Blockchain**: Stellar Network  
**Smart Contract Platform**: Soroban SDK  
**Language**: Rust (no_std)  
**Storage**: Persistent instance storage with TTL extension  

## Contract Functions

| Function | Description | Authentication |
|----------|-------------|----------------|
| `create_rental()` | Creates a new rental agreement | Renter required |
| `complete_rental()` | Marks rental as completed | Owner required |
| `view_rental()` | Retrieves rental details | Public |
| `is_rental_expired()` | Checks if rental period has ended | Public |

## Getting Started

### Prerequisites
- Rust toolchain
- Soroban CLI
- Stellar account with test tokens

### Deployment
```bash
# Build the contract
soroban contract build

# Deploy to Stellar testnet
soroban contract deploy \
  --wasm target/wasm32-unknown-unknown/release/medical_rental.wasm \
  --source <YOUR_SECRET_KEY> \
  --network testnet
```

### Usage Example
```bash
# Create a rental agreement
soroban contract invoke \
  --id <CONTRACT_ID> \
  --source <RENTER_SECRET_KEY> \
  --network testnet \
  -- \
  create_rental \
  --equipment_name "MRI Machine" \
  --renter <RENTER_ADDRESS> \
  --owner <OWNER_ADDRESS> \
  --token_amount 10000 \
  --duration_days 30
```

---

## Contributing
We welcome contributions from the community! Please feel free to submit issues, fork the repository, and create pull requests.

## License
This project is licensed under the MIT License.

## Contact
For questions or collaboration opportunities, please reach out to the development team.

---

**Building the future of medical equipment accessibility, one rental at a time.** 🏥⚡

![alt text](image.png)