#[cfg(test)]
mod tests {
    use crate::{Empresa, Funcionario, Projeto};
    // Enumerar testes de criação da Empresa

    // 1. Criação da empresa W
    #[test]
    fn test_criacao_empresa() {
        let empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };
        assert_eq!(empresa.nome, "W");
    }

    // Enumerar testes de criação de Funcionário e Inclusão na empresa

    // 2. Inclusão de funcionário na empresa
    #[test]
    fn test_inclusao_funcionario_emprese() {
        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);

        assert_eq!(empresa.get_funcionario(1).nome, "Jose");
    }

    // Enumerar testes de criação de projeto e inclusão na empresa

    // 3. Inclusão de projeto na empresa
    #[test]
    fn test_inclusao_projeto_empresa() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Secreto".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);

        assert_eq!(empresa.get_projeto(1).nome, "Projeto Secreto");
    }

    // 4. Inclusão do funcionário da empresa em um projeto
    #[test]
    fn test_inclusao_funcionario_projeto() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Secreto".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };
        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![jose]);

        // Adicionando funcionário ao projeto
        empresa.adicionar_funcionario_em_projeto(1, 1);

        assert_eq!(empresa.alocacoes, vec![(1, 1)]);
    }

    // 5. Cada funcionário pode trabalhar em vários projetos simultaneamente
    #[test]
    fn test_funcionario_trabalha_em_varios_projetos() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto_secreto = Projeto {
            nome: "Projeto Secreto".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };
        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 2,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_projetos(vec![projeto_secreto, projeto_normal]);

        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_funcionario_em_projeto(1, 2);

        assert_eq!(empresa.listar_projetos_de_funcionario(1), vec![1, 2]);
    }

    // 6. cada projeto pode ter vários funcionários
    #[test]
    fn test_projeto_tem_varios_funcionarios() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };
        let maria = Funcionario {
            nome: "Maria".to_string(),
            id: 2,
            ocorrencias_id: Vec::new(),
        };

        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose, maria]);
        empresa.adicionar_projetos(vec![projeto_normal]);

        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_funcionario_em_projeto(2, 1);

        assert_eq!(empresa.listar_funcionarios_de_projeto(1), vec![1, 2]);
    }

    // Incluir testes de caminhos "felizes" e "não felizes".

    // 7. Adicionar funcionario mesmo id
    #[test]
    #[should_panic(expected = "Funcionário com id 1 já existe")]
    fn test_adicionar_funcionario_mesmo_id() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let maria = Funcionario {
            nome: "Maria".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose, maria]);
    }

    // 8. Adicionar projeto mesmo id
    #[test]
    #[should_panic(expected = "Projeto com id 1 já existe")]
    fn test_adicionar_projeto_mesmo_id() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };
        let projeto_normal_duplicado = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto_normal, projeto_normal_duplicado]);
    }

    // 9. Adicionar funcionario fora da empresa em projeto
    #[test]
    #[should_panic(expected = "Funcionário 1 não existe")]
    fn test_adicionar_funcionario_fora_da_empresa_em_projeto() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto_normal]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
    }

    // 10. Adicionar projeto fora da empresa em funcionario
    #[test]
    #[should_panic(expected = "Projeto 1 não existe")]
    fn test_adicionar_projeto_fora_da_empresa_em_funcionario() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
    }

    // 11. Adicionar funcionario repetido em projeto
    #[test]
    #[should_panic(expected = "Funcionário 1 já está no projeto")]
    fn test_adicionar_funcionario_repetido_em_projeto() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };
        let projeto_normal = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_projetos(vec![projeto_normal]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_funcionario_em_projeto(1, 1);
    }

    // 12. Adicionar ocorrencia ao projeto
    #[test]
    fn test_adicionar_ocorrencia_ao_projeto() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let mut projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        let funcionario = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![funcionario]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.get_projeto(1).adicionar_ocorrencia(
            1,
            1,
            "Aberta",
            "Tarefa",
            "Alta",
            "Primeiro teste ocorrencia",
        );
    }

    // 13. Adicionar mais de 10 ocorrencias ao projeto com mesmo funcionario
    #[test]
    #[should_panic(expected = "Funcionário com muitas ocorrencias associadas")]
    fn test_adicionar_funcionario_com_mais_de_10_ocorrencias() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let mut projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        let funcionario = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![funcionario]);
        empresa.adicionar_funcionario_em_projeto(1, 1);

        for i in 0..11 {
            empresa.adicionar_ocorrencia(i, 1, 1, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia")
        }
    }

    // 19. Adicionar mais de 10 ocorrencias ao projeto com mesmo funcionario, 9 fechadas
    #[test]
    fn test_adicionar_funcionario_com_mais_de_10_ocorrencias_9_fechadas() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionario_em_projeto(1, 1);

        for i in 0..11 {
            empresa.adicionar_ocorrencia(
                i,
                1,
                1,
                "Fechada",
                "Tarefa",
                "Alta",
                "Teste de ocorrencia",
            )
        }

        empresa.adicionar_ocorrencia(12, 1, 1, "Aberta", "Tarefa", "Baixa", "Teste de ocorrencia");
    }

    // 14. cada ocorrencia tem funcionario responsavel no mesmo projeto
    #[test]
    #[should_panic(expected = "Funcionário não está no projeto")]
    fn test_ocorrencia_tem_funcionario_responsavel_no_mesmo_projeto() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        let projeto_diferente = Projeto {
            nome: "Projeto Diferente".to_string(),
            id: 2,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_projetos(vec![projeto, projeto_diferente]);
        empresa.adicionar_funcionario_em_projeto(1, 1);

        empresa.adicionar_ocorrencia(1, 1, 2, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia")
    }

    // 15. Verificar se a ocorrencia está aberta na hora de modificar o responsavel
    #[test]
    #[should_panic(expected = "A ocorrência precisa estar aberta para trocar o responsável")]
    fn test_ocorrencia_nao_aberta_nao_pode_mudar_responsavel() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let maria = Funcionario {
            nome: "Maria".to_string(),
            id: 2,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose, maria]);
        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_funcionario_em_projeto(2, 1);

        empresa.adicionar_ocorrencia(1, 1, 1, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia");
        empresa.get_projeto(1).fechar_ocorrencia(1);
        empresa.get_projeto(1).trocar_responsavel_ocorrencia(1, 2);
    }

    // 20. Modificar responsavel -> Caminho feliz :)
    #[test]
    fn test_modificar_responsavel_ocorrencia() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let maria = Funcionario {
            nome: "Maria".to_string(),
            id: 2,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose, maria]);
        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_funcionario_em_projeto(2, 1);

        empresa.adicionar_ocorrencia(1, 1, 1, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia");
        empresa.get_projeto(1).trocar_responsavel_ocorrencia(1, 2);
    }

    // 16. Modificando prioridade de uma ocorrencia
    #[test]
    #[should_panic(expected = "A ocorrência precisa estar aberta para trocar a prioridade")]
    fn test_modificar_prioridade_ocorrencia() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionario_em_projeto(1, 1);

        empresa.adicionar_ocorrencia(1, 1, 1, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia");
        empresa.get_projeto(1).fechar_ocorrencia(1);
        empresa
            .get_projeto(1)
            .trocar_prioridade_ocorrencia(1, "Baixa");
    }

    // 21. Modificando prioridade de uma ocorrencia -> Caminho feliz :)
    #[test]
    fn test_modificar_prioridade_ocorrencia_feliz() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionario_em_projeto(1, 1);

        empresa.adicionar_ocorrencia(1, 1, 1, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia");
        empresa
            .get_projeto(1)
            .trocar_prioridade_ocorrencia(1, "Baixa");
    }

    // 17. Criacao de uma ocorrencia em projeto inexistente
    #[test]
    #[should_panic(expected = "Projeto 1 não existe")]
    fn test_criacao_ocorrencia_em_projeto_inexistente() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_ocorrencia(1, 1, 1, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia");
    }

    // 18. Conclusao de uma ocorrencia ja fechada
    #[test]
    #[should_panic(expected = "A ocorrência precisa estar aberta para ser fechada")]
    fn test_conclusao_ocorrencia_ja_fechada() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_funcionario_em_projeto(1, 1);

        empresa.adicionar_ocorrencia(1, 1, 1, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia");
        empresa.get_projeto(1).fechar_ocorrencia(1);
        empresa.get_projeto(1).fechar_ocorrencia(1);
    }

    // 22. Adicionar ocorrencia com mesmo id
    #[test]
    #[should_panic(expected = "Ocorrências devem ter ids únicos")]
    fn test_adicionar_ocorrencia_com_mesmo_id() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_ocorrencia(1, 1, 1, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia");
        empresa.adicionar_ocorrencia(1, 1, 1, "Aberta", "Tarefa", "Alta", "Teste de ocorrencia");
    }

    // 23. Adicionar ocorrencia com estado errado
    #[test]
    #[should_panic(expected = "Entrada inválida")]
    fn test_adicionar_ocorrencia_com_estado_errado() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_ocorrencia(1, 1, 1, "Pendente", "Tarefa", "Alta", "Teste de ocorrencia");
    }

    // 24. Adicionar ocorrencia com tipo errado
    #[test]
    #[should_panic(expected = "Entrada inválida")]
    fn test_adicionar_ocorrencia_com_tipo_errado() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_ocorrencia(
            1,
            1,
            1,
            "Aberta",
            "Matar tempo",
            "Alta",
            "Teste de ocorrencia",
        );
    }

    // 25. Adicionar ocorrencia com prioridade errada
    #[test]
    #[should_panic(expected = "Entrada inválida")]
    fn test_adicionar_ocorrencia_com_prioridade_errada() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_ocorrencia(
            1,
            1,
            1,
            "Aberta",
            "Bug",
            "Super Alta",
            "Teste de ocorrencia",
        );
    }

    // 26. Adicionar ocorrencia sem resumo
    #[test]
    #[should_panic(expected = "Entrada inválida")]
    fn test_adicionar_ocorrencia_sem_resumo() {
        let mut empresa = Empresa {
            nome: "W".to_string(),
            funcionarios: Vec::new(),
            projetos: Vec::new(),
            alocacoes: Vec::new(),
        };

        let jose = Funcionario {
            nome: "Jose".to_string(),
            id: 1,
            ocorrencias_id: Vec::new(),
        };

        let projeto = Projeto {
            nome: "Projeto Normal".to_string(),
            id: 1,
            ocorrencias: Vec::new(),
        };

        empresa.adicionar_projetos(vec![projeto]);
        empresa.adicionar_funcionarios(vec![jose]);
        empresa.adicionar_funcionario_em_projeto(1, 1);
        empresa.adicionar_ocorrencia(1, 1, 1, "Aberta", "Bug", "Alta", "");
    }
}
