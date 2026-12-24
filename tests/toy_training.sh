# Choose the run folder - Purpose: The tool gives each run its own place for checkpoints
folder="$RESUME_EQUIVALENCE_RUN_FOLDER/checkpoint"
# Create the folder - Purpose: The first save needs it
mkdir -p "$folder"
# Start the step counter - Purpose: A fresh run begins at zero
step=0
# Start the weight - Purpose: The number being trained
weight=1000000
# Start the momentum - Purpose: The optimizer memory
momentum=0
# Load a saved state when there is one - Purpose: This is the resume
if [ -f "$folder/state.json" ]; then
    # Read the step - Purpose: Continue the counter
    step=$(sed -n 's/.*"step":\([0-9-]*\).*/\1/p' "$folder/state.json")
    # Read the weight - Purpose: Continue the model
    weight=$(sed -n 's/.*"weight":\([0-9-]*\).*/\1/p' "$folder/state.json")
    # Read the momentum when it was saved - Purpose: A forgetful script loses it here
    if [ -f "$folder/optimizer.json" ]; then momentum=$(sed -n 's/.*"momentum":\([0-9-]*\).*/\1/p' "$folder/optimizer.json"); fi
fi
# Train up to step thirty - Purpose: Long enough to be interrupted
while [ "$step" -lt 30 ]; do
    # Advance the counter - Purpose: One training step
    step=$((step + 1))
    # Update the momentum - Purpose: It depends on the earlier steps
    momentum=$((momentum / 2 + weight / 20))
    # Update the weight - Purpose: Move against the momentum
    weight=$((weight - momentum))
    # Save the state every fourth step - Purpose: A resume starts from the last save
    if [ $((step % 4)) -eq 0 ]; then
        # Save the step and weight - Purpose: Every script saves these
        printf '{"step":%s,"weight":%s}\n' "$step" "$weight" > "$folder/state.json"
        # Save the momentum unless asked to forget - Purpose: The mistake the tool must catch
        if [ "${FORGET_OPTIMIZER:-0}" != 1 ]; then printf '{"momentum":%s}\n' "$momentum" > "$folder/optimizer.json"; fi
    fi
    # Print the loss - Purpose: The tool reads this line
    echo "step $step loss $weight"
    # Pause briefly - Purpose: Give the kill time to land
    sleep 0.1
done
