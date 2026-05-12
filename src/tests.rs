#[cfg(test)]
mod tests {
    use crate::{Empresa, Funcionario};
    // Enumerar testes de criação da Empresa

    // Criação da empresa W
    #[test]
    fn test_criacao_empresa() {
        let empresa = Empresa { nome: "W".to_string(), funcionarios: Vec::new() };
        assert_eq!(empresa.nome, "W");
    }

    // Enumerar testes de criação de Funcionário e Inclusão na empresa

    // Inclusão de funcionário na empresa
    #[test]
    fn test_inclusao_funcionario_emprese() {
        let jose = Funcionario { nome: "Jose".to_string() };

        let mut empresa = Empresa { nome: "W".to_string(), funcionarios: Vec::new() };

        empresa.adicionar_funcionarios(vec![jose]);

        assert_eq!(empresa.funcionarios.len(), 1);
    }
}