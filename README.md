# SOL Vault

![Project Banner](./assets/vault.png)

A secure Solana smart contract that implements a programmable SOL vault system, allowing users to deposit and withdraw SOL with automatic target amount management.

## 🚀 Features

- **Vault Initialization**: Create personalized SOL vaults with configurable target amounts
- **Secure Deposits**: Deposit SOL into vault PDAs with automatic balance tracking
- **Flexible Withdrawals**: Withdraw SOL from vaults using PDA signing authority
- **Auto-Withdrawal**: Automatic withdrawal when target vault amount is reached
- **PDA Security**: Uses Program Derived Addresses for secure, deterministic account management

### Verifiable addresses (Devnet)

#### NOTE - Vault adddress currently has 0 balance, refer the tests for more context.

- Vault Address: [5hvm9t71H2YjGpUkNKiu474E9Yk5eguudwbXQpPNhm8C](https://explorer.solana.com/address/5hvm9t71H2YjGpUkNKiu474E9Yk5eguudwbXQpPNhm8C?cluster=devnet)
- Vault State Address: [J442izCkh3Y5LSMy8vW9A852YbuvQaXWCb7qNWymby75](https://explorer.solana.com/address/J442izCkh3Y5LSMy8vW9A852YbuvQaXWCb7qNWymby75?cluster=devnet)

### Program Instructions

1. **`initialize_vault`**: Creates vault PDAs and sets target amount
2. **`deposit_sol`**: Transfers SOL from user to vault PDA
3. **`withdraw_sol`**: Transfers SOL from vault PDA to user wallet

## 📋 Prerequisites

- **Rust**: `1.70.0` or later
- **Anchor**: `0.32.1` or later
- **Solana CLI**: `1.18.0` or later
- **Node.js**: `18.0.0` or later
- **Yarn**: Latest stable version

## 🔧 Installation

1. **Clone the repository**
   ```bash
   git clone https://github.com/kabir-fx/SOL-Vault.git
   cd SOL-Vault
   ```

2. **Install dependencies**
   ```bash
   yarn install
   ```

3. **Build the program**
   ```bash
   anchor build
   ```

4. **Test the smart contract**
   ```bash
   anchor test --provider.cluster devnet
   ```

![Test Banner](./assets/tests.png)

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 🔗 Links
- [Anchor Framework](https://www.anchor-lang.com/)
- [Solana Documentation](https://docs.solana.com/)

---

