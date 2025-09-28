use midnight_core::{confidential, zk_proof, ZkProof, Confidential};

#[derive(Clone, Debug)]
pub struct TreasuryData {
    pub total_value: Confidential<u64>,
    pub holdings: Confidential<Vec<Holding>>,
}

#[derive(Clone, Debug)]
pub struct Holding {
    pub token_address: Confidential<String>,
    pub amount: Confidential<u64>,
    pub value_usd: Confidential<u64>,
}

#[derive(Clone, Debug)]
pub struct HealthScore {
    pub overall_score: ZkProof<u8>,  // 1-10
    pub concentration_risk: ZkProof<bool>,
    pub liquidity_risk: ZkProof<bool>,
    pub diversification_score: ZkProof<u8>,
}

impl TreasuryData {
    pub fn calculate_health_score(&self) -> HealthScore {
        // Calcul du risque de concentration (ZK proof)
        let concentration_risk = self.calculate_concentration_risk();
        
        // Calcul du risque de liquidité (ZK proof)  
        let liquidity_risk = self.calculate_liquidity_risk();
        
        // Score de diversification (ZK proof)
        let diversification_score = self.calculate_diversification();
        
        // Score global basé sur les métriques
        let overall_score = self.calculate_overall_score(
            &concentration_risk, 
            &liquidity_risk, 
            &diversification_score
        );

        HealthScore {
            overall_score,
            concentration_risk,
            liquidity_risk,
            diversification_score,
        }
    }

    fn calculate_concentration_risk(&self) -> ZkProof<bool> {
        // Preuve ZK: vérifie si un actif représente >40% du portfolio
        zk_proof! {
            let total = self.total_value;
            let mut max_percentage = 0;
            
            for holding in &self.holdings {
                let percentage = (holding.value_usd * 100) / total;
                if percentage > max_percentage {
                    max_percentage = percentage;
                }
            }
            
            max_percentage > 40  // Risque si >40%
        }
    }

    fn calculate_liquidity_risk(&self) -> ZkProof<bool> {
        // Preuve ZK: vérifie si les stablecoins <20% du portfolio
        zk_proof! {
            let total = self.total_value;
            let mut stablecoin_value = 0;
            
            for holding in &self.holdings {
                // Supposons que nous identifions les stablecoins par leur adresse
                if is_stablecoin(&holding.token_address) {
                    stablecoin_value += holding.value_usd;
                }
            }
            
            let stablecoin_ratio = (stablecoin_value * 100) / total;
            stablecoin_ratio < 20  // Risque si <20%
        }
    }

    fn calculate_diversification(&self) -> ZkProof<u8> {
        // Preuve ZK: score de diversification basé sur le nombre d'actifs
        zk_proof! {
            let num_holdings = self.holdings.len() as u64;
            let mut score = 0u8;
            
            if num_holdings >= 10 { score = 10 }
            else if num_holdings >= 7 { score = 8 }
            else if num_holdings >= 5 { score = 6 } 
            else if num_holdings >= 3 { score = 4 }
            else { score = 2 }
            
            score
        }
    }

    fn calculate_overall_score(
        &self, 
        concentration_risk: &ZkProof<bool>,
        liquidity_risk: &ZkProof<bool>, 
        diversification: &ZkProof<u8>
    ) -> ZkProof<u8> {
        zk_proof! {
            let mut score = 10u8;
            
            if *concentration_risk {
                score -= 3;
            }
            
            if *liquidity_risk {
                score -= 3; 
            }
            
            let div_score = *diversification;
            if div_score <= 4 {
                score -= 2;
            } else if div_score <= 6 {
                score -= 1;
            }
            
            score.max(1).min(10)  // Garantir entre 1-10
        }
    }
}

fn is_stablecoin(token_address: &Confidential<String>) -> bool {
    // Liste des adresses de stablecoins connues (USDC, USDT, DAI, etc.)
    let stablecoins = vec![
        "0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48", // USDC
        "0xdAC17F958D2ee523a2206206994597C13D831ec7", // USDT  
        "0x6B175474E89094C44Da98b954EedeAC495271d0F", // DAI
    ];
    
    stablecoins.contains(&token_address.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_score_calculation() {
        let data = TreasuryData {
            total_value: Confidential::new(1000000),
            holdings: Confidential::new(vec![
                Holding {
                    token_address: Confidential::new("0xToken1".to_string()),
                    amount: Confidential::new(1000),
                    value_usd: Confidential::new(600000), // 60% - risque concentration
                },
                Holding {
                    token_address: Confidential::new("0xA0b86991c6218b36c1d19D4a2e9Eb0cE3606eB48".to_string()), // USDC
                    amount: Confidential::new(50000),
                    value_usd: Confidential::new(50000), // 5% - risque liquidité
                }
            ]),
        };

        let score = data.calculate_health_score();
        // Le score devrait être bas à cause des deux risques
        assert!(score.overall_score.verify().value() < 5);
    }
}