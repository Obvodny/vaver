module counter (
    input clk,
    input rst_n,
    output tc
);

    reg [3:0] cnt;

    always @(posedge clk, negedge rst_n) begin
        if (!rst_n) begin
            cnt <= 0;
        end
        else begin
            cnt <= cnt + 1;
        end
    end

    assign tc = (cnt == 15);

endmodule

module counter_tb;

    reg clk, rst_n;
    wire tc;

    counter cnter(
        .clk(clk),
        .rst_n(rst_n),
        .tc(tc)
    );

    initial clk = 0;
    always #5 clk = ~clk;

    initial begin
        rst_n = 1;
        $display("tc = %b", tc);

        #6 rst_n = 0;
	#2 rst_n = 1;

	repeat (16) begin
	    #10;
            $display("tc = %b", tc);
	end

        $finish();
    end

endmodule
