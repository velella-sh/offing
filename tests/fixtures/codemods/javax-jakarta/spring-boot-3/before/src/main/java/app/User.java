package app;

import javax.persistence.Entity;
import javax.persistence.Id;
import javax.servlet.http.*;
import javax.sql.DataSource;

// javax.persistence.Entity in a comment stays.
@Entity
public class User {
  @Id private Long id;

  @javax.validation.constraints.NotNull
  private String name;

  @javax.annotation.PostConstruct
  void start() throws javax.transaction.xa.XAException {}
}
