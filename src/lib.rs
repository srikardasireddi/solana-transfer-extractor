mod pb;
use pb::contract::v1 as contract;
use substreams_solana::pb::sf::solana::type::v1 as solana;

#[substreams::handlers::map]
fn map_transfers(block: solana::Block) -> Result<contract::Transfers, substreams::errors::Error> {
    let mut transfers = Vec::new();

    for confirmed_trx in block.transactions {
        if let Some(trx) = confirmed_trx.transaction {
            let message = trx.message.unwrap();
            let accounts = message.account_keys;

            for instruction in message.instructions {
                // Program ID 0 is the System Program (handles SOL transfers)
                // Instruction Data starting with '2' is the Transfer instruction
                if instruction.program_id_index == 0 && instruction.data.get(0) == Some(&2) {
                    let from_index = instruction.accounts[0] as usize;
                    let to_index = instruction.accounts[1] as usize;
                    
                    let amount_bytes = instruction.data.get(4..12);
                    
                    if let Some(bytes) = amount_bytes {
                        transfers.push(contract::Transfer {
                            from: bs58::encode(&accounts[from_index]).into_string(),
                            to: bs58::encode(&accounts[to_index]).into_string(),
                            amount: u64::from_le_bytes(bytes.try_into().unwrap_or([0; 8])),
                        });
                    }
                }
            }
        }
    }

    Ok(contract::Transfers { transfers })
}