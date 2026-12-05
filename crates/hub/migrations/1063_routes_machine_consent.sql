-- The consent at the machine of a public route (range 1060-1079; K10 version 0.7, Sections 4 and
-- 6.4.2; OD-HOST-43, R-390, SF-391, task H21).
--
-- `machine_consent_at`: the time of the last claim of the device of the route whose member
-- `publicPorts` named the application and the port of the route. The consent counts only while
-- it is younger than 10 minutes (fail closed).
alter table routes.route
    add column machine_consent_at timestamptz;
