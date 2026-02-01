use anchor_lang::prelude::*;
// 添加了#[derive(InitSpace)]宏，这样我们就不需要手动计算这个结构的租金
// #[derive(InitSpace)]
// #[account(discriminator = 1)]
// pub struct Escrow {
//     // seed：在种子派生过程中使用的随机数，因此一个创建者可以使用相同的代币对打开多个托管账户；存储在链上，以便我们始终可以重新派生 PDA。
//     pub seed: u64,
//     // maker：创建托管账户的钱包；需要用于退款和接收付款。
//     pub maker: Pubkey,
//     // mint_a 和 mint_b：交换中“给出”和“获取”两侧的 SPL 铸币地址。
//     pub mint_a: Pubkey,
//     pub mint_b: Pubkey,
//     // receive：创建者希望获得的代币 B 的数量。（金库的余额本身显示了存入的代币 A 的数量，因此我们不存储该信息。）
//     pub receive: u64,
//     // bump：缓存的 bump 字节；动态派生它会消耗计算资源，因此我们将其保存一次。
//     pub bump: u8,
// }
// // 我们可以加入更多信息，但额外的字节意味着额外的租金。仅存储必要内容可以保持存款成本低，同时仍然让程序执行所需的每一条规则。

// PDA 种子常量与托管账户状态。
pub const ESCROW_SEED: &[u8] = b"escrow"; // 用于派生 escrow PDA 的静态种子。
                                          // Escrow 账户数据结构。 // 账户结构体章节标题。
#[derive(InitSpace)] // 自动计算账户大小用于租金豁免。
#[account(discriminator = 1)] // 使用自定义账户鉴别器值 1。
pub struct Escrow {
    // Escrow 链上状态开始。
    pub seed: u64,      // 随机种子，允许同一 maker 多次创建托管。
    pub maker: Pubkey,  // 创建托管的 maker 公钥。
    pub mint_a: Pubkey, // maker 提供的 Token A 的 Mint。
    pub mint_b: Pubkey, // maker 期望获得的 Token B 的 Mint。
    pub receive: u64,   // maker 期望接收的 Token B 数量。
    pub bump: u8,       // PDA bump，用于派生 escrow 地址。
} // Escrow 结构体结束
