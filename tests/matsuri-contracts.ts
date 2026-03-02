import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { MatsuriReferral } from "../target/types/matsuri_referral";
import { MatsuriWorship } from "../target/types/matsuri_worship";
import {
  Keypair,
  SystemProgram,
  PublicKey,
  LAMPORTS_PER_SOL,
} from "@solana/web3.js";
import {
  TOKEN_PROGRAM_ID,
  createMint,
  createAccount,
  mintTo,
  getAccount,
} from "@solana/spl-token";
import { assert } from "chai";

// ============================================================================
// En-Mining Protocol E2E Tests
// ============================================================================

describe("En-Mining Protocol", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  
  const referralProgram = anchor.workspace.MatsuriReferral as Program<MatsuriReferral>;
  
  const authority = provider.wallet as anchor.Wallet;
  let rewardMint: PublicKey;
  let rewardVault: PublicKey;
  
  const user1 = Keypair.generate();
  const user2 = Keypair.generate();

  // PDA seeds
  const EN_CONFIG_SEED = Buffer.from("en_config");
  const EN_PROFILE_SEED = Buffer.from("en_profile");
  const EN_VAULT_SEED = Buffer.from("en_vault");

  const findConfigPda = () => PublicKey.findProgramAddressSync(
    [EN_CONFIG_SEED], referralProgram.programId
  );
  const findProfilePda = (owner: PublicKey) => PublicKey.findProgramAddressSync(
    [EN_PROFILE_SEED, owner.toBuffer()], referralProgram.programId
  );
  const findVaultPda = () => PublicKey.findProgramAddressSync(
    [EN_VAULT_SEED], referralProgram.programId
  );

  before(async () => {
    // Airdrop SOL to test users
    const conn = provider.connection;
    for (const kp of [user1, user2]) {
      const sig = await conn.requestAirdrop(kp.publicKey, 2 * LAMPORTS_PER_SOL);
      await conn.confirmTransaction(sig);
    }
    
    // Create reward token mint
    rewardMint = await createMint(
      conn,
      (authority as any).payer,
      authority.publicKey,
      null,
      9, // 9 decimals (same as SOL)
    );

    console.log("✅ Setup: Mint =", rewardMint.toBase58());
  });

  // ─── Test 1: Initialize En-Mining Config ───

  it("Initializes the En-Mining protocol", async () => {
    const [configPda] = findConfigPda();
    const [vaultPda] = findVaultPda();
    const distributionProgram = Keypair.generate().publicKey;

    const tx = await referralProgram.methods
      .initialize(
        new anchor.BN(30 * 24 * 3600), // 30 days season
        distributionProgram,
      )
      .accounts({
        authority: authority.publicKey,
        config: configPda,
        rewardMint,
        rewardVault: vaultPda,
        tokenProgram: TOKEN_PROGRAM_ID,
        systemProgram: SystemProgram.programId,
        rent: anchor.web3.SYSVAR_RENT_PUBKEY,
      })
      .rpc();

    console.log("✅ Initialize tx:", tx);

    // Verify config state
    const config = await referralProgram.account.enConfig.fetch(configPda);
    assert.ok(config.authority.equals(authority.publicKey), "Authority should match");
    assert.equal(config.isPaused, false, "Should not be paused");
    assert.equal(config.totalProfiles.toNumber(), 0, "No profiles yet");
  });

  // ─── Test 2: Register Profile ───

  it("User1 registers a profile", async () => {
    const [configPda] = findConfigPda();
    const [profilePda] = findProfilePda(user1.publicKey);

    const tx = await referralProgram.methods
      .registerProfile()
      .accounts({
        owner: user1.publicKey,
        config: configPda,
        profile: profilePda,
        systemProgram: SystemProgram.programId,
      })
      .signers([user1])
      .rpc();

    console.log("✅ Register Profile tx:", tx);

    const profile = await referralProgram.account.enProfile.fetch(profilePda);
    assert.ok(profile.owner.equals(user1.publicKey), "Owner should match");
    assert.equal(profile.directReferrals, 0, "No referrals yet");
    assert.equal(profile.isVerified, false, "Not verified yet");
  });

  // ─── Test 3: Register User2 with Referral ───

  it("User2 registers with User1 as referrer", async () => {
    const [configPda] = findConfigPda();
    const [referrerProfilePda] = findProfilePda(user1.publicKey);
    const [refereeProfilePda] = findProfilePda(user2.publicKey);
    
    // First register user2's profile
    await referralProgram.methods
      .registerProfile()
      .accounts({
        owner: user2.publicKey,
        config: configPda,
        profile: refereeProfilePda,
        systemProgram: SystemProgram.programId,
      })
      .signers([user2])
      .rpc();

    // Then register referral
    const referralCode = Buffer.alloc(8);
    referralCode.write("REF001", "utf-8");

    const tx = await referralProgram.methods
      .registerReferral(Array.from(referralCode))
      .accounts({
        referee: user2.publicKey,
        config: configPda,
        referrerProfile: referrerProfilePda,
        refereeProfile: refereeProfilePda,
      })
      .signers([user2])
      .rpc();

    console.log("✅ Register Referral tx:", tx);

    // Verify referrer got +1 referral
    const referrer = await referralProgram.account.enProfile.fetch(referrerProfilePda);
    assert.equal(referrer.directReferrals, 1, "User1 should have 1 referral");

    // Verify referee has referrer set
    const referee = await referralProgram.account.enProfile.fetch(refereeProfilePda);
    assert.ok(referee.referrer !== null, "Referrer should be set");
  });

  // ─── Test 4: Admin Verifies User ───

  it("Admin sets User1 as verified", async () => {
    const [configPda] = findConfigPda();
    const [profilePda] = findProfilePda(user1.publicKey);

    const tx = await referralProgram.methods
      .setVerified(true)
      .accounts({
        authority: authority.publicKey,
        config: configPda,
        profile: profilePda,
      })
      .rpc();

    console.log("✅ Set Verified tx:", tx);

    const profile = await referralProgram.account.enProfile.fetch(profilePda);
    assert.equal(profile.isVerified, true, "Should be verified");
  });

  // ─── Test 5: Pause/Unpause ───

  it("Admin can pause and unpause", async () => {
    const [configPda] = findConfigPda();

    await referralProgram.methods.pause()
      .accounts({ authority: authority.publicKey, config: configPda })
      .rpc();

    let config = await referralProgram.account.enConfig.fetch(configPda);
    assert.equal(config.isPaused, true, "Should be paused");

    await referralProgram.methods.unpause()
      .accounts({ authority: authority.publicKey, config: configPda })
      .rpc();

    config = await referralProgram.account.enConfig.fetch(configPda);
    assert.equal(config.isPaused, false, "Should be unpaused");

    console.log("✅ Pause/Unpause working");
  });
});

// ============================================================================
// Worship Routing Engine E2E Tests
// ============================================================================

describe("Worship Routing Engine", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  
  const worshipProgram = anchor.workspace.MatsuriWorship as Program<MatsuriWorship>;
  
  const authority = provider.wallet as anchor.Wallet;
  let rewardMint: PublicKey;
  
  const visitor1 = Keypair.generate();
  const visitor2 = Keypair.generate();

  // PDA seeds
  const WORSHIP_CONFIG_SEED = Buffer.from("worship_config");
  const SACRED_SITE_SEED = Buffer.from("sacred_site");
  const DAILY_SITE_STATE_SEED = Buffer.from("daily_site_state");
  const VISIT_RECORD_SEED = Buffer.from("visit_record");
  const PILGRIM_SEED = Buffer.from("pilgrim");

  const findConfigPda = () => PublicKey.findProgramAddressSync(
    [WORSHIP_CONFIG_SEED], worshipProgram.programId
  );
  const findSitePda = (siteId: number) => {
    const buf = Buffer.alloc(8);
    buf.writeBigUInt64LE(BigInt(siteId));
    return PublicKey.findProgramAddressSync(
      [SACRED_SITE_SEED, buf], worshipProgram.programId
    );
  };
  const findDailyPda = (siteId: number, epochDay: number) => {
    const siteBuf = Buffer.alloc(8);
    siteBuf.writeBigUInt64LE(BigInt(siteId));
    const dayBuf = Buffer.alloc(4);
    dayBuf.writeUInt32LE(epochDay);
    return PublicKey.findProgramAddressSync(
      [DAILY_SITE_STATE_SEED, siteBuf, dayBuf], worshipProgram.programId
    );
  };
  const findVisitPda = (visitor: PublicKey, siteId: number, epochDay: number) => {
    const siteBuf = Buffer.alloc(8);
    siteBuf.writeBigUInt64LE(BigInt(siteId));
    const dayBuf = Buffer.alloc(4);
    dayBuf.writeUInt32LE(epochDay);
    return PublicKey.findProgramAddressSync(
      [VISIT_RECORD_SEED, visitor.toBuffer(), siteBuf, dayBuf], worshipProgram.programId
    );
  };
  const findPilgrimPda = (visitor: PublicKey) => PublicKey.findProgramAddressSync(
    [PILGRIM_SEED, visitor.toBuffer()], worshipProgram.programId
  );

  before(async () => {
    const conn = provider.connection;
    for (const kp of [visitor1, visitor2]) {
      const sig = await conn.requestAirdrop(kp.publicKey, 2 * LAMPORTS_PER_SOL);
      await conn.confirmTransaction(sig);
    }
    
    rewardMint = await createMint(
      conn,
      (authority as any).payer,
      authority.publicKey,
      null,
      9,
    );
    console.log("✅ Worship Setup: Mint =", rewardMint.toBase58());
  });

  // ─── Test 1: Initialize ───

  it("Initializes the Worship Routing Engine", async () => {
    const [configPda] = findConfigPda();

    const tx = await worshipProgram.methods
      .initialize(
        [500, 1500, 3000, 3500, 1500], // omikuji probabilities
      )
      .accounts({
        authority: authority.publicKey,
        config: configPda,
        rewardMint,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("✅ Worship Initialize tx:", tx);

    const config = await worshipProgram.account.worshipConfig.fetch(configPda);
    assert.ok(config.authority.equals(authority.publicKey));
    assert.equal(config.isPaused, false);
    assert.equal(config.totalSites, 0);
  });

  // ─── Test 2: Register Sacred Site ───

  it("Registers a sacred site (Fushimi Inari - Tier 0)", async () => {
    const [configPda] = findConfigPda();
    const siteId = 1;
    const [sitePda] = findSitePda(siteId);

    const tx = await worshipProgram.methods
      .registerSite(
        new anchor.BN(siteId),
        "伏見稲荷大社",
        "Fushimi Inari Taisha",
        34_9671, // lat * 10000 (34.9671)
        135_7727, // lng * 10000 (135.7727)
        0, // regional_tier: Major
        new anchor.BN(1_000_000_000), // daily_pool: 1B lamports = 1 MTC
        10_000, // dynamic_multiplier: 1.0x
      )
      .accounts({
        authority: authority.publicKey,
        config: configPda,
        sacredSite: sitePda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("✅ Register Site tx:", tx);

    const site = await worshipProgram.account.sacredSite.fetch(sitePda);
    assert.equal(site.siteId.toNumber(), siteId);
    assert.equal(site.regionalTier, 0);
    assert.equal(site.dynamicMultiplier, 10_000);
    assert.equal(site.isActive, true);
  });

  // ─── Test 3: Register Hidden Gem Site ───

  it("Registers a hidden gem site (Tier 3)", async () => {
    const [configPda] = findConfigPda();
    const siteId = 2;
    const [sitePda] = findSitePda(siteId);

    const tx = await worshipProgram.methods
      .registerSite(
        new anchor.BN(siteId),
        "奥の院",
        "Okunoin",
        34_2132,
        135_6021,
        3, // regional_tier: Hidden
        new anchor.BN(500_000_000), // 0.5 MTC daily
        50_000, // 5.0x multiplier (frontier)
      )
      .accounts({
        authority: authority.publicKey,
        config: configPda,
        sacredSite: sitePda,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("✅ Hidden Gem registered: Tier 3, ×5.0 multiplier");

    const config = await worshipProgram.account.worshipConfig.fetch(configPda);
    assert.equal(config.totalSites, 2, "Should have 2 sites");
  });

  // ─── Test 4: Update Dynamic Multiplier ───

  it("Admin updates multiplier (over-tourism routing)", async () => {
    const [configPda] = findConfigPda();
    const siteId = 1;
    const [sitePda] = findSitePda(siteId);

    // Reduce Fushimi Inari to 0.5x (crowded)
    const tx = await worshipProgram.methods
      .updateMultiplier(5_000) // 0.5x
      .accounts({
        authority: authority.publicKey,
        config: configPda,
        sacredSite: sitePda,
      })
      .rpc();

    console.log("✅ Multiplier updated: Fushimi Inari → ×0.5");

    const site = await worshipProgram.account.sacredSite.fetch(sitePda);
    assert.equal(site.dynamicMultiplier, 5_000, "Should be 0.5x");
  });

  // ─── Test 5: Pause/Unpause ───

  it("Admin can pause and unpause worship", async () => {
    const [configPda] = findConfigPda();

    await worshipProgram.methods.pause()
      .accounts({ authority: authority.publicKey, config: configPda })
      .rpc();

    let config = await worshipProgram.account.worshipConfig.fetch(configPda);
    assert.equal(config.isPaused, true);

    await worshipProgram.methods.unpause()
      .accounts({ authority: authority.publicKey, config: configPda })
      .rpc();

    config = await worshipProgram.account.worshipConfig.fetch(configPda);
    assert.equal(config.isPaused, false);

    console.log("✅ Worship Pause/Unpause working");
  });
});
