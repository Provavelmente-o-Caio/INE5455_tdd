#[cfg(test)]
mod tests {
    // Enumerar testes de criação da Empresa

    use crate::Empresa;

    // Criação da empresa W
    #[test]
    fn test_criacao_empresa() {
        let empresa = Empresa { nome: "W".to_string() };
    }
}