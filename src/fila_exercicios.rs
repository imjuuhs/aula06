use std::collections::VecDeque;

pub fn executar() {
    println!("exercicio 10:");
    ex10_fila_banco();

    println!("\nexercicio 11:");
    ex11_impressora_compartilhada();

    println!("\nexercicio 12:");
    ex12_buffer_mensagens();

    println!("\nexercicio 13:");
    ex13_fila_prioridade_manual();
}

// exercicio 10
pub fn ex10_fila_banco() {
    // para simplificar, usei tempos fixos em vez de aleatorios
    let chegadas = vec![0, 2, 4, 6, 8];
    let tempo_atendimento = 3;

    let mut fila: VecDeque<i32> = VecDeque::new();
    let mut tempo_atual = 0;
    let mut indice_chegada = 0;
    let mut soma_espera = 0;
    let mut total_clientes = 0;

    while indice_chegada < chegadas.len() || !fila.is_empty() {
        while indice_chegada < chegadas.len() && chegadas[indice_chegada] <= tempo_atual {
            fila.push_back(chegadas[indice_chegada]);
            indice_chegada += 1;
        }

        if let Some(chegada_cliente) = fila.pop_front() {
            let espera = tempo_atual - chegada_cliente;
            soma_espera += espera;
            total_clientes += 1;

            println!(
                "cliente atendido no tempo {} com espera de {}",
                tempo_atual, espera
            );

            tempo_atual += tempo_atendimento;
        } else {
            tempo_atual += 1;
        }
    }

    let media = soma_espera as f64 / total_clientes as f64;

    // complexidade: o(n), cada cliente entra e sai uma vez da fila
    println!("tempo medio de espera: {:.2}", media);
}

// exercicio 11
pub fn ex11_impressora_compartilhada() {
    let mut fila: VecDeque<(String, i32)> = VecDeque::new();

    fila.push_back((String::from("trabalho_a.pdf"), 5));
    fila.push_back((String::from("trabalho_b.pdf"), 2));
    fila.push_back((String::from("trabalho_c.pdf"), 8));

    while let Some((nome, paginas)) = fila.pop_front() {
        println!("imprimindo {} com {} paginas", nome, paginas);
    }

    // complexidade: o(n), cada trabalho e processado uma vez
}

// exercicio 12
pub fn ex12_buffer_mensagens() {
    let mut buffer = FilaCircular::new(3);

    buffer.enqueue(String::from("mensagem 1"));
    buffer.enqueue(String::from("mensagem 2"));
    buffer.enqueue(String::from("mensagem 3"));

    println!("buffer antes de encher: {:?}", buffer.dados);

    buffer.enqueue(String::from("mensagem 4"));

    println!("buffer depois de encher: {:?}", buffer.dados);

    // usando dequeue para evitar warning
    println!("removendo: {:?}", buffer.dequeue());

    // complexidade: enqueue e dequeue sao o(1)
}

struct FilaCircular {
    dados: VecDeque<String>,
    capacidade: usize,
}

impl FilaCircular {
    fn new(capacidade: usize) -> Self {
        FilaCircular {
            dados: VecDeque::new(),
            capacidade,
        }
    }

    fn enqueue(&mut self, valor: String) {
        if self.dados.len() == self.capacidade {
            self.dados.pop_front();
        }

        self.dados.push_back(valor);
    }

    fn dequeue(&mut self) -> Option<String> {
        self.dados.pop_front()
    }
}

// exercicio 13
pub fn ex13_fila_prioridade_manual() {
    let mut fila: Vec<(String, i32, i32)> = Vec::new();
    let mut ordem_chegada = 0;

    fila.push((String::from("tarefa a"), 1, ordem_chegada));
    ordem_chegada += 1;

    fila.push((String::from("tarefa b"), 3, ordem_chegada));
    ordem_chegada += 1;

    fila.push((String::from("tarefa c"), 2, ordem_chegada));
    ordem_chegada += 1;

    fila.push((String::from("tarefa d"), 3, ordem_chegada));

    while !fila.is_empty() {
        let mut melhor_indice = 0;

        for i in 1..fila.len() {
            if fila[i].1 > fila[melhor_indice].1 {
                melhor_indice = i;
            } else if fila[i].1 == fila[melhor_indice].1 {
                if fila[i].2 < fila[melhor_indice].2 {
                    melhor_indice = i;
                }
            }
        }

        let item = fila.remove(melhor_indice);

        println!(
            "saindo: {} com prioridade {}",
            item.0, item.1
        );
    }

    // complexidade: o(n²), porque a cada remocao procura linearmente o maior
}