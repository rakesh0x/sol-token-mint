import { PublicKey } from "@solana/web3.js";

const publicKey = new PublicKey("EMyNKg4bD1J5Gfaf79meEDNa1G3fHfSGPkQ2oNYmNpu")

const [ pda, bump ] = await PublicKey.findProgramAddressSync(
    [wallet.publicKey.toBuffer(), "hirakesh"],
    program.programId 
) 