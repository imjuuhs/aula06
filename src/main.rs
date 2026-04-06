mod a01_vec_exercicios;
mod a02_pilha_exercicios;
mod a03_fila_exercicios;
mod a04_deque_exercicios;
mod a05_analise;

fn main() {
    println!("grupo 1 - vec e operacoes basicas");
    a01_vec_exercicios::executar();

    println!("\ngrupo 2 - pilha");
    a02_pilha_exercicios::executar();

    println!("\ngrupo 3 - fila");
    a03_fila_exercicios::executar();

    println!("\ngrupo 4 - deque");
    a04_deque_exercicios::executar();

    println!("\ngrupo 5 - reflexao e analise");
    a05_analise::executar();
}