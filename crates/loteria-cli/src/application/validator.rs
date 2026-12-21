// validator.rs — mantido por compatibilidade, lógica migrada para HeuristicPipeline no ECS
// Pode ser removido em refactor futuro

pub mod compat {
    // Arquivo de transição: a validação agora ocorre via
    // crate::domain::heuristics::HeuristicPipeline<MegaSena>
    // veja src/application/service.rs
}
