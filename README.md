# Solana Token Vault

![Project Banner](./assets/vault.png)

A secure Solana smart contract that implements a programmable token vault system, allowing users to deposit and withdraw any SPL token with automatic target amount management.

## 🚀 Features

- **Vault Initialization**: Create personalized token vaults for any SPL token with configurable target amounts
- **Secure Deposits**: Deposit tokens into vault associated token accounts with automatic balance tracking
- **Flexible Withdrawals**: Withdraw tokens from vaults using PDA signing authority
- **Auto-Withdrawal**: Automatic withdrawal when target vault amount is reached
- **Multi-Token Support**: Works with any SPL token including SOL (wrapped)
- **PDA Security**: Uses Program Derived Addresses for secure, deterministic account management

### Verifiable addresses (Devnet)

- Vault Address: [2edPKQcwc7ysGP7xP5EvhRcrBfGpg3WUfftvXXrm6Sxz](https://explorer.solana.com/address/2edPKQcwc7ysGP7xP5EvhRcrBfGpg3WUfftvXXrm6Sxz?cluster=devnet)
- Vault State Address: [DWeJiiaUEdkn1YcYueu1VjgjDmoc7CxUa4qPsEr7MucX](https://explorer.solana.com/address/DWeJiiaUEdkn1YcYueu1VjgjDmoc7CxUa4qPsEr7MucX?cluster=devnet)

### Program Instructions

1. **`initialize_vault`**: Creates vault state PDA and associated token account, sets target token amount
2. **`save_tokens`**: Transfers tokens from user to vault associated token account
3. **`withdraw_tokens`**: Transfers tokens from vault associated token account to user wallet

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
   npm install
   ```

3. **Build the program**
   ```bash
   anchor build
   ```

4. **Test the smart contract**
   ```bash
   anchor test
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

