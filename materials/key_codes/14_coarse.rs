// src/app/calculate/sparse_km.rs  L196-L208  c1cdd99
        let wide = g.p * g.l as i64 <= 160;
        // Custom targets have full colour weights everywhere. On large grids,
        // repeat coarse bidding after adding edges, before fine price changes.
        let coarse = !wide && g.l >= 160 && g.w.iter().all(|&w| w == 255);
        let scales: &[i64] = if wide {
            &[4194304, 2097152, 1048576, 524288, 262144, 131072, 65536, 32768, 16384, 8192,
              4096, 2048, 1024, 512, 256, 128, 64, 32, 16, 8, 4, 2, 1, 0]
        } else if coarse {
            &[4194304, 2097152, 1048576, 524288, 262144, 131072, 131072, 65536, 65536,
              32768, 32768, 16384, 8192, 4096, 2048, 1024, 256, 64, 16, 4, 1, 0]
        } else {
            &[1048576, 524288, 262144, 131072, 65536, 32768, 16384, 8192, 4096, 1024, 256, 64, 16, 4, 1, 0]
        };
