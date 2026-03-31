# Selyo 

Selyo is a smart contract-based platform that digitizes local government issuance. Utilizing a "Contract-as-an-Authority" model, the project uses Solidity to map resident wallet addresses to specific document metadata and timestamps. This architecture ensures data integrity and high scalability, allowing for automated expiration logic and seamless integration with third-party verification systems without the need for a centralized intermediary.

Vision: To eliminate document forgery and manual bureaucracy in local government units by using blockchain as an immutable source of truth.

Core Logic Features:

Administrative Authority: Uses Soroban’s require_auth to ensure only authorized Barangay officials can issue or revoke seals.

On-Chain Timestamps: Automatically records the exact ledger time of issuance for audit trails.

State Management: Implements persistent storage to map resident addresses to a DocumentRecord struct, ensuring data persists across ledger entries.

Deployment Details:

Network: Stellar Testnet

Contract ID: CDPMUNQILBJBCVAGGDVXBFIMGQ2TGVVUCFMG7L7OVTXQYJPVOKGPYBSU
Explorer Link: https://stellar.expert/explorer/testnet/tx/1c9fb2d66407ab2d9ab87db6f8d6d58d6866498f94c57b52b5b82d44354d35f8

![alt text](image.png)