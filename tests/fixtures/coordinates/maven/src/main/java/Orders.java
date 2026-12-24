public class Orders {
  public static void main(String[] args) throws java.sql.SQLException {
    System.out.println(new com.mysql.cj.jdbc.Driver().acceptsURL("jdbc:mysql://localhost/orders"));
  }
}
