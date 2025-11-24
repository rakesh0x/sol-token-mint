import { PublicKey, Connection, SystemProgram, Keypair } from "@solana/web3.js"
import { Transaction } from 
const conn = new Connection("http://127.0.0.1:8899");

async function main() {
    const kp = new Keypair();
    const dataAccount = new Keypair();

    const signature = await conn.requestAirdrop(kp.publicKey, 100_000_000);

    await conn.confirmTransaction(signature);

    const balance = await conn.getBalance(kp.publicKey);
    console.log(balance);  

    const instruction = SystemProgram.createAccount({
        fromPubkey: kp.publicKey,
        newAccountPubkey: dataAccount.publicKey,
        lamports: 100_000_000,
        space: 10,
        programId: SystemProgram.programId        
    });

    const tx = new Transaction.add(instruction);
    tx.feePayer = tx.publicKey,
    tx.recentBlockhash = ( await conn.getRecentBlockhash()).blockhash
}

main();