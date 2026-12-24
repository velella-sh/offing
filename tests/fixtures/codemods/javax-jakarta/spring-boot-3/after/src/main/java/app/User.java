package app;

import jakarta.persistence.Entity;
import jakarta.persistence.Id;
import jakarta.servlet.http.*;
import javax.sql.DataSource;

// javax.persistence.Entity in a comment stays.
@Entity
public class User {
  @Id private Long id;

  @jakarta.validation.constraints.NotNull
  private String name;

  @jakarta.annotation.PostConstruct
  void start() throws javax.transaction.xa.XAException {}
}
