// 由 tools 生成：只保留身体连通（无断腿断靴）的整身帧
pub const Z_WALK: [&[u8]; 26] = [
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14, 15], // normal
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14, 15], // cone
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14, 15], // bucket
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 14, 15], // flag
    &[0, 1, 2, 3, 7, 8, 9, 10, 11, 14, 15], // polevault
    &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 14, 15], // screendoor
    &[0, 5, 8, 9, 10, 11, 12, 13, 14, 15], // football
    &[0, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15], // ladder
    &[0], // newspaper
    &[0], // dancing
    &[0], // backupdancer
    &[0], // duckytube
    &[0], // snorkel
    &[0], // zomboni
    &[0], // bobsled
    &[0], // dolphinrider
    &[0], // jackbox
    &[0], // balloon
    &[0], // digger
    &[0], // pogo
    &[0], // yeti
    &[0], // bungee
    &[0], // catapult
    &[0], // gargantuar
    &[0], // imp
    &[0], // boss
];
