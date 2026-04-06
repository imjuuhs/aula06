use std::collections::VecDeque;
use std::time::Instant;

pub fn executar() {
    println!("exercicio 17:");
    ex17_comparacao_desempenho();

    println!("\nexercicio 18:");
    ex18_quando_usar_tad();

    println!("\nexercicio 19:");
    ex19_processar_em_lotes();

    println!("\nexercicio 20:");
    ex20_round_robin();
}

// exercicio 17
pub fn ex17_comparacao_desempenho() {
    let quantidade = 10000;

    let inicio_vec = Instant::now();
    let mut fila_vec: Vec<i32> = Vec::new();

    for i in 0..quantidade {
        fila_vec.push(i);
    }

    while !fila_vec.is_empty() {
        fila_vec.remove(0);
    }

    let tempo_vec = inicio_vec.elapsed();

    let inicio_vecdeque = Instant::now();
    let mut fila_vecdeque: VecDeque<i32> = VecDeque::new();

    for i in 0..quantidade {
        fila_vecdeque.push_back(i);
    }

    while !fila_vecdeque.is_empty() {
        fila_vecdeque.pop_front();
    }

    let tempo_vecdeque = inicio_vecdeque.elapsed();

    let inicio_circular = Instant::now();
    let mut fila_circular = FilaCircularNumerica::new(quantidade as usize);

    for i in 0..quantidade {
        fila_circular.enqueue(i);
    }

    while !fila_circular.is_empty() {
        fila_circular.dequeue();
    }

    let tempo_circular = inicio_circular.elapsed();

    println!("tempo fila vec ingenua: {:?}", tempo_vec);
    println!("tempo fila vecdeque: {:?}", tempo_vecdeque);
    println!("tempo fila circular: {:?}", tempo_circular);

    // complexidade:
    // vec ingenua: enqueue o(1), dequeue o(n)
    // vecdeque: enqueue o(1), dequeue o(1)
    // fila circular: enqueue o(1), dequeue o(1)
}

// exercicio 18
pub fn ex18_quando_usar_tad() {
    println!("a) ctrl+z de um editor -> pilha");
    println!("motivo: a ultima acao feita e a primeira a ser desfeita");

    println!("\nb) processar pedidos de um restaurante em ordem -> fila");
    println!("motivo: o primeiro pedido que entra deve ser o primeiro a sair");

    println!("\nc) verificar se um arquivo html tem tags bem formadas -> pilha");
    println!("motivo: a ultima tag aberta deve ser a primeira a ser fechada");

    println!("\nd) navegar nos arquivos de um diretorio em largura -> fila");
    println!("motivo: os elementos sao visitados em ordem de chegada");

    println!("\ne) verificar se uma sequencia de palavras e palindromo -> deque");
    println!("motivo: precisa comparar inicio e fim da sequencia");
}

// exercicio 19
pub fn ex19_processar_em_lotes() {
    let mut fila: VecDeque<i32> = VecDeque::new();

    fila.push_back(1);
    fila.push_back(2);
    fila.push_back(3);
    fila.push_back(4);
    fila.push_back(5);
    fila.push_back(6);
    fila.push_back(7);

    processar_em_lotes(&mut fila, 3);
}

fn processar_em_lotes(fila: &mut VecDeque<i32>, tamanho_lote: usize) {
    let mut numero_lote = 1;

    while !fila.is_empty() {
        print!("lote {}: ", numero_lote);

        for _ in 0..tamanho_lote {
            if let Some(valor) = fila.pop_front() {
                print!("{} ", valor);
            } else {
                break;
            }
        }

        println!();
        numero_lote += 1;
    }

    // complexidade: o(n), cada elemento sai da fila uma vez
}

// exercicio 20
pub fn ex20_round_robin() {
    let quantum = 3;
    let mut fila = FilaCircularProcessos::new(10);

    fila.enqueue(Processo {
        nome: String::from("p1"),
        tempo_restante: 5,
        tempo_conclusao: 0,
    });

    fila.enqueue(Processo {
        nome: String::from("p2"),
        tempo_restante: 8,
        tempo_conclusao: 0,
    });

    fila.enqueue(Processo {
        nome: String::from("p3"),
        tempo_restante: 2,
        tempo_conclusao: 0,
    });

    let mut tempo_total = 0;
    let mut concluidos: Vec<Processo> = Vec::new();

    while !fila.is_empty() {
        let mut processo = fila.dequeue().unwrap();

        if processo.tempo_restante <= quantum {
            tempo_total += processo.tempo_restante;
            processo.tempo_restante = 0;
            processo.tempo_conclusao = tempo_total;
            concluidos.push(processo);
        } else {
            tempo_total += quantum;
            processo.tempo_restante -= quantum;
            fila.enqueue(processo);
        }
    }

    for processo in concluidos {
        println!(
            "{} terminou no tempo {}",
            processo.nome, processo.tempo_conclusao
        );
    }

    // complexidade: depende da quantidade de ciclos, mas cada operacao da fila e o(1)
}

struct FilaCircularNumerica {
    dados: Vec<Option<i32>>,
    inicio: usize,
    fim: usize,
    tamanho: usize,
    capacidade: usize,
}

impl FilaCircularNumerica {
    fn new(capacidade: usize) -> Self {
        FilaCircularNumerica {
            dados: vec![None; capacidade],
            inicio: 0,
            fim: 0,
            tamanho: 0,
            capacidade,
        }
    }

    fn enqueue(&mut self, valor: i32) {
        if self.tamanho < self.capacidade {
            self.dados[self.fim] = Some(valor);
            self.fim = (self.fim + 1) % self.capacidade;
            self.tamanho += 1;
        }
    }

    fn dequeue(&mut self) -> Option<i32> {
        if self.tamanho == 0 {
            return None;
        }

        let valor = self.dados[self.inicio].take();
        self.inicio = (self.inicio + 1) % self.capacidade;
        self.tamanho -= 1;
        valor
    }

    fn is_empty(&self) -> bool {
        self.tamanho == 0
    }
}

#[derive(Clone)]
struct Processo {
    nome: String,
    tempo_restante: i32,
    tempo_conclusao: i32,
}

struct FilaCircularProcessos {
    dados: Vec<Option<Processo>>,
    inicio: usize,
    fim: usize,
    tamanho: usize,
    capacidade: usize,
}

impl FilaCircularProcessos {
    fn new(capacidade: usize) -> Self {
        FilaCircularProcessos {
            dados: vec![None; capacidade],
            inicio: 0,
            fim: 0,
            tamanho: 0,
            capacidade,
        }
    }

    fn enqueue(&mut self, processo: Processo) {
        if self.tamanho < self.capacidade {
            self.dados[self.fim] = Some(processo);
            self.fim = (self.fim + 1) % self.capacidade;
            self.tamanho += 1;
        }
    }

    fn dequeue(&mut self) -> Option<Processo> {
        if self.tamanho == 0 {
            return None;
        }

        let processo = self.dados[self.inicio].take();
        self.inicio = (self.inicio + 1) % self.capacidade;
        self.tamanho -= 1;
        processo
    }

    fn is_empty(&self) -> bool {
        self.tamanho == 0
    }
}