<?php

$name = 'abc';
$rows = ['a' => ['b' => 'cd']];
echo $name[0], $rows['a']['b'][1];
echo implode(',', array_keys($rows)), join("-", $rows);
echo (float) '1.5', is_float(1.5) ? 'y' : 'n';
var_dump(false, false);
echo mb_ereg_replace('a', 'b', $name);
$data = exif_read_data('a.jpg');
filter_var($name, FILTER_SANITIZE_ADD_SLASHES);
ini_restore('include_path');
echo $rows['a']['b'][strlen('a') - 1];

$f = create_function('$a', 'return $a;');
list($key) = each($rows);
echo "{$name{0}}";
