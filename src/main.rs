slint::slint! {
    import { Button, VerticalBox } from "std-widgets.slint";

    export component MainWindow inherits Window {
        title: "PULSEKIT | System Diagnostics";
        min-width: 900px;
        min-height: 600px;
        background: rgb(11, 17, 32);

        HorizontalLayout {
            spacing: 0px;

            // Sidebar
            Rectangle {
                width: 210px;
                background: #111827;

                VerticalLayout {
                    padding: 22px;
                    spacing: 20px;

                    Text {
                        text: "PULSEKIT";
                        color: #60a5fa;
                        font-size: 25px;
                        font-weight: 800;
                    }

                    Text {
                        text: "SYSTEM TOOLS";
                        color: #64748b;
                        font-size: 11px;
                    }

                    Button { text: "Dashboard"; }
                    Button { text: "Live Monitor"; }
                    Button { text: "Processes"; }
                    Button { text: "Storage"; }
                    Button { text: "Diagnostics"; }

                    Rectangle { background: transparent; }

                    Text {
                        text: "Version 0.1.0";
                        color: #64748b;
                        font-size: 11px;
                    }
                }
            }

            // Main Dashboard
            Rectangle {
                background: rgb(11, 17, 32);

                VerticalLayout {
                    padding: 30px;
                    spacing: 22px;

                    Text {
                        text: "System Overview";
                        color: white;
                        font-size: 30px;
                        font-weight: 700;
                    }

                    Text {
                        text: "Monitor and understand your computer.";
                        color: #94a3b8;
                        font-size: 14px;
                    }

                    GridLayout {
                        spacing: 16px;
                        Row {
                            Rectangle {
                                background: #172235;
                                border-radius: 12px;
                                padding: 20px;
                                VerticalLayout {
                                    Text { text: "CPU USAGE"; color: #94a3b8; }
                                    Text { text: "--%"; color: white; font-size: 32px; }
                                    Text { text: "Waiting for data"; color: #64748b; }
                                }
                            }
                            Rectangle {
                                background: #172235;
                                border-radius: 12px;
                                padding: 20px;
                                VerticalLayout {
                                    Text { text: "MEMORY"; color: #94a3b8; }
                                    Text { text: "-- GB"; color: white; font-size: 32px; }
                                    Text { text: "Waiting for data"; color: #64748b; }
                                }
                            }
                        }
                        Row {
                            Rectangle {
                                background: #172235;
                                border-radius: 12px;
                                padding: 20px;
                                VerticalLayout {
                                    Text { text: "STORAGE"; color: #94a3b8; }
                                    Text { text: "-- GB"; color: white; font-size: 32px; }
                                    Text { text: "Waiting for data"; color: #64748b; }
                                }
                            }
                            Rectangle {
                                background: #172235;
                                border-radius: 12px;
                                padding: 20px;
                                VerticalLayout {
                                    Text { text: "PROCESSES"; color: #94a3b8; }
                                    Text { text: "--"; color: white; font-size: 32px; }
                                    Text { text: "Waiting for data"; color: #64748b; }
                                }
                            }
                        }
                    }

                    Rectangle {
                        background: #172235;
                        border-radius: 12px;
                        padding: 20px;
                        VerticalLayout {
                            Text {
                                text: "SYSTEM STATUS";
                                color: #94a3b8;
                                font-size: 12px;
                            }
                            Text {
                                text: "PULSEKIT is ready to inspect your system.";
                                color: white;
                                font-size: 16px;
                            }
                        }
                    }
                }
            }
        }
    }
}

fn main() {
    MainWindow::new().unwrap().run().unwrap();
}
