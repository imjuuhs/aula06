use std::collections::VecDeque;

pub fn executar() {
    println!("exercicio 14:");
    ex14_palindromo_deque();

    println!("\nexercicio 15:");
    ex15_janela_deslizante_maxima();

    println!("\nexercicio 16:");
    ex16_fila_tarefas_prioridade_frente();
}

// exercicio 14
pub fn ex14_palindromo_deque() {
    let texto = "A man a plan a canal Panama";

    let texto_tratado: String = texto
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .to_lowercase();

    let mut deque: VecDeque<char> = VecDeque::new();

    for c in texto_tratado.chars() {
        deque.push_back(c);
    }

    let mut eh_palindromo = true;

    while deque.len() > 1 {
        let inicio = deque.pop_front().unwrap();
        let fim = deque.pop_back().unwrap();

        if inicio != fim {
            eh_palindromo = false;
            break;
        }
    }

    // complexidade: o(n), percorre os caracteres uma vez
    println!("\"{}\" -> {}", texto, eh_palindromo);
}

// exercicio 15
pub fn ex15_janela_deslizante_maxima() {
    let numeros = vec![1, 3, -1, -3, 5, 3, 6, 7];
    let k = 3;
    let resultado = janela_maxima(&numeros, k);

    println!("vetor: {:?}", numeros);
    println!("k = {}", k);
    println!("maximos por janela: {:?}", resultado);
}

fn janela_maxima(numeros: &Vec<i32>, k: usize) -> Vec<i32> {
    let mut resultado = Vec::new();
    let mut deque: VecDeque<usize> = VecDeque::new();

    for i in 0..numeros.len() {
        while let Some(&indice_frente) = deque.front() {
            if indice_frente + k <= i {
                deque.pop_front();
            } else {
                break;
            }
        }

        while let Some(&indice_tras) = deque.back() {
            if numeros[indice_tras] < numeros[i] {
                deque.pop_back();
            } else {
                break;
            }
        }

        deque.push_back(i);

        if i >= k - 1 {
            resultado.push(numeros[*deque.front().unwrap()]);
        }
    }

    // complexidade: o(n), cada indice entra e sai do deque no maximo uma vez
    resultado
}

// exercicio 16
pub fn ex16_fila_tarefas_prioridade_frente() {
    let mut tarefas: VecDeque<String> = VecDeque::new();

    tarefas.push_back(String::from("tarefa normal 1"));
    tarefas.push_back(String::from("tarefa normal 2"));
    tarefas.push_front(String::from("tarefa urgente 1"));
    tarefas.push_front(String::from("tarefa urgente 2"));

    while let Some(tarefa) = tarefas.pop_front() {
        println!("processando: {}", tarefa);
    }

    // complexidade: push_front, push_back e pop_front sao o(1)
}