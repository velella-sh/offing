<?php

$name = 'abc';
$rows = ['a' => ['b' => 'cd']];
echo $name{0}, $rows['a']['b']{1};
echo implode(array_keys($rows), ','), join($rows, "-");
echo (real) '1.5', is_real(1.5) ? 'y' : 'n';
var_dump(get_magic_quotes_gpc(), \get_magic_quotes_runtime ());
echo mbereg_replace('a', 'b', $name);
$data = read_exif_data('a.jpg');
filter_var($name, FILTER_SANITIZE_MAGIC_QUOTES);
restore_include_path();
echo $rows['a']['b']{strlen('a') - 1};

$f = create_function('$a', 'return $a;');
list($key) = each($rows);
echo "{$name{0}}";
